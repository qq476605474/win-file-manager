<template>
  <n-modal
    :show="ui.archiveDialog.visible"
    preset="card"
    :title="`压缩包：${archiveName}`"
    style="width: 820px"
    @update:show="(v: boolean) => !v && close()"
  >
    <div class="archive-body">
      <div class="archive-toolbar">
        <n-button size="small" :disabled="loading || extracting || !entries.length" @click="extractAll">
          <template #icon><n-icon :component="iconComponent('folderOpen')" /></template>
          解压全部到「{{ targetFolderName }}」
        </n-button>
        <n-button size="small" :disabled="loading || extracting || !checkedKeys.length" @click="extractSelected">
          解压所选（{{ checkedKeys.length }}）
        </n-button>
        <n-button size="small" :disabled="loading || extracting" @click="extractTo">
          解压到…
        </n-button>
        <template v-if="(isZip && !hasEncrypted) || is7z">
          <n-button size="small" :disabled="loading || extracting" @click="addFiles">
            添加文件…
          </n-button>
          <n-button size="small" :disabled="loading || extracting || !checkedKeys.length" @click="removeSelected">
            删除所选
          </n-button>
        </template>
        <div class="archive-spacer"></div>
        <span class="archive-hint">zip / tar / gz / 7z / rar / 分卷</span>
      </div>

      <div v-if="extracting || progressStatus" class="archive-progress">
        <n-progress
          type="line"
          :percentage="progressPercent ?? 0"
          :indeterminate="progressPercent == null"
          :show-indicator="progressPercent != null"
          :status="progressStatus === 'error' ? 'error' : 'default'"
          :height="6"
        />
        <div class="archive-progress-text">
          <template v-if="extracting">
            正在解压… {{ progressCurrent }}
            <span v-if="progressTotal > 0">（{{ progressDone }}/{{ progressTotal }}）</span>
          </template>
        </div>
      </div>

      <div class="archive-content">
        <div class="archive-table-host">
          <div v-if="loading" class="archive-status"><n-spin size="small" /> 正在读取压缩包…</div>
          <div v-else-if="error" class="archive-status error">
            <n-icon :size="16" :component="iconComponent('error')" />
            <span>{{ error }}</span>
            <n-button v-if="needsPassword" size="tiny" type="primary" @click="openPasswordPrompt('list')">
              输入密码
            </n-button>
          </div>
          <n-data-table
            v-else
            :columns="columns"
            :data="entries"
            :row-key="(row: ArchiveEntry) => row.name"
            :row-props="archiveRowProps"
            :checked-row-keys="checkedKeys"
            :max-height="360"
            :virtual-scroll="entries.length > 60"
            :min-row-height="30"
            size="small"
            :bordered="false"
            :bottom-bordered="false"
            :single-line="true"
            @update:checked-row-keys="onCheckedChange"
          />
        </div>
        <div v-if="entryPreview" class="archive-preview">
          <div class="archive-preview-head">
            <span class="archive-preview-title" :title="entryPreview.name">{{ entryPreview.name }}</span>
          </div>
          <div v-if="entryPreview.loading" class="archive-status"><n-spin size="small" /> 加载中…</div>
          <div v-else-if="entryPreview.error" class="archive-status error">{{ entryPreview.error }}</div>
          <img
            v-else-if="entryPreview.dataUrl"
            :src="entryPreview.dataUrl"
            class="archive-preview-image"
            alt=""
          />
          <pre v-else class="archive-preview-text">{{ entryPreview.content }}</pre>
        </div>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer archive-footer">
        <span class="archive-count">共 {{ entries.length }} 个条目</span>
        <n-button @click="close()">关闭</n-button>
      </div>
    </template>
  </n-modal>

  <n-modal
    :show="passwordPrompt.show"
    preset="card"
    title="输入解压密码"
    style="width: 460px"
    :mask-closable="false"
    @update:show="(v: boolean) => !v && closePasswordPrompt()"
  >
    <div class="archive-password-prompt">
      <div class="archive-password-tip">
        {{
          passwordPrompt.purpose === 'list'
            ? '此压缩包已加密，请输入密码解锁查看内容。'
            : '此压缩包已加密，请输入密码；校验通过后将自动继续解压。'
        }}
      </div>
      <n-input
        ref="promptInputRef"
        v-model:value="promptPassword"
        type="password"
        show-password-on="click"
        placeholder="请输入压缩包密码"
        @keydown.enter.stop="submitPasswordPrompt"
        @update:value="passwordPrompt.error = ''"
      />
      <div v-if="passwordPrompt.error" class="archive-password-error">
        <n-icon :size="14" :component="iconComponent('error')" />
        <span>{{ passwordPrompt.error }}</span>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button :disabled="verifying" @click="closePasswordPrompt">取消</n-button>
        <n-button type="primary" :loading="verifying" @click="submitPasswordPrompt">
          确定
        </n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, h, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import {
  NButton,
  NDataTable,
  NIcon,
  NInput,
  NModal,
  NProgress,
  NSpin,
  type DataTableColumns,
} from 'naive-ui';
import { listen } from '@tauri-apps/api/event';
import type { ArchiveEntry } from '../types';
import { api, errorCode, extractError, pickDirectory, pickFiles } from '../services/api';
import { dialog, message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { useActiveFs } from '../stores/pane';
import { iconComponent } from '../icons';
import { formatDate, formatSize } from '../utils/format';
import { basename, joinPath, parentPath } from '../utils/path';
import { useSettingsStore } from '../stores/settings';

const ui = useUiStore();
const fs = useActiveFs();
const settingsStore = useSettingsStore();

const entries = ref<ArchiveEntry[]>([]);
const loading = ref(false);
const error = ref('');
const checkedKeys = ref<string[]>([]);
const extracting = ref(false);
const password = ref('');
const promptInputRef = ref();
const needsPassword = ref(false);
const passwordVerified = ref(false);
const verifying = ref(false);
const promptPassword = ref('');
const passwordPrompt = reactive<{
  show: boolean;
  purpose: 'list' | 'extract';
  dest: string;
  selected?: string[];
  error: string;
}>({
  show: false,
  purpose: 'list',
  dest: '',
  selected: undefined,
  error: '',
});
const progressDone = ref(0);
const progressTotal = ref(0);
const progressCurrent = ref('');
const progressStatus = ref('');

let unlisten: (() => void) | null = null;
let activeTask = '';

const entryPreview = ref<{
  name: string;
  loading: boolean;
  error: string;
  dataUrl: string | null;
  content: string;
} | null>(null);
let previewToken = 0;

function archiveRowProps(row: ArchiveEntry) {
  return {
    onClick: (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      if (target?.closest('.n-checkbox, .n-data-table-td--selection')) return;
      if (row.isDir) return;
      void loadEntryPreview(row.name);
    },
    style: { cursor: row.isDir ? 'default' : 'pointer' },
  };
}

async function loadEntryPreview(name: string) {
  const token = ++previewToken;
  entryPreview.value = {
    name,
    loading: true,
    error: '',
    dataUrl: null,
    content: '',
  };
  try {
    const res = await api.archivePreviewEntry(
      ui.archiveDialog.path,
      name,
      password.value || undefined
    );
    if (token !== previewToken) return;
    entryPreview.value = {
      name,
      loading: false,
      error: '',
      dataUrl: res.dataUrl || null,
      content: res.content || '',
    };
  } catch (e) {
    if (token !== previewToken) return;
    entryPreview.value = {
      name,
      loading: false,
      error: extractError(e),
      dataUrl: null,
      content: '',
    };
  }
}

const archiveName = computed(() => basename(ui.archiveDialog.path));
const isZip = computed(() => archiveName.value.toLowerCase().endsWith('.zip'));
const is7z = computed(() => archiveName.value.toLowerCase().endsWith('.7z'));
const hasEncrypted = computed(() => entries.value.some((e) => e.encrypted));

function archiveStem(name: string): string {
  // 先去掉分卷序号（.001 等），再去掉压缩后缀
  let stem = name.replace(/\.\d{3}$/i, '');
  const lower = stem.toLowerCase();
  for (const suffix of [
    '.tar.gz',
    '.tar.bz2',
    '.tar.xz',
    '.tgz',
    '.tbz2',
    '.zipx',
    '.zip',
    '.7z',
    '.rar',
    '.tar',
    '.gz',
  ]) {
    if (lower.endsWith(suffix)) {
      stem = stem.slice(0, stem.length - suffix.length);
      break;
    }
  }
  return stem || name;
}

const targetFolderName = computed(() => archiveStem(archiveName.value));

const targetFolder = computed(() =>
  joinPath(parentPath(ui.archiveDialog.path), targetFolderName.value)
);

const progressPercent = computed(() => {
  if (progressTotal.value <= 0) return null;
  return Math.min(100, Math.round((progressDone.value / progressTotal.value) * 100));
});

const columns: DataTableColumns<ArchiveEntry> = [
  { type: 'selection', width: 40 },
  {
    key: 'name',
    title: '名称',
    minWidth: 260,
    ellipsis: { tooltip: true },
    render: (row) =>
      h('div', { class: 'name-cell' }, [
        h(NIcon, {
          size: 17,
          component: iconComponent(row.isDir ? 'folder' : row.name.endsWith('/') ? 'folder' : 'file'),
          class: 'file-ico',
        }),
        h('span', { class: 'name-text' }, row.name),
        row.encrypted
          ? h(NIcon, { size: 13, component: iconComponent('lock'), class: 'symlink-badge' })
          : null,
      ]),
  },
  {
    key: 'size',
    title: '大小',
    width: 110,
    align: 'right',
    render: (row) =>
      h(
        'span',
        { class: 'cell-text' },
        row.isDir ? '' : formatSize(row.size, settingsStore.settings.unit1024)
      ),
  },
  {
    key: 'compressedSize',
    title: '压缩后',
    width: 110,
    align: 'right',
    render: (row) =>
      h(
        'span',
        { class: 'cell-text dim' },
        row.isDir || !row.compressedSize
          ? ''
          : formatSize(row.compressedSize, settingsStore.settings.unit1024)
      ),
  },
  {
    key: 'modified',
    title: '修改时间',
    width: 150,
    render: (row) => h('span', { class: 'cell-text' }, formatDate(row.modified)),
  },
];

function onCheckedChange(keys: Array<string | number>) {
  checkedKeys.value = keys.map(String);
}

function focusPromptInput() {
  nextTick(() => {
    const input = promptInputRef.value?.$el?.querySelector('input') as HTMLInputElement | null;
    input?.focus();
    input?.select?.();
  });
}

function openPasswordPrompt(purpose: 'list' | 'extract', dest = '', selected?: string[]) {
  passwordPrompt.purpose = purpose;
  passwordPrompt.dest = dest;
  passwordPrompt.selected = selected;
  passwordPrompt.error = '';
  promptPassword.value = '';
  passwordPrompt.show = true;
  focusPromptInput();
}

function closePasswordPrompt() {
  if (verifying.value) return;
  passwordPrompt.show = false;
  passwordPrompt.error = '';
}

async function submitPasswordPrompt() {
  if (verifying.value) return;
  const pwd = promptPassword.value;
  if (!pwd) {
    passwordPrompt.error = '请输入密码';
    focusPromptInput();
    return;
  }
  verifying.value = true;
  passwordPrompt.error = '';
  try {
    await api.archiveVerifyPassword(ui.archiveDialog.path, pwd);
    password.value = pwd;
    passwordVerified.value = true;
    needsPassword.value = false;
    const { purpose, dest, selected } = passwordPrompt;
    passwordPrompt.show = false;
    verifying.value = false;
    if (purpose === 'list') {
      await loadEntries(true);
    } else {
      await doExtract(dest, selected);
    }
  } catch (e) {
    verifying.value = false;
    passwordVerified.value = false;
    password.value = '';
    passwordPrompt.error = '密码错误，请重新输入';
    api
      .logClient(
        `archive_verify failed path=${ui.archiveDialog.path} msg=${extractError(e)}`
      )
      .catch(() => {});
    focusPromptInput();
  }
}

async function loadEntries(keepVerified = false) {
  loading.value = true;
  error.value = '';
  entries.value = [];
  checkedKeys.value = [];
  try {
    entries.value = await api.archiveList(ui.archiveDialog.path, password.value || undefined);
    if (!keepVerified) passwordVerified.value = false;
    const encrypted = entries.value.some((e) => e.encrypted);
    needsPassword.value = encrypted && !passwordVerified.value;
  } catch (e) {
    const code = errorCode(e);
    passwordVerified.value = false;
    if (code === 'PASSWORD_REQUIRED') {
      needsPassword.value = true;
      error.value = '此压缩包已加密，需要输入密码后才能查看内容';
      openPasswordPrompt('list');
    } else {
      error.value = extractError(e);
    }
  } finally {
    loading.value = false;
  }
}

watch(
  () => passwordPrompt.show,
  (shown) => {
    if (shown) {
      focusPromptInput();
      setTimeout(focusPromptInput, 120);
    }
  }
);

watch(
  () => ui.archiveDialog.visible,
  (v) => {
    if (v) {
      password.value = '';
      needsPassword.value = false;
      passwordVerified.value = false;
      verifying.value = false;
      promptPassword.value = '';
      passwordPrompt.show = false;
      passwordPrompt.error = '';
      progressStatus.value = '';
      progressDone.value = 0;
      progressTotal.value = 0;
      progressCurrent.value = '';
      entryPreview.value = null;
      previewToken++;
      loadEntries();
    } else {
      passwordPrompt.show = false;
      entryPreview.value = null;
      previewToken++;
    }
  }
);

function close() {
  if (extracting.value) {
    message.warning('正在解压，请稍候…');
    return;
  }
  ui.closeArchive();
}

async function doExtract(dest: string, selected?: string[]) {
  if (extracting.value) return;
  if ((hasEncrypted.value || needsPassword.value) && !passwordVerified.value) {
    openPasswordPrompt('extract', dest, selected);
    return;
  }
  extracting.value = true;
  progressStatus.value = '';
  progressDone.value = 0;
  progressTotal.value = 0;
  progressCurrent.value = '';
  activeTask = '';
  try {
    const count = await api.archiveExtract(
      ui.archiveDialog.path,
      dest,
      selected,
      password.value || undefined
    );
    message.success(`已解压 ${count} 个文件到 ${dest}`);
    needsPassword.value = false;
    passwordVerified.value = true;
    await fs.refresh();
  } catch (e) {
    progressStatus.value = 'error';
    const text = extractError(e);
    api.logClient(
      `archive_extract failed path=${ui.archiveDialog.path} code=${errorCode(e)} msg=${text}`
    ).catch(() => {});
    if (errorCode(e) === 'PASSWORD_REQUIRED') {
      needsPassword.value = true;
      passwordVerified.value = false;
      password.value = '';
      error.value = '解压失败：密码错误或需要密码';
      openPasswordPrompt('extract', dest, selected);
      passwordPrompt.error = '密码错误，请重新输入';
      message.error('密码错误，请重新输入');
    } else {
      error.value = text;
      message.error(text);
    }
  } finally {
    extracting.value = false;
  }
}

function extractAll() {
  void doExtract(targetFolder.value);
}

function extractSelected() {
  if (!checkedKeys.value.length) {
    message.info('请先勾选要解压的条目');
    return;
  }
  void doExtract(targetFolder.value, [...checkedKeys.value]);
}

async function extractTo() {
  const dir = await pickDirectory('选择解压目标文件夹');
  if (!dir) return;
  await doExtract(dir);
}

async function addFiles() {
  const files = await pickFiles('选择要添加的文件');
  if (!files.length) return;
  try {
    await api.archiveAddFiles(
      ui.archiveDialog.path,
      files,
      is7z.value ? password.value || undefined : undefined
    );
    message.success(`已添加 ${files.length} 个文件`);
    await loadEntries();
    await fs.refresh();
  } catch (e) {
    message.error(extractError(e));
  }
}

function removeSelected() {
  const names = [...checkedKeys.value];
  if (!names.length) return;
  dialog.warning({
    title: '删除压缩包条目',
    content: `确定从压缩包中删除选中的 ${names.length} 个条目吗？`,
    positiveText: '删除',
    negativeText: '取消',
    onPositiveClick: async () => {
      try {
        await api.archiveRemoveEntries(
          ui.archiveDialog.path,
          names,
          is7z.value ? password.value || undefined : undefined
        );
        message.success(`已删除 ${names.length} 个条目`);
        await loadEntries();
        await fs.refresh();
      } catch (e) {
        message.error(extractError(e));
      }
    },
  });
}

onMounted(async () => {
  try {
    unlisten = await listen<{
      taskId: string;
      status: string;
      currentName: string;
      done: number;
      total: number;
    }>('archive-progress', (ev) => {
      const p = ev.payload;
      if (!extracting.value && !p.taskId) return;
      void activeTask;
      progressCurrent.value = p.currentName || '';
      progressDone.value = p.done || 0;
      progressTotal.value = p.total || 0;
      progressStatus.value = p.status === 'done' ? '' : p.status;
      if (p.status === 'done') {
        progressStatus.value = '';
      }
    });
  } catch {
    // ignore
  }
});

onBeforeUnmount(() => {
  unlisten?.();
});
</script>
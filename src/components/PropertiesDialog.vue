<template>
  <n-modal
    :show="ui.properties.visible"
    preset="card"
    :title="title"
    style="width: 620px"
    @update:show="(v: boolean) => !v && ui.closeProperties()"
  >
    <div v-if="ui.properties.loading" class="props-loading">
      <n-spin size="small" />
    </div>
    <n-descriptions v-else-if="m" bordered :column="1" label-placement="left" size="small">
      <n-descriptions-item label="项目">
        共 {{ m.count }} 项（{{ m.fileCount }} 个文件<template v-if="m.dirCount">，{{ m.dirCount }} 个文件夹</template>）
      </n-descriptions-item>
      <n-descriptions-item label="总大小">
        {{ formatSize(m.totalSize, settingsStore.settings.unit1024) }}
        <span v-if="m.dirCount" class="dim">（不含文件夹大小）</span>
      </n-descriptions-item>
      <n-descriptions-item label="位置">{{ m.location }}</n-descriptions-item>
      <n-descriptions-item label="包含项目">
        <div class="multi-props-list">
          <div v-for="it in m.items" :key="it.path" class="multi-props-item" :title="it.path">
            <n-icon :size="16" :component="iconComponent(iconKey({ isDir: it.isDir, extension: it.isDir ? '' : (it.name.includes('.') ? it.name.split('.').pop()!.toLowerCase() : ''), name: it.name }))" />
            <span class="multi-props-name">{{ it.name }}</span>
            <span class="multi-props-meta">{{ it.isDir ? '文件夹' : formatSize(it.size, settingsStore.settings.unit1024) }}</span>
          </div>
        </div>
      </n-descriptions-item>
    </n-descriptions>
    <n-descriptions v-else-if="p" bordered :column="1" label-placement="left" size="small">
      <n-descriptions-item label="名称">
        <div class="name-cell">
          <n-icon :size="18" :component="iconComponent(iconKey({ isDir: p.isDir, extension: p.extension, name: p.name }))" />
          <span>{{ p.name }}</span>
        </div>
      </n-descriptions-item>
      <n-descriptions-item label="位置">{{ parentOf(p.path) }}</n-descriptions-item>
      <n-descriptions-item label="类型">{{ typeLabel({ isDir: p.isDir, extension: p.extension, name: p.name }) }}</n-descriptions-item>
      <n-descriptions-item label="大小">
        <template v-if="p.isDir">
          <span
            v-if="folderSize && folderSize.path === p.path && folderSize.loading"
            class="props-size-loading"
          >
            <span class="props-size-spinner"></span>
            <span>正在计算…</span>
          </span>
          <template v-else-if="folderSize && folderSize.path === p.path && folderSize.size != null">
            {{ formatSize(folderSize.size, settingsStore.settings.unit1024) }}
          </template>
          <template v-else>—</template>
        </template>
        <template v-else>{{ formatSize(p.size, settingsStore.settings.unit1024) }}</template>
      </n-descriptions-item>
      <n-descriptions-item v-if="p.isDir" label="包含项目">{{ p.entries }} 项</n-descriptions-item>
      <n-descriptions-item v-if="!p.isDir && p.diskUsage > 0" label="磁盘占用">
        {{ formatSize(p.diskUsage, settingsStore.settings.unit1024) }}
      </n-descriptions-item>
      <n-descriptions-item label="创建时间">{{ formatDate(p.created) || '-' }}</n-descriptions-item>
      <n-descriptions-item label="修改时间">{{ formatDate(p.modified) || '-' }}</n-descriptions-item>
      <n-descriptions-item label="访问时间">{{ formatDate(p.accessed) || '-' }}</n-descriptions-item>
      <n-descriptions-item label="权限">
        <span v-if="/^[0-9]+$/.test(p.mode)">{{ p.mode }}（<span>{{ p.readonly ? '只读' : '可读写' }}</span>）</span>
        <span v-else>{{ p.readonly ? '只读' : '可读写' }}</span>
      </n-descriptions-item>
      <n-descriptions-item label="隐藏">
        <n-tag size="small" :type="p.hidden ? 'warning' : 'default'" :bordered="false">
          {{ p.hidden ? '是' : '否' }}
        </n-tag>
      </n-descriptions-item>
      <n-descriptions-item v-if="p.isSymlink" label="符号链接目标">
        {{ p.symlinkTarget || '-' }}
      </n-descriptions-item>
      <n-descriptions-item label="完整路径">{{ p.path }}</n-descriptions-item>
    </n-descriptions>
    <div v-if="p" class="props-meta">
      <div class="props-meta-title">{{ metaTitle }}</div>
      <div class="props-meta-row">
        <span class="props-meta-label">{{ tagsLabel }}</span>
        <div class="props-tags">
          <button
            v-for="tag in TAG_OPTIONS"
            :key="tag.value"
            class="props-tag-btn"
            :class="{ active: selectedTags.includes(tag.value) }"
            :title="tag.label"
            @click="toggleTag(tag.value)"
          >
            <span class="tag-dot" :style="{ background: tag.color }"></span>{{ tag.label }}
          </button>
        </div>
      </div>
      <div class="props-meta-row">
        <span class="props-meta-label">{{ commentLabel }}</span>
        <n-input
          v-model:value="commentInput"
          type="textarea"
          size="small"
          :autosize="{ minRows: 2, maxRows: 4 }"
          :placeholder="commentPlaceholder"
          @update:value="metaSaved = false"
        />
      </div>
      <div class="props-meta-actions">
        <n-button size="tiny" :disabled="!metaDirty" :loading="metaSaving" @click="saveMeta">
          保存标签与备注
        </n-button>
        <span v-if="metaSaved" class="props-meta-saved">已保存</span>
      </div>
      <div class="props-meta-row">
        <span class="props-meta-label">修改时间</span>
        <n-date-picker v-model:value="modifiedInput" type="datetime" size="small" style="width: 230px" />
        <n-button size="tiny" @click="saveModifiedTime">应用修改时间</n-button>
      </div>
    </div>
    <div v-if="p && !p.isDir" class="props-hash">
      <div class="props-hash-title">文件哈希</div>
      <n-space align="center" :size="8">
        <n-select v-model:value="hashAlgo" size="small" style="width: 120px" :options="hashOptions" />
        <n-button size="small" :loading="hashLoading" @click="calcHash">计算</n-button>
        <n-button v-if="hashResult" size="small" quaternary @click="copyHash">复制</n-button>
      </n-space>
      <div v-if="hashResult" class="props-hash-value">{{ hashResult }}</div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="ui.closeProperties()">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';
import {
  NButton,
  NDatePicker,
  NDescriptions,
  NDescriptionsItem,
  NIcon,
  NInput,
  NModal,
  NSelect,
  NSpace,
  NSpin,
  NTag,
} from 'naive-ui';
import { useUiStore } from '../stores/ui';
import { useSettingsStore } from '../stores/settings';
import { iconComponent } from '../icons';
import { formatDate, formatSize, iconKey, typeLabel } from '../utils/format';
import { parentPath } from '../utils/path';
import { fileCommentLabel, fileCommentPlaceholder, fileTagsLabel, tagsMetaTitle } from '../utils/platform';
import { writeClipboardText } from '../utils/inputClipboard';

const ui = useUiStore();
const settingsStore = useSettingsStore();
const p = computed(() => ui.properties.data);
const m = computed(() => ui.properties.multiple);

const metaTitle = tagsMetaTitle();
const tagsLabel = fileTagsLabel();
const commentLabel = fileCommentLabel();
const commentPlaceholder = fileCommentPlaceholder();

const TAG_OPTIONS = [
  { value: 'Red', label: '红色', color: '#ff3b30' },
  { value: 'Orange', label: '橙色', color: '#ff9500' },
  { value: 'Yellow', label: '黄色', color: '#ffcc00' },
  { value: 'Green', label: '绿色', color: '#34c759' },
  { value: 'Blue', label: '蓝色', color: '#007aff' },
  { value: 'Purple', label: '紫色', color: '#af52de' },
  { value: 'Gray', label: '灰色', color: '#8e8e93' },
];
const selectedTags = ref<string[]>([]);
const commentInput = ref('');
const modifiedInput = ref<number | null>(null);
const metaSaving = ref(false);
const metaSaved = ref(false);
const metaDirty = computed(() => {
  if (!p.value) return false;
  const a = [...selectedTags.value].sort().join(',');
  const b = [...(p.value.tags || [])].sort().join(',');
  return a !== b || commentInput.value !== (p.value.comment || '');
});

function toggleTag(value: string) {
  if (selectedTags.value.includes(value)) {
    selectedTags.value = selectedTags.value.filter((x) => x !== value);
  } else {
    selectedTags.value = [...selectedTags.value, value];
  }
  metaSaved.value = false;
}

async function saveMeta() {
  const cur = p.value;
  if (!cur) return;
  metaSaving.value = true;
  try {
    await api.setFileTags(cur.path, [...selectedTags.value]);
    await api.setFileComment(cur.path, commentInput.value);
    if (ui.properties.data) {
      ui.properties.data.tags = [...selectedTags.value];
      ui.properties.data.comment = commentInput.value;
    }
    metaSaved.value = true;
    message.success('已保存标签与备注');
  } catch (e) {
    message.error(extractError(e));
  } finally {
    metaSaving.value = false;
  }
}

async function saveModifiedTime() {
  if (!p.value || modifiedInput.value == null) return;
  try {
    await api.setFileTime(p.value.path, modifiedInput.value, null);
    if (ui.properties.data) ui.properties.data.modified = modifiedInput.value;
    message.success('修改时间已更新');
  } catch (e) {
    message.error(extractError(e));
  }
}
const title = computed(() =>
  m.value && m.value.count > 1 ? `属性（${m.value.count} 项）` : '属性'
);

function parentOf(path: string): string {
  return parentPath(path);
}

const folderSize = ref<{ path: string; loading: boolean; size: number | null } | null>(null);
let folderSizeToken = 0;

function cancelFolderSize() {
  folderSizeToken++;
  if (folderSize.value?.loading) {
    void api.folderSizeCancel().catch(() => {});
  }
  folderSize.value = null;
}

async function loadFolderSize(path: string) {
  const token = ++folderSizeToken;
  folderSize.value = { path, loading: true, size: null };
  try {
    const res = await api.folderSize(path);
    if (token !== folderSizeToken) return;
    folderSize.value = { path, loading: false, size: res.size };
  } catch {
    if (token !== folderSizeToken) return;
    folderSize.value = { path, loading: false, size: null };
  }
}

watch(
  () => [ui.properties.visible, p.value?.path, p.value?.isDir] as const,
  ([visible, path, isDir]) => {
    cancelFolderSize();
    if (visible && path && isDir) void loadFolderSize(path);
  }
);

const hashAlgo = ref('sha256');
const hashResult = ref('');
const hashLoading = ref(false);
const hashOptions = [
  { label: 'SHA-256', value: 'sha256' },
  { label: 'SHA-1', value: 'sha1' },
  { label: 'MD5', value: 'md5' },
];

watch(
  () => [ui.properties.visible, p.value?.path],
  () => {
    hashResult.value = '';
    hashLoading.value = false;
    metaSaved.value = false;
    if (p.value) {
      selectedTags.value = [...(p.value.tags || [])];
      commentInput.value = p.value.comment || '';
      modifiedInput.value = p.value.modified || null;
    } else {
      selectedTags.value = [];
      commentInput.value = '';
      modifiedInput.value = null;
    }
  }
);

async function calcHash() {
  if (!p.value) return;
  hashLoading.value = true;
  hashResult.value = '';
  try {
    hashResult.value = await api.computeFileHash(p.value.path, hashAlgo.value);
  } catch (e) {
    message.error(extractError(e));
  } finally {
    hashLoading.value = false;
  }
}

async function copyHash() {
  if (await writeClipboardText(hashResult.value)) message.success('哈希已复制');
}
</script>
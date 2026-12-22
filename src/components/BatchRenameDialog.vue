<template>
  <n-modal
    :show="ui.batchRename.visible"
    preset="card"
    :title="`批量重命名（${items.length} 项）`"
    style="width: 860px"
    @update:show="(v: boolean) => !v && ui.closeBatchRename()"
  >
    <div class="batch-rename-body">
      <div class="batch-form">
        <div class="batch-row">
          <label>预设</label>
          <n-select
            v-model:value="selectedPreset"
            size="small"
            clearable
            placeholder="选择已保存的预设"
            :options="presetOptions"
            style="width: 220px"
            @update:value="applyPreset"
          />
          <n-button size="small" @click="savePreset">保存为预设</n-button>
          <n-button size="small" :disabled="!selectedPreset" @click="deletePreset">
            删除预设
          </n-button>
        </div>
        <div class="batch-row">
          <label>查找</label>
          <n-input v-model:value="opts.find" size="small" placeholder="要查找的文本" clearable />
          <n-input v-model:value="opts.replace" size="small" placeholder="替换为" clearable />
          <n-checkbox v-model:checked="opts.useRegex" size="small">正则</n-checkbox>
          <n-checkbox v-model:checked="opts.caseInsensitive" size="small">忽略大小写</n-checkbox>
        </div>
        <div class="batch-row">
          <label>前缀 / 后缀</label>
          <n-input v-model:value="opts.prefix" size="small" placeholder="前缀" clearable />
          <n-input v-model:value="opts.suffix" size="small" placeholder="后缀" clearable />
          <label class="batch-inline-label">新扩展名</label>
          <n-input v-model:value="opts.newExt" size="small" placeholder="留空保持原扩展名" clearable />
        </div>
        <div class="batch-row">
          <label>序号</label>
          <n-checkbox v-model:checked="opts.numbering" size="small">追加序号</n-checkbox>
          <n-input-number v-model:value="opts.start" size="small" :min="0" :step="1" style="width: 90px" />
          <span class="batch-unit">步长</span>
          <n-input-number v-model:value="opts.step" size="small" :min="1" :step="1" style="width: 90px" />
          <span class="batch-unit">位数</span>
          <n-input-number v-model:value="opts.digits" size="small" :min="1" :max="10" :step="1" style="width: 90px" />
        </div>
        <div class="batch-row">
          <label>命名模板</label>
          <n-input
            v-model:value="opts.template"
            size="small"
            placeholder="可选，如 {n} - {name}；支持 {name} 原名称、{ext} 扩展名、{n} 序号"
            clearable
          />
        </div>
      </div>

      <div class="batch-preview">
        <div class="batch-preview-title">
          预览：
          <span>{{ changedCount }} 项将被重命名</span>
          <span v-if="errorCount" class="batch-error">，{{ errorCount }} 项有错误</span>
        </div>
        <n-data-table
          :columns="columns"
          :data="preview"
          :row-key="(row: RenamePreviewItem) => row.from"
          :max-height="260"
          :virtual-scroll="preview.length > 60"
          :min-row-height="28"
          size="small"
          :bordered="false"
          :single-line="true"
        />
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="ui.closeBatchRename()">取消</n-button>
        <n-button
          type="primary"
          :disabled="!canApply"
          :loading="applying"
          @click="applyRename"
        >
          应用重命名
        </n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, h, reactive, ref, watch } from 'vue';
import {
  NButton,
  NCheckbox,
  NDataTable,
  NInput,
  NInputNumber,
  NModal,
  NSelect,
  type DataTableColumns,
} from 'naive-ui';
import {
  computeRenamePreview,
  defaultBatchRenameOptions,
  type BatchRenameOptions,
  type RenamePreviewItem,
} from '../utils/batchRename';
import { useUiStore } from '../stores/ui';
import { useActiveFs } from '../stores/pane';
import { message } from '../services/feedback';
import { useSettingsStore } from '../stores/settings';
import { promptInputText } from '../utils/groupDialog';
import { basename } from '../utils/path';

const ui = useUiStore();
const fs = useActiveFs();
const settingsStore = useSettingsStore();
const selectedPreset = ref<string | null>(null);
const opts = reactive<BatchRenameOptions>(defaultBatchRenameOptions());
const applying = ref(false);

const items = computed(() => {
  const map = new Map(fs.displayRows.map((r) => [r.path, r]));
  return ui.batchRename.paths.map((p) => {
    const row = map.get(p);
    return {
      path: p,
      name: row?.name || basename(p),
      isDir: row?.isDir ?? false,
    };
  });
});

const preview = computed<RenamePreviewItem[]>(() => computeRenamePreview(items.value, opts));
const errorCount = computed(() => preview.value.filter((p) => p.error).length);
const changedCount = computed(
  () => preview.value.filter((p) => !p.error && !p.unchanged).length
);
const canApply = computed(() => changedCount.value > 0 && errorCount.value === 0 && !applying.value);

watch(
  () => ui.batchRename.visible,
  (v) => {
    if (v) {
      Object.assign(opts, defaultBatchRenameOptions());
      selectedPreset.value = null;
    }
  }
);

const presetOptions = computed(() =>
  (settingsStore.settings.batchRenamePresets || []).map((p) => ({
    label: p.name,
    value: p.name,
  }))
);

function applyPreset(name: string | null) {
  if (!name) return;
  const preset = (settingsStore.settings.batchRenamePresets || []).find((p) => p.name === name);
  if (preset) {
    Object.assign(opts, defaultBatchRenameOptions(), preset.options);
    message.info(`已应用预设「${name}」`);
  }
}

function savePreset() {
  promptInputText('保存批量重命名预设', selectedPreset.value || '', '预设名称', (name) => {
    const snapshot = JSON.parse(JSON.stringify(opts));
    const list = settingsStore.settings.batchRenamePresets || [];
    const idx = list.findIndex((p) => p.name === name);
    if (idx >= 0) list[idx] = { name, options: snapshot };
    else list.push({ name, options: snapshot });
    settingsStore.settings.batchRenamePresets = [...list];
    selectedPreset.value = name;
    message.success(`已保存预设「${name}」`);
  });
}

function deletePreset() {
  const name = selectedPreset.value;
  if (!name) return;
  settingsStore.settings.batchRenamePresets = (
    settingsStore.settings.batchRenamePresets || []
  ).filter((p) => p.name !== name);
  selectedPreset.value = null;
  message.info(`已删除预设「${name}」`);
}

const columns: DataTableColumns<RenamePreviewItem> = [
  {
    key: 'oldName',
    title: '原名称',
    minWidth: 280,
    ellipsis: { tooltip: true },
    render: (row) => h('span', { class: 'cell-text' }, row.oldName),
  },
  {
    key: 'newName',
    title: '新名称',
    minWidth: 320,
    render: (row) =>
      h(
        'span',
        { class: row.error ? 'batch-preview-error' : row.unchanged ? 'cell-text dim' : 'cell-text batch-preview-new' },
        row.error ? `${row.newName || row.oldName}（${row.error}）` : row.newName
      ),
  },
];

async function applyRename() {
  if (!canApply.value) return;
  const list = preview.value
    .filter((p) => !p.error && !p.unchanged)
    .map((p) => ({ from: p.from, toName: p.newName }));
  if (!list.length) return;
  applying.value = true;
  try {
    const res = await fs.batchRename(list);
    message.success(`已重命名 ${res.length} 项`);
    ui.closeBatchRename();
  } catch {
    // fs.batchRename 已提示错误
  } finally {
    applying.value = false;
  }
}
</script>
<template>
  <n-modal
    :show="ui.historyVisible"
    preset="card"
    title="操作历史"
    style="width: 680px"
    @update:show="(v: boolean) => (ui.historyVisible = v)"
  >
    <div class="history-body">
      <div class="history-toolbar">
        <n-button size="small" :disabled="!status.canUndo || busy" :loading="busy" @click="doUndo">
          撤销上一步
        </n-button>
        <n-button size="small" :disabled="!status.canRedo || busy" :loading="busy" @click="doRedo">
          重做
        </n-button>
        <div class="history-spacer"></div>
        <n-button size="small" quaternary @click="load">刷新</n-button>
      </div>
      <div class="history-table-host">
        <n-data-table
          :columns="columns"
          :data="entries"
          :row-key="(row: HistoryEntry) => row.id"
          :max-height="380"
          :virtual-scroll="entries.length > 50"
          :min-row-height="30"
          size="small"
          :bordered="false"
          :single-line="true"
        >
          <template #empty><span /></template>
        </n-data-table>
        <div v-if="!entries.length" class="history-empty">
          <n-empty size="small" description="暂无操作记录" />
        </div>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button type="primary" @click="ui.historyVisible = false">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, h, ref, watch } from 'vue';
import { NButton, NDataTable, NEmpty, NModal, NTag, type DataTableColumns } from 'naive-ui';
import type { HistoryEntry, HistoryLogResult } from '../types';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { useActiveFs } from '../stores/pane';
import { formatDate } from '../utils/format';

const ui = useUiStore();
const fs = useActiveFs();
const entries = ref<HistoryEntry[]>([]);
const status = ref({ canUndo: false, canRedo: false });
const busy = ref(false);

const kindLabels: Record<string, { label: string; type: 'default' | 'info' | 'success' | 'warning' }> = {
  op: { label: '操作', type: 'default' },
  undo: { label: '撤销', type: 'warning' },
  redo: { label: '重做', type: 'info' },
};

const columns: DataTableColumns<HistoryEntry> = [
  {
    key: 'time',
    title: '时间',
    width: 150,
    render: (row) => h('span', { class: 'cell-text dim' }, formatDate(row.time)),
  },
  {
    key: 'kind',
    title: '类型',
    width: 76,
    render: (row) => {
      const m = kindLabels[row.kind] || kindLabels.op;
      return h(NTag, { size: 'small', type: m.type, bordered: false }, { default: () => m.label });
    },
  },
  {
    key: 'description',
    title: '内容',
    ellipsis: { tooltip: true },
    render: (row) => h('span', { class: 'cell-text' }, row.description),
  },
];

async function load() {
  try {
    const res: HistoryLogResult = await api.historyList();
    entries.value = res.entries;
    status.value = res.status;
  } catch (e) {
    message.error(extractError(e));
  }
}

async function doUndo() {
  busy.value = true;
  try {
    await fs.undo();
    await load();
  } finally {
    busy.value = false;
  }
}

async function doRedo() {
  busy.value = true;
  try {
    await fs.redo();
    await load();
  } finally {
    busy.value = false;
  }
}

watch(
  () => ui.historyVisible,
  (v) => {
    if (v) load();
  }
);
</script>
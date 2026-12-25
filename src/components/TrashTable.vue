<template>
  <div class="trash-view">
    <div class="trash-toolbar">
      <n-button size="small" :disabled="!checkedKeys.length" @click="restoreSelected">
        <template #icon><n-icon :component="iconComponent('undo')" /></template>
        还原
      </n-button>
      <n-button size="small" :disabled="!checkedKeys.length" @click="purgeSelected">
        <template #icon><n-icon :component="iconComponent('delete')" /></template>
        永久删除
      </n-button>
      <n-button size="small" @click="fs.emptyTrash()">
        <template #icon><n-icon :component="iconComponent('trash')" /></template>
        清空回收站
      </n-button>
      <n-button size="small" quaternary @click="fs.loadTrash()">
        <template #icon><n-icon :component="iconComponent('refresh')" /></template>
        刷新
      </n-button>
      <div class="trash-hint">共 {{ fs.trashEntries.length }} 项（由本文件管理器删除的项目，可在回收站还原）</div>
    </div>
    <div class="trash-table-host">
      <n-data-table
        :columns="columns"
        :data="fs.trashEntries"
        :row-key="(row: TrashEntry) => row.id"
        :checked-row-keys="checkedKeys"
        :max-height="tableHeight"
        :virtual-scroll="true"
        :min-row-height="32"
        size="small"
        :bordered="false"
        :bottom-bordered="false"
        :single-line="true"
        @update:checked-row-keys="onCheckedChange"
      >
        <template #empty><span /></template>
      </n-data-table>
      <div v-if="!fs.trashEntries.length" class="table-status empty">
        <n-empty size="small" description="回收站为空" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { h, onBeforeUnmount, onMounted, ref } from 'vue';
import {
  NButton,
  NDataTable,
  NEmpty,
  NIcon,
  type DataTableColumns,
} from 'naive-ui';
import type { TrashEntry } from '../types';
import { usePaneFs } from '../stores/pane';
import { iconComponent } from '../icons';
import { formatDate, formatSize } from '../utils/format';
import { useSettingsStore } from '../stores/settings';

const fs = usePaneFs();
const settingsStore = useSettingsStore();
const checkedKeys = ref<string[]>([]);
const tableHeight = ref(420);
const hostRef = ref<HTMLElement | null>(null);
let ro: ResizeObserver | null = null;

const columns: DataTableColumns<TrashEntry> = [
  { type: 'selection', width: 40 },
  {
    key: 'name',
    title: '名称',
    minWidth: 200,
    ellipsis: { tooltip: true },
    render: (row) =>
      h('div', { class: 'name-cell' }, [
        h(NIcon, {
          size: 18,
          component: iconComponent(row.isDir ? 'folder' : 'file'),
          class: 'file-ico',
        }),
        h('span', { class: 'name-text' }, row.name),
      ]),
  },
  {
    key: 'originalPath',
    title: '原位置',
    width: 320,
    ellipsis: { tooltip: true },
    render: (row) => h('span', { class: 'cell-text dim' }, row.originalPath),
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
        row.isDir || row.size === 0 ? '—' : formatSize(row.size, settingsStore.settings.unit1024)
      ),
  },
  {
    key: 'deletedAt',
    title: '删除时间',
    width: 160,
    render: (row) => h('span', { class: 'cell-text' }, formatDate(row.deletedAt)),
  },
  {
    key: 'actions',
    title: '操作',
    width: 150,
    render: (row) =>
      h('div', { class: 'row-actions' }, [
        h(
          NButton,
          {
            size: 'tiny',
            quaternary: true,
            onClick: (e: MouseEvent) => {
              e.stopPropagation();
              fs.restoreTrash([row.id]);
            },
          },
          { default: () => '还原' }
        ),
        h(
          NButton,
          {
            size: 'tiny',
            quaternary: true,
            onClick: (e: MouseEvent) => {
              e.stopPropagation();
              fs.purgeTrash([row.id]);
            },
          },
          { default: () => '彻底删除' }
        ),
      ]),
  },
];

function onCheckedChange(keys: Array<string | number>) {
  checkedKeys.value = keys.map(String);
}

function restoreSelected() {
  fs.restoreTrash(checkedKeys.value).then(() => {
    checkedKeys.value = [];
  });
}

function purgeSelected() {
  fs.purgeTrash(checkedKeys.value);
  checkedKeys.value = [];
}

onMounted(() => {
  const el = document.querySelector('.trash-table-host') as HTMLElement | null;
  if (el) {
    tableHeight.value = Math.max(160, el.clientHeight);
    ro = new ResizeObserver((entries) => {
      const hgt = entries[0]?.contentRect.height || 0;
      if (hgt > 80) tableHeight.value = Math.floor(hgt);
    });
    ro.observe(el);
  }
  fs.loadTrash();
});

onBeforeUnmount(() => ro?.disconnect());
</script>
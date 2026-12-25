<template>
  <n-modal
    :show="ui.diskUsage.visible"
    preset="card"
    title="磁盘空间分析"
    style="width: 900px"
    @update:show="(v: boolean) => !v && close()"
  >
    <div class="disk-body">
      <div class="disk-toolbar">
        <div class="disk-root" :title="root">
          <n-icon :size="15" :component="iconComponent('volume')" />
          <span class="disk-root-text">{{ root || '未选择位置' }}</span>
        </div>
        <div class="disk-actions">
          <n-button size="small" :disabled="loading" @click="chooseFolder">选择文件夹…</n-button>
          <n-button v-if="loading" size="small" @click="cancelScan">取消扫描</n-button>
          <n-button v-else size="small" :loading="loading" @click="startScan(root)">重新扫描</n-button>
          <n-button size="small" :disabled="!report || loading" @click="exportReport">导出 CSV</n-button>
        </div>
      </div>

      <div v-if="loading" class="disk-loading">
        <n-spin size="medium" />
        <div class="disk-loading-text">正在扫描… 已扫描 {{ scanned.toLocaleString() }} 项</div>
        <div v-if="currentPath" class="disk-loading-path" :title="currentPath">{{ currentPath }}</div>
      </div>

      <div v-else-if="error" class="disk-error">
        <n-icon :size="16" :component="iconComponent('error')" />
        <span>{{ error }}</span>
        <n-button size="tiny" @click="startScan(root)">重试</n-button>
      </div>

      <template v-else-if="report">
        <div v-if="report.cancelled" class="disk-cancelled">扫描已取消，以下为部分结果。</div>
        <div class="disk-stats">
          <div class="disk-stat-card">
            <div class="disk-stat-label">总大小</div>
            <div class="disk-stat-value">{{ formatSize(report.totalSize, unit1024) }}</div>
          </div>
          <div class="disk-stat-card">
            <div class="disk-stat-label">文件</div>
            <div class="disk-stat-value">{{ report.totalFiles.toLocaleString() }}</div>
          </div>
          <div class="disk-stat-card">
            <div class="disk-stat-label">文件夹</div>
            <div class="disk-stat-value">{{ report.totalDirs.toLocaleString() }}</div>
          </div>
          <div class="disk-stat-card">
            <div class="disk-stat-label">空文件夹</div>
            <div class="disk-stat-value">{{ report.emptyDirs.length.toLocaleString() }}</div>
          </div>
          <div class="disk-stat-card">
            <div class="disk-stat-label">耗时</div>
            <div class="disk-stat-value">{{ (report.durationMs / 1000).toFixed(2) }} 秒</div>
          </div>
        </div>

        <n-tabs v-model:value="tab" type="line" size="small">
          <n-tab-pane name="overview" :tab="`概览（${report.children.length}）`">
            <div class="disk-pane">
              <div class="disk-child-list">
                <div v-if="!report.children.length" class="disk-empty">
                  <n-empty size="small" description="该位置没有子文件夹" />
                </div>
                <div
                  v-for="c in childRows"
                :key="c.path"
                class="disk-child-row"
              >
                <n-icon :size="15" :component="iconComponent('folder')" class="disk-child-ico" />
                <span class="disk-child-name" :title="c.name + '\n' + c.path">{{ c.name }}</span>
                <div class="disk-child-bar">
                  <div
                    class="disk-child-bar-fill"
                    :style="{ width: childPercent(c.size) + '%' }"
                  ></div>
                </div>
                <span class="disk-child-size">{{ formatSize(c.size, unit1024) }}</span>
                <span class="disk-child-files">{{ c.fileCount }} 个文件</span>
                  <n-button size="tiny" quaternary @click="scanChild(c.path)">分析</n-button>
                </div>
              </div>
              <div v-if="report.children.length > PAGE_SIZE" class="disk-pager">
                <n-pagination
                  :page="childPage"
                  :item-count="report.children.length"
                  :page-size="PAGE_SIZE"
                  :page-slot="7"
                  show-quick-jumper
                  @update:page="onChildPage"
                />
              </div>
            </div>
          </n-tab-pane>

          <n-tab-pane name="large" :tab="`大文件 Top ${report.largeFiles.length}`">
            <div class="disk-pane">
              <div class="disk-pane-toolbar">
                <span class="disk-hint">选择要删除的大文件（永久删除，不进回收站）</span>
                <n-button
                  size="tiny"
                  type="error"
                  ghost
                  :disabled="!checkedLarge.length"
                  @click="deleteSelectedLarge"
                >
                  删除所选（{{ checkedLarge.length }}）
                </n-button>
              </div>
              <div class="disk-table-wrap">
                <n-data-table
                  :columns="largeColumns"
                  :data="largeRows"
                  :row-key="largeRowKey"
                  :checked-row-keys="checkedLarge"
                  flex-height
                  :virtual-scroll="largeRows.length > 60"
                  :min-row-height="30"
                  size="small"
                  :bordered="false"
                  :bottom-bordered="false"
                  :single-line="true"
                  @update:checked-row-keys="onLargeChecked"
                />
              </div>
              <div v-if="report.largeFiles.length > PAGE_SIZE" class="disk-pager">
                <n-pagination
                  :page="largePage"
                  :item-count="report.largeFiles.length"
                  :page-size="PAGE_SIZE"
                  :page-slot="7"
                  show-quick-jumper
                  @update:page="onLargePage"
                />
              </div>
            </div>
          </n-tab-pane>

          <n-tab-pane name="empty" :tab="`空文件夹（${report.emptyDirs.length}）`">
            <div class="disk-pane">
              <div class="disk-pane-toolbar">
                <span class="disk-hint">空文件夹可批量删除（永久删除）</span>
                <n-button
                  size="tiny"
                  type="error"
                  ghost
                  :disabled="!checkedEmpty.length"
                  @click="deleteSelectedEmpty"
                >
                  删除所选（{{ checkedEmpty.length }}）
                </n-button>
              </div>
              <div class="disk-table-wrap">
                <n-data-table
                  :columns="emptyColumns"
                  :data="emptyRows"
                  :row-key="emptyRowKey"
                  :checked-row-keys="checkedEmpty"
                  flex-height
                  :virtual-scroll="emptyRows.length > 60"
                  :min-row-height="30"
                  size="small"
                  :bordered="false"
                  :bottom-bordered="false"
                  :single-line="true"
                  @update:checked-row-keys="onEmptyChecked"
                />
              </div>
              <div v-if="report.emptyDirs.length > PAGE_SIZE" class="disk-pager">
                <n-pagination
                  :page="emptyPage"
                  :item-count="report.emptyDirs.length"
                  :page-size="PAGE_SIZE"
                  :page-slot="7"
                  show-quick-jumper
                  @update:page="onEmptyPage"
                />
              </div>
            </div>
          </n-tab-pane>

          <n-tab-pane name="dirs" :tab="`目录占用（${report.dirs.length}）`">
            <div class="disk-pane">
              <div class="disk-table-wrap">
                <n-data-table
                  :columns="dirColumns"
                  :data="dirRows"
                  :row-key="dirRowKey"
                  flex-height
                  :virtual-scroll="dirRows.length > 60"
                  :min-row-height="30"
                  size="small"
                  :bordered="false"
                  :bottom-bordered="false"
                  :single-line="true"
                />
              </div>
              <div v-if="report.dirs.length > PAGE_SIZE" class="disk-pager">
                <n-pagination
                  :page="dirPage"
                  :item-count="report.dirs.length"
                  :page-size="PAGE_SIZE"
                  :page-slot="7"
                  show-quick-jumper
                  @update:page="onDirPage"
                />
              </div>
            </div>
          </n-tab-pane>
        </n-tabs>

        <div v-if="report.errors.length" class="disk-errors">
          部分位置无法读取（{{ report.errors.length }}）：{{ report.errors[0] }}
        </div>
      </template>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="close">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, h, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import {
  NButton,
  NDataTable,
  NEmpty,
  NIcon,
  NModal,
  NPagination,
  NSpin,
  NTabPane,
  NTabs,
  NTooltip,
  type DataTableColumns,
} from 'naive-ui';
import { listen } from '@tauri-apps/api/event';
import { useUiStore } from '../stores/ui';
import { useSettingsStore } from '../stores/settings';
import { useActiveFs } from '../stores/pane';
import { api, extractError, pickDirectory, pickSavePath } from '../services/api';
import { dialog, message } from '../services/feedback';
import { iconComponent } from '../icons';
import { formatDate, formatSize } from '../utils/format';
import { t } from '../utils/i18n';
import { basename, parentPath, TRASH_PATH } from '../utils/path';
import type { DiskUsageDir, DiskUsageFile, DiskUsageReport } from '../types';

const ui = useUiStore();
const settingsStore = useSettingsStore();
const fs = useActiveFs();
const unit1024 = computed(() => settingsStore.settings.unit1024);

const root = ref('');
const loading = ref(false);
const error = ref('');
const report = ref<DiskUsageReport | null>(null);
const scanned = ref(0);
const currentPath = ref('');
const tab = ref('overview');
const checkedLarge = ref<string[]>([]);
const checkedEmpty = ref<string[]>([]);
const PAGE_SIZE = 100;
const childPage = ref(1);
const largePage = ref(1);
const emptyPage = ref(1);
const dirPage = ref(1);
let unlistenProgress: (() => void) | null = null;
let scanToken = 0;

const childRows = computed(() => {
  const list = report.value?.children || [];
  const start = (childPage.value - 1) * PAGE_SIZE;
  return list.slice(start, start + PAGE_SIZE);
});
const largeRows = computed(() => {
  const list = report.value?.largeFiles || [];
  const start = (largePage.value - 1) * PAGE_SIZE;
  return list.slice(start, start + PAGE_SIZE);
});
const emptyRows = computed(() => {
  const list = (report.value?.emptyDirs || []).map((p) => ({ path: p, name: basename(p) || p }));
  const start = (emptyPage.value - 1) * PAGE_SIZE;
  return list.slice(start, start + PAGE_SIZE);
});
const dirRows = computed(() => {
  const list = report.value?.dirs || [];
  const start = (dirPage.value - 1) * PAGE_SIZE;
  return list.slice(start, start + PAGE_SIZE);
});

function onChildPage(p: number) {
  childPage.value = p;
}
function onLargePage(p: number) {
  largePage.value = p;
}
function onEmptyPage(p: number) {
  emptyPage.value = p;
}
function onDirPage(p: number) {
  dirPage.value = p;
}

function childPercent(size: number): number {
  const total = report.value?.totalSize || 0;
  if (!total) return 0;
  return Math.min(100, Math.max(0.5, (size / total) * 100));
}

async function startScan(dir: string) {
  const target = (dir || '').trim();
  if (!target || !target.startsWith('/') || target === TRASH_PATH) {
    message.error('请选择一个本地文件夹或磁盘');
    return;
  }
  const token = ++scanToken;
  root.value = target;
  loading.value = true;
  error.value = '';
  scanned.value = 0;
  currentPath.value = '';
  checkedLarge.value = [];
  checkedEmpty.value = [];
  childPage.value = 1;
  largePage.value = 1;
  emptyPage.value = 1;
  dirPage.value = 1;
  try {
    const res = await api.diskUsageScan(target, 500);
    if (token !== scanToken) return;
    report.value = res;
    if (res.cancelled) message.info('扫描已取消');
  } catch (e) {
    if (token !== scanToken) return;
    error.value = extractError(e);
    report.value = null;
  } finally {
    if (token === scanToken) loading.value = false;
  }
}

async function cancelScan() {
  try {
    await api.diskUsageCancel();
  } catch {
    // ignore
  }
}

async function chooseFolder() {
  const dir = await pickDirectory('选择要分析的文件夹');
  if (dir) void startScan(dir);
}

function scanChild(path: string) {
  tab.value = 'overview';
  void startScan(path);
}

async function locate(path: string, isDir: boolean) {
  try {
    if (isDir) {
      await fs.navigate(path);
    } else {
      await fs.navigate(parentPath(path));
      fs.selectSingle(path);
    }
    close();
  } catch (e) {
    message.error(extractError(e));
  }
}

function confirmDelete(paths: string[], onDone: () => void) {
  if (!paths.length) return;
  dialog.warning({
    title: '永久删除',
    content: `确定要永久删除选中的 ${paths.length} 项吗？此操作不可恢复。`,
    positiveText: '永久删除',
    negativeText: '取消',
    onPositiveClick: async () => {
      try {
        await api.permanentDelete(paths);
        message.success(`已删除 ${paths.length} 项`);
        window.dispatchEvent(new Event('fm:refresh-all'));
        onDone();
      } catch (e) {
        message.error(extractError(e));
      }
    },
  });
}

function largeRowKey(r: DiskUsageFile) {
  return r.path;
}
function emptyRowKey(r: { path: string }) {
  return r.path;
}
function dirRowKey(r: DiskUsageDir) {
  return r.path;
}

function onLargeChecked(keys: Array<string | number>) {
  checkedLarge.value = keys.map(String);
}

function onEmptyChecked(keys: Array<string | number>) {
  checkedEmpty.value = keys.map(String);
}

function deleteSelectedLarge() {
  const paths = [...checkedLarge.value];
  confirmDelete(paths, () => void startScan(root.value));
}

function deleteSelectedEmpty() {
  const paths = [...checkedEmpty.value];
  confirmDelete(paths, () => void startScan(root.value));
}

function csvCell(v: unknown): string {
  const s = String(v ?? '');
  return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
}

async function exportReport() {
  const r = report.value;
  if (!r) return;
  const safeName = (r.name || 'disk').replace(/[\\/:*?"<>|]/g, '_');
  const savePath = await pickSavePath('导出磁盘分析报告', `disk-usage-${safeName}.csv`, [
    { name: 'CSV', extensions: ['csv'] },
  ]);
  if (!savePath) return;
  const lines: string[] = [];
  lines.push(
    [t('类型'), t('路径/名称'), t('大小(字节)'), t('文件数'), t('修改时间')].map(csvCell).join(',')
  );
  lines.push([t('汇总'), r.root, r.totalSize, r.totalFiles, ''].map(csvCell).join(','));
  for (const c of r.children) {
    lines.push([t('子目录'), c.path, c.size, c.fileCount, ''].map(csvCell).join(','));
  }
  for (const f of r.largeFiles) {
    lines.push([t('大文件'), f.path, f.size, '', new Date(f.modified).toISOString()].map(csvCell).join(','));
  }
  for (const p of r.emptyDirs) {
    lines.push([t('空文件夹'), p, 0, 0, ''].map(csvCell).join(','));
  }
  for (const d of r.dirs) {
    lines.push([t('目录'), d.path, d.size, d.fileCount, ''].map(csvCell).join(','));
  }
  try {
    await api.writeTextFile(savePath, '﻿' + lines.join('\n'));
    message.success('已导出磁盘分析报告');
  } catch (e) {
    message.error(extractError(e));
  }
}

function renderDiskName(name: string, path: string, isDir: boolean) {
  return h(
    NTooltip,
    { placement: 'top-start', style: 'max-width: 620px' },
    {
      trigger: () =>
        h('span', { class: 'name-cell', title: name }, [
          h(NIcon, { size: 15, component: iconComponent(isDir ? 'folder' : 'file') }),
          h('span', { class: 'cell-text' }, name),
        ]),
      default: () =>
        h('div', { class: 'disk-tip' }, [
          h('div', { class: 'disk-tip-name' }, name),
          h('div', { class: 'disk-tip-path' }, path),
        ]),
    }
  );
}

function renderDiskPath(path: string) {
  return h(
    NTooltip,
    { placement: 'top-start', style: 'max-width: 620px' },
    {
      trigger: () => h('span', { class: 'cell-text dim', title: path }, path),
      default: () => h('div', { class: 'disk-tip-path' }, path),
    }
  );
}

const largeColumns: DataTableColumns<DiskUsageFile> = [
  { type: 'selection', width: 40 },
  {
    key: 'name',
    title: '名称',
    minWidth: 180,
    ellipsis: true,
    render: (row) => renderDiskName(row.name, row.path, false),
  },
  {
    key: 'size',
    title: '大小',
    width: 100,
    render: (row) => formatSize(row.size, unit1024.value),
    sorter: (a, b) => a.size - b.size,
  },
  {
    key: 'modified',
    title: '修改时间',
    width: 150,
    render: (row) => formatDate(row.modified),
  },
  {
    key: 'path',
    title: '路径',
    minWidth: 240,
    ellipsis: true,
    render: (row) => renderDiskPath(row.path),
  },
  {
    key: 'actions',
    title: '操作',
    width: 130,
    render: (row) =>
      h('div', { style: 'display:flex;gap:4px' }, [
        h(
          NButton,
          { size: 'tiny', quaternary: true, onClick: () => void locate(row.path, false) },
          { default: () => '定位' }
        ),
        h(
          NButton,
          {
            size: 'tiny',
            quaternary: true,
            type: 'error',
            onClick: () => confirmDelete([row.path], () => void startScan(root.value)),
          },
          { default: () => '删除' }
        ),
      ]),
  },
];

const emptyColumns: DataTableColumns<{ path: string; name: string }> = [
  { type: 'selection', width: 40 },
  {
    key: 'name',
    title: '名称',
    minWidth: 180,
    ellipsis: true,
    render: (row) => renderDiskName(row.name, row.path, true),
  },
  {
    key: 'path',
    title: '路径',
    minWidth: 380,
    ellipsis: true,
    render: (row) => renderDiskPath(row.path),
  },
  {
    key: 'actions',
    title: '操作',
    width: 130,
    render: (row) =>
      h('div', { style: 'display:flex;gap:4px' }, [
        h(
          NButton,
          { size: 'tiny', quaternary: true, onClick: () => void locate(row.path, true) },
          { default: () => '定位' }
        ),
        h(
          NButton,
          {
            size: 'tiny',
            quaternary: true,
            type: 'error',
            onClick: () => confirmDelete([row.path], () => void startScan(root.value)),
          },
          { default: () => '删除' }
        ),
      ]),
  },
];

const dirColumns: DataTableColumns<DiskUsageDir> = [
  {
    key: 'name',
    title: '名称',
    minWidth: 160,
    ellipsis: true,
    render: (row) => renderDiskName(row.name, row.path, true),
  },
  {
    key: 'size',
    title: '大小',
    width: 100,
    render: (row) => formatSize(row.size, unit1024.value),
    sorter: (a, b) => a.size - b.size,
  },
  {
    key: 'files',
    title: '文件数',
    width: 80,
    render: (row) => String(row.fileCount),
  },
  {
    key: 'path',
    title: '路径',
    minWidth: 300,
    ellipsis: true,
    render: (row) => renderDiskPath(row.path),
  },
  {
    key: 'actions',
    title: '操作',
    width: 100,
    render: (row) =>
      h(
        NButton,
        { size: 'tiny', quaternary: true, onClick: () => void locate(row.path, true) },
        { default: () => '定位' }
      ),
  },
];

function close() {
  scanToken++;
  if (loading.value) {
    void api.diskUsageCancel().catch(() => {});
  }
  loading.value = false;
  ui.closeDiskUsage();
}

watch(
  () => ui.diskUsage.visible,
  async (visible) => {
    if (!visible) return;
    const target = ui.diskUsage.root || fs.home || (await api.getHome());
    // 同一路径关闭再打开时保留上一次扫描结果；路径变化才重新分析
    if (report.value && root.value === target && !error.value) {
      return;
    }
    tab.value = 'overview';
    report.value = null;
    error.value = '';
    void startScan(target);
  }
);

onMounted(async () => {
  try {
    unlistenProgress = await listen<{ scanned?: number; currentPath?: string; done?: boolean }>(
      'disk-scan-progress',
      (ev) => {
        if (ev.payload?.scanned) scanned.value = ev.payload.scanned;
        if (ev.payload?.currentPath !== undefined) currentPath.value = ev.payload.currentPath || '';
      }
    );
  } catch {
    // ignore
  }
});

onBeforeUnmount(() => {
  if (unlistenProgress) unlistenProgress();
});
</script>

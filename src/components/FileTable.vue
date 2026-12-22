<template>
  <div
    ref="wrapRef"
    class="file-table-wrap"
    :class="{ 'no-table-borders': !settings.showTableBorders }"
    @mousedown="onWrapMouseDown"
    @contextmenu.prevent="onWrapContextMenu"
  >
    <div v-if="tab?.searchActive" class="search-banner">
      <n-icon :size="15" :component="iconComponent('search')" />
      <span class="search-banner-text">
        “{{ tab.searchQuery }}” 的搜索结果：{{ tab.searchResults.length }} 项
        <template v-if="tab.searchLoading">（搜索中…）</template>
      </span>
      <n-button size="tiny" @click="closeSearch">返回文件夹</n-button>
    </div>
    <div v-if="tab?.error" class="error-banner">
      <n-icon :size="15" :component="iconComponent('error')" />
      <span>{{ tab.error }}</span>
      <n-button size="tiny" @click="fs.refresh()">重试</n-button>
    </div>

    <template v-if="!isIconsView">
      <div ref="hostRef" class="table-host">
        <n-data-table
          ref="tableRef"
          :columns="columns"
          :data="rows"
          :row-key="rowKey"
          :row-props="rowProps"
          :row-class-name="rowClassName"
          :virtual-scroll="true"
          :max-height="tableHeight"
          :min-row-height="30"
          :bordered="false"
          :bottom-bordered="false"
          :single-line="true"
          size="small"
          :on-unstable-column-resize="onColResize"
        >
          <template #empty>
            <span />
          </template>
        </n-data-table>
      </div>
    </template>
    <template v-else>
      <div class="icons-view" :style="iconsGridStyle">
        <div
          v-for="(row, i) in rows"
          :key="row.path"
          class="icon-cell"
          :class="{
            selected: isSelected(row.path),
            focused: tab?.focused === row.path,
            cut: isCut(row.path),
            hidden: row.isHidden,
            'drop-target': dropTarget === row.path,
          }"
          :data-path="row.path"
          :data-row-is-dir="row.isDir ? 'true' : 'false'"
          :style="iconCellStyle"
          @mousedown.left="onIconMouseDown($event, row, i)"
          @dblclick="fs.openRow(row)"
          @contextmenu.prevent.stop="onRowContextMenu($event, row)"
        >
          <img
            v-if="iconThumb(row)"
            :src="iconThumb(row) || ''"
            class="icon-cell-thumb"
            :style="{ width: iconPx + 'px', height: iconPx + 'px' }"
            draggable="false"
            alt=""
          />
          <n-icon
            v-else
            :size="iconPx"
            :component="iconComponent(iconKey(row))"
            class="icon-cell-ico"
            :class="'ico-' + iconKey(row)"
          />
          <rename-input
            v-if="tab?.renamingPath === row.path"
            :initial="row.name"
            :is-dir="row.isDir"
            @commit="onRenameCommit"
            @cancel="fs.cancelRename()"
          />
          <div v-else class="icon-cell-name" :title="row.name">
            {{ displayName(row.name, row.isDir, showExtensions) }}
          </div>
        </div>
      </div>
    </template>

    <div v-if="tab?.loading && !rows.length" class="table-status">
      <n-spin size="small" /> <span>加载中…</span>
    </div>
    <div v-else-if="!rows.length" class="table-status empty">
      <n-empty
        size="small"
        :description="
          tab?.searchActive
            ? tab?.searchLoading
              ? '搜索中…'
              : '没有匹配的搜索结果'
            : tab?.filterQuery || fs.hasAttrFilter
              ? '没有匹配的项目'
              : '此文件夹为空'
        "
      />
    </div>

    <!-- 框选矩形 -->
    <div v-if="marquee" class="marquee-box" :style="marqueeStyle" />

    <!-- 拖拽幽灵 -->
    <div
      v-if="drag"
      class="drag-ghost"
      :style="{ left: drag.x + 14 + 'px', top: drag.y + 14 + 'px' }"
    >
      <n-icon :size="15" :component="iconComponent(drag.copy ? 'copy' : 'open')" />
      <span>{{ drag.label }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  computed,
  h,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  watch,
  type CSSProperties,
} from 'vue';
import {
  NButton,
  NDataTable,
  NEmpty,
  NIcon,
  NInput,
  NSpin,
  type DataTableColumns,
  type DataTableCreateRowKey,
} from 'naive-ui';
import type { SortKey } from '../types';
import type { RowItem } from '../stores/fs';
import { usePaneFs } from '../stores/pane';
import { useSettingsStore } from '../stores/settings';
import { useUiStore } from '../stores/ui';
import { icon, iconComponent } from '../icons';
import { fitColumnWidths, MIN_COLUMN_WIDTHS } from '../utils/columns';
import { api, pickDirectory } from '../services/api';
import {
  basename,
  displayName,
  joinPath,
  parentPath,
  TRASH_PATH,
} from '../utils/path';
import { formatDate, formatSize, iconKey, isArchiveName, isThumbnailable, typeLabel } from '../utils/format';
import { getThumbnail } from '../services/thumbnails';
import RenameInput from './RenameInput.vue';

const fs = usePaneFs();
const settingsStore = useSettingsStore();
const ui = useUiStore();

const tab = computed(() => fs.activeTab);
const rows = computed(() => fs.displayRows);
const settings = computed(() => settingsStore.settings);
const showExtensions = computed(() => settings.value.showExtensions);
const isIconsView = computed(() => settings.value.viewMode === 'icons');

const wrapRef = ref<HTMLElement | null>(null);
const hostRef = ref<HTMLElement | null>(null);
const tableRef = ref();
const tableHeight = ref(420);
const containerWidth = ref(1000);

let ro: ResizeObserver | null = null;
function observeHost() {
  ro?.disconnect();
  if (hostRef.value) {
    tableHeight.value = Math.max(120, Math.floor(hostRef.value.clientHeight || 420));
    containerWidth.value = Math.max(320, Math.floor(hostRef.value.clientWidth || 1000));
    ro = new ResizeObserver((entries) => {
      const rect = entries[0]?.contentRect;
      if (!rect) return;
      if (rect.height > 60) tableHeight.value = Math.floor(rect.height);
      if (rect.width > 200) containerWidth.value = Math.floor(rect.width);
    });
    ro.observe(hostRef.value);
  }
}

onMounted(() => {
  observeHost();
});
watch(
  () => settings.value.viewMode,
  async () => {
    await nextTick();
    observeHost();
  }
);
// 容器宽度变化（切换侧边栏、缩放窗口）后清掉 Naive 内部缓存的拖拽列宽，
// 让列宽按新容器宽度重新分配，避免出现横向滚动把“大小”列挤出可视区
watch(containerWidth, async () => {
  await nextTick();
  try {
    tableRef.value?.clearResizableWidth?.();
  } catch {
    // ignore
  }
});
onBeforeUnmount(() => {
  ro?.disconnect();
  clearHover();
});

watch(
  () => tab.value?.focused,
  async (p) => {
    if (!p) return;
    const idx = rows.value.findIndex((r) => r.path === p);
    if (idx >= 0) {
      try {
        tableRef.value?.scrollTo?.({ index: idx, behavior: 'auto' });
      } catch {
        // ignore
      }
    }
  }
);

// ---- 图标视图尺寸 ----
const ICON_PRESETS = {
  sm: { px: 32, w: 92, h: 86 },
  md: { px: 48, w: 112, h: 104 },
  lg: { px: 64, w: 132, h: 124 },
  xl: { px: 96, w: 170, h: 164 },
} as const;

const iconPx = computed(() => ICON_PRESETS[settings.value.iconSize].px);
const iconsGridStyle = computed<CSSProperties>(() => ({
  gridTemplateColumns: `repeat(auto-fill, minmax(${ICON_PRESETS[settings.value.iconSize].w}px, 1fr))`,
}));
const iconCellStyle = computed<CSSProperties>(() => ({
  height: `${ICON_PRESETS[settings.value.iconSize].h}px`,
}));

function iconThumb(row: RowItem): string | null {
  if (!isThumbnailable(row)) return null;
  return getThumbnail(row.path, Math.max(64, iconPx.value));
}

// ---- 表格列 ----
function renderHeader(key: SortKey, label: string) {
  const cur = fs.sortState;
  const active = cur.key === key;
  return h(
    'div',
    {
      class: ['col-title', active ? 'active' : ''],
      onClick: (e: MouseEvent) => {
        e.stopPropagation();
        fs.setSort(key);
      },
    },
    [
      h('span', label),
      active
        ? h(NIcon, {
            size: 12,
            component: iconComponent(cur.order === 'asc' ? 'chevronUp' : 'chevronDown'),
          })
        : null,
    ]
  );
}

function onRenameCommit(value: string) {
  fs.commitRename(value);
}

function renderName(row: RowItem) {
  if (tab.value?.renamingPath === row.path) {
    return h(RenameInput, {
      initial: row.name,
      isDir: row.isDir,
      onCommit: onRenameCommit,
      onCancel: () => fs.cancelRename(),
    });
  }
  const ik = iconKey(row);
  const thumb = isThumbnailable(row) ? getThumbnail(row.path, 128) : null;
  return h('div', { class: 'name-cell' }, [
    thumb
      ? h('img', {
          class: 'file-thumb',
          src: thumb,
          alt: '',
          draggable: false,
        })
      : h(NIcon, { size: 18, component: iconComponent(ik), class: 'file-ico ico-' + ik }),
    h(
      'span',
      { class: 'name-text' },
      displayName(row.name, row.isDir, showExtensions.value)
    ),
    row.isSymlink
      ? h(NIcon, {
          size: 13,
          component: iconComponent('link'),
          class: 'symlink-badge',
        })
      : null,
  ]);
}

const visibleColumnKeys = computed<string[]>(() => {
  const cv = settings.value.columnVisibility;
  const keys = ['name'];
  if (cv.modified) keys.push('modified');
  if (tab.value?.searchActive) keys.push('parent');
  if (cv.type) keys.push('type');
  if (cv.size) keys.push('size');
  return keys;
});

const columns = computed<DataTableColumns<RowItem>>(() => {
  const s = settings.value;
  const keys = visibleColumnKeys.value;
  const desired: Record<string, number> = {};
  for (const k of keys) {
    desired[k] = (s.columnWidths as unknown as Record<string, number>)[k] ?? 140;
  }
  const w = fitColumnWidths(desired, Math.max(320, containerWidth.value - 1));
  const avail = Math.max(320, containerWidth.value - 1);
  const minSum = keys.reduce((s, k) => s + (MIN_COLUMN_WIDTHS[k] ?? 60), 0);
  const maxOf = (k: string) =>
    Math.max(MIN_COLUMN_WIDTHS[k] ?? 60, avail - (minSum - (MIN_COLUMN_WIDTHS[k] ?? 60)));
  const cols: DataTableColumns<RowItem> = [];
  cols.push({
    key: 'name',
    title: () => renderHeader('name', '名称'),
    width: w.name,
    minWidth: MIN_COLUMN_WIDTHS.name,
    maxWidth: maxOf('name'),
    resizable: true,
    render: (row) => renderName(row),
  });
  if (s.columnVisibility.modified) {
    cols.push({
      key: 'modified',
      title: () => renderHeader('modified', '修改日期'),
      width: w.modified,
      minWidth: MIN_COLUMN_WIDTHS.modified,
      maxWidth: maxOf('modified'),
      resizable: true,
      render: (row) =>
        h('span', { class: 'cell-text' }, formatDate(row.modified)),
    });
  }
  if (tab.value?.searchActive) {
    cols.push({
      key: 'parent',
      title: () => h('span', { class: 'col-title' }, '所在位置'),
      width: w.parent,
      minWidth: MIN_COLUMN_WIDTHS.parent,
      maxWidth: maxOf('parent'),
      resizable: true,
      ellipsis: { tooltip: true },
      render: (row) =>
        h('span', { class: 'cell-text dim' }, row.parentPath || parentPath(row.path)),
    });
  }
  if (s.columnVisibility.type) {
    cols.push({
      key: 'type',
      title: () => renderHeader('type', '类型'),
      width: w.type,
      minWidth: MIN_COLUMN_WIDTHS.type,
      maxWidth: maxOf('type'),
      resizable: true,
      ellipsis: { tooltip: true },
      render: (row) => h('span', { class: 'cell-text' }, typeLabel(row)),
    });
  }
  if (s.columnVisibility.size) {
    cols.push({
      key: 'size',
      title: () => renderHeader('size', '大小'),
      width: w.size,
      minWidth: MIN_COLUMN_WIDTHS.size,
      maxWidth: maxOf('size'),
      resizable: true,
      align: 'right',
      render: (row) =>
        h(
          'span',
          { class: 'cell-text' },
          row.isDir ? '' : formatSize(row.size, s.unit1024)
        ),
    });
  }
  return cols;
});

function onColResize(
  _resizedWidth: number,
  limitedWidth: number,
  column: { key?: unknown },
  getColumnWidth: (key: string) => number | undefined
) {
  const keys = visibleColumnKeys.value;
  const ck = String(column?.key ?? '');
  if (!keys.includes(ck)) return;
  const cur: Record<string, number> = {};
  for (const k of keys) {
    cur[k] =
      getColumnWidth(k) ??
      (settingsStore.settings.columnWidths as unknown as Record<string, number>)[k] ??
      120;
  }
  const total = Math.max(320, containerWidth.value - 1);
  const ckWidth = Math.max(
    MIN_COLUMN_WIDTHS[ck] ?? 60,
    Math.min(Math.round(limitedWidth), total)
  );
  const others = keys.filter((k) => k !== ck);
  const othersDesired: Record<string, number> = {};
  for (const k of others) othersDesired[k] = cur[k];
  const fittedOthers = fitColumnWidths(othersDesired, Math.max(60, total - ckWidth));
  const widths = settingsStore.settings.columnWidths as unknown as Record<string, number>;
  widths[ck] = ckWidth;
  for (const k of others) {
    if (typeof fittedOthers[k] === 'number') widths[k] = fittedOthers[k];
  }
}

const rowKey: DataTableCreateRowKey<RowItem> = (row) => row.path;

function rowClassName(row: RowItem): string {
  const classes = ['file-row'];
  if (isSelected(row.path)) classes.push('row-selected');
  if (tab.value?.focused === row.path) classes.push('row-focused');
  if (isCut(row.path)) classes.push('row-cut');
  if (row.isHidden) classes.push('row-hidden');
  if (dropTarget.value === row.path) classes.push('row-drop-target');
  return classes.join(' ');
}

const rowProps = (row: RowItem, index: number) =>
  ({
    'data-path': row.path,
    'data-row-is-dir': row.isDir ? 'true' : 'false',
    onMousedown: (e: MouseEvent) => onRowMouseDown(e, row, index),
    onDblclick: (e: MouseEvent) => {
      e.preventDefault();
      e.stopPropagation();
      fs.openRow(row);
    },
    onContextmenu: (e: MouseEvent) => {
      e.preventDefault();
      e.stopPropagation();
      onRowContextMenu(e, row);
    },
  }) as Record<string, unknown>;

function isSelected(path: string): boolean {
  return tab.value?.selected.includes(path) ?? false;
}

function isCut(path: string): boolean {
  const c = fs.clipboardInfo;
  return c.cut && c.paths.includes(path);
}

function onRowMouseDown(e: MouseEvent, row: RowItem, index: number) {
  if (e.button !== 0) return;
  e.preventDefault();
  clearNativeSelection();
  if (tab.value?.renamingPath) return;
  fs.selectRowByIndex(index, e);
  startDragTracking(e, row);
}

function clearNativeSelection() {
  try {
    window.getSelection()?.removeAllRanges();
  } catch {
    // ignore
  }
}

function onIconMouseDown(e: MouseEvent, row: RowItem, index: number) {
  if (e.button !== 0) return;
  e.preventDefault();
  clearNativeSelection();
  if (tab.value?.renamingPath) return;
  fs.selectRowByIndex(index, e);
  startDragTracking(e, row);
}

// ---- 空白区域 ----
const marquee = ref<{ x: number; y: number; w: number; h: number } | null>(null);
const marqueeStyle = computed<CSSProperties>(() =>
  marquee.value
    ? {
        left: `${marquee.value.x}px`,
        top: `${marquee.value.y}px`,
        width: `${marquee.value.w}px`,
        height: `${marquee.value.h}px`,
      }
    : {}
);

function onWrapMouseDown(e: MouseEvent) {
  const t = e.target as HTMLElement | null;
  if (!t) return;
  if (t.closest('[data-path]')) return;
  if (t.closest('.search-banner') || t.closest('.error-banner')) return;
  if (t.closest('input') || t.closest('button') || t.closest('.n-data-table-th')) return;
  if (e.button !== 0) return;
  startMarquee(e);
}

function startMarquee(e: MouseEvent) {
  e.preventDefault();
  clearNativeSelection();
  const startX = e.clientX;
  const startY = e.clientY;
  let moved = false;
  const additive = e.ctrlKey || e.metaKey || e.shiftKey;
  const baseSelected = additive ? [...fs.selectedPaths] : [];

  const onMove = (ev: MouseEvent) => {
    if (!moved && Math.hypot(ev.clientX - startX, ev.clientY - startY) < 4) return;
    moved = true;
    const x = Math.min(startX, ev.clientX);
    const y = Math.min(startY, ev.clientY);
    const w = Math.abs(ev.clientX - startX);
    const h = Math.abs(ev.clientY - startY);
    marquee.value = { x, y, w, h };
    const wrap = wrapRef.value;
    if (!wrap) return;
    const hits: string[] = [];
    wrap.querySelectorAll<HTMLElement>('[data-path]').forEach((el) => {
      const r = el.getBoundingClientRect();
      if (r.right < x || r.left > x + w || r.bottom < y || r.top > y + h) return;
      const p = el.dataset.path;
      if (p && !hits.includes(p)) hits.push(p);
    });
    const ordered = fs.orderedIds.filter((id) => hits.includes(id));
    fs.setSelection(
      additive ? Array.from(new Set([...baseSelected, ...ordered])) : ordered
    );
  };

  const onUp = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
    marquee.value = null;
    if (!moved) fs.clearSelection();
  };

  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', onUp);
}

function onWrapContextMenu(e: MouseEvent) {
  const t = e.target as HTMLElement | null;
  if (!t) return;
  if (t.closest('[data-path]')) return;
  if (t.closest('.search-banner') || t.closest('.error-banner')) return;
  if (t.closest('.n-data-table-th')) return;
  onBlankContextMenu(e);
}

// ---- 拖拽 ----
interface DragState {
  paths: string[];
  x: number;
  y: number;
  copy: boolean;
  label: string;
}
const drag = ref<DragState | null>(null);
const dropTarget = ref<string | null>(null);
let hoveredEl: HTMLElement | null = null;

function clearHover() {
  if (hoveredEl) {
    hoveredEl.classList.remove('drop-hover');
    hoveredEl = null;
  }
}

function findDropTarget(x: number, y: number): { path: string | null; el: HTMLElement | null } {
  const el = document.elementFromPoint(x, y) as HTMLElement | null;
  if (!el) return { path: null, el: null };
  const dropEl = el.closest('[data-drop-path]') as HTMLElement | null;
  if (dropEl?.dataset.dropPath) {
    return { path: dropEl.dataset.dropPath, el: dropEl };
  }
  const rowEl = el.closest('[data-row-is-dir="true"]') as HTMLElement | null;
  if (rowEl?.dataset.path) {
    return { path: rowEl.dataset.path, el: rowEl };
  }
  return { path: null, el: null };
}

function startDragTracking(e: MouseEvent, row: RowItem) {
  const startX = e.clientX;
  const startY = e.clientY;
  const paths = fs.selectedPaths.includes(row.path)
    ? [...fs.selectedPaths]
    : [row.path];
  let active = false;
  let nativeStarted = false;

  const detach = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
    document.removeEventListener('mouseleave', onLeave);
    document.body.classList.remove('is-file-dragging');
    drag.value = null;
    dropTarget.value = null;
    clearHover();
  };

  const startNativeDrag = () => {
    if (nativeStarted) return;
    nativeStarted = true;
    detach();
    api.beginFileDrag(paths).catch((e) => {
      api.logClient(`begin_file_drag failed: ${String((e as { message?: string })?.message || e)}`).catch(() => {});
    });
  };

  const onLeave = () => {
    if (!active) return;
    startNativeDrag();
  };

  const onMove = (ev: MouseEvent) => {
    if (nativeStarted) return;
    if (!active) {
      if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
      active = true;
      document.body.classList.add('is-file-dragging');
    }
    // 拖出应用窗口：切换为 macOS 原生拖拽，支持拖到 Finder / 其他应用 / 其他窗口
    const outside =
      ev.clientX < 0 ||
      ev.clientY < 0 ||
      ev.clientX > window.innerWidth ||
      ev.clientY > window.innerHeight;
    if (outside) {
      startNativeDrag();
      return;
    }
    const copy = false;
    drag.value = {
      paths,
      x: ev.clientX,
      y: ev.clientY,
      copy,
      label: `${copy ? '复制' : '移动'} ${paths.length} 项`,
    };
    const { path, el } = findDropTarget(ev.clientX, ev.clientY);
    if (path && paths.includes(path)) {
      clearHover();
      dropTarget.value = null;
      return;
    }
    if (hoveredEl !== el) {
      clearHover();
      hoveredEl = el;
      hoveredEl?.classList.add('drop-hover');
    }
    dropTarget.value = path;
  };

  const onUp = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
    document.removeEventListener('mouseleave', onLeave);
    document.body.classList.remove('is-file-dragging');
    if (nativeStarted) return;
    if (active) {
      const target = dropTarget.value;
      const copy = false;
      drag.value = null;
      dropTarget.value = null;
      clearHover();
      if (target) fs.transferPathsTo(target, paths, copy);
    }
  };

  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', onUp);
  document.addEventListener('mouseleave', onLeave);
}

// ---- 右键菜单 ----
const SORT_LABELS: Record<SortKey, string> = {
  name: '名称',
  modified: '修改日期',
  created: '创建日期',
  type: '类型',
  size: '大小',
};

function buildSortSubmenu() {
  const cur = fs.sortState;
  return (Object.keys(SORT_LABELS) as SortKey[]).map((k) => ({
    label: `${SORT_LABELS[k]}${cur.key === k ? (cur.order === 'asc' ? ' ↑' : ' ↓') : ''}`,
    key: `sort:${k}`,
  }));
}

function applyViewMenuKey(key: string) {
  const s = settingsStore.settings;
  if (key.startsWith('view:')) {
    s.viewMode = key.slice(5) as 'details' | 'icons';
  } else if (key.startsWith('iconsize:')) {
    s.iconSize = key.slice(9) as 'sm' | 'md' | 'lg' | 'xl';
  } else if (key === 'toggle:hidden') {
    s.showHidden = !s.showHidden;
  } else if (key === 'toggle:ext') {
    s.showExtensions = !s.showExtensions;
  } else if (key.startsWith('col:')) {
    const col = key.slice(4) as 'modified' | 'type' | 'size';
    s.columnVisibility[col] = !s.columnVisibility[col];
  }
}

async function onRowContextMenu(e: MouseEvent, row: RowItem) {
  const t = tab.value;
  if (!t || t.path === TRASH_PATH) return;
  if (!t.selected.includes(row.path)) fs.selectSingle(row.path);
  if (t.focused !== row.path) t.focused = row.path;
  const selected = [...fs.selectedPaths];
  const single = selected.length === 1;
  const options: any[] = [
    {
      label: selected.length > 1 ? `打开 ${selected.length} 项` : '打开',
      key: 'open',
      icon: () => icon('open'),
    },
    {
      label: selected.length > 1 ? `打开方式（${selected.length} 项）` : '打开方式',
      key: 'openwith',
      icon: () => icon('app'),
    },
    ...(!row.isDir && isArchiveName(row.name) && single
      ? [{ label: '打开压缩包', key: 'openarchive', icon: () => icon('archive') }]
      : []),
    { type: 'divider', key: 'd1' },
    { label: '剪切', key: 'cut', icon: () => icon('cut') },
    { label: '复制', key: 'copy', icon: () => icon('copy') },
    { label: '粘贴到此处', key: 'paste', icon: () => icon('paste'), disabled: !row.isDir },
    { label: '复制路径', key: 'copypath', icon: () => icon('copyPath') },
    {
      label: '复制为',
      key: 'copyas',
      icon: () => icon('copy'),
      children: [
        { label: '文件名', key: 'copyas:name' },
        { label: '完整路径', key: 'copyas:path' },
        { label: 'file:// URI', key: 'copyas:uri' },
        { label: 'Markdown 链接', key: 'copyas:md' },
      ],
    },
    { label: '复制到…', key: 'copyto', icon: () => icon('folderOpen') },
    { label: '移动到…', key: 'moveto', icon: () => icon('folderOpen') },
    { label: '压缩为 ZIP', key: 'compress', icon: () => icon('archive') },
    { label: '压缩为…（7Z / 加密 / 分卷）', key: 'compress_adv', icon: () => icon('archive') },
    {
      label: '发送到',
      key: 'sendto',
      icon: () => icon('share'),
      children: [
        { label: '桌面', key: 'send:Desktop' },
        { label: '下载', key: 'send:Downloads' },
        { label: '文稿', key: 'send:Documents' },
        { type: 'divider', key: 'sd' },
        { label: '回收站', key: 'send:trash' },
      ],
    },
    {
      label: settingsStore.settings.pinnedPaths.includes(row.path)
        ? '取消固定快速访问'
        : '固定到快速访问',
      key: settingsStore.settings.pinnedPaths.includes(row.path) ? 'unpin' : 'pin',
      icon: () => icon('pin'),
      disabled: !row.isDir,
    },
    { type: 'divider', key: 'd2' },
    { label: '重命名', key: 'rename', icon: () => icon('rename'), disabled: !single },
    { label: '批量重命名…', key: 'batchrename', icon: () => icon('rename'), disabled: selected.length < 2 },
    { label: '创建符号链接', key: 'symlink', icon: () => icon('link'), disabled: !single },
    { label: row.isHidden ? '取消隐藏' : '隐藏', key: 'togglehidden', icon: () => icon(row.isHidden ? 'eye' : 'eyeOff') },
    { label: row.readonly ? '取消只读' : '设为只读', key: 'togglereadonly', icon: () => icon(row.readonly ? 'lockOpen' : 'lock') },
    { label: '删除', key: 'delete', icon: () => icon('delete') },
    { label: '永久删除', key: 'permdelete', icon: () => icon('delete') },
    { type: 'divider', key: 'd3' },
    { label: '快速预览', key: 'quicklook', icon: () => icon('eye'), disabled: !single },
    { label: '在 Finder 中显示', key: 'reveal', icon: () => icon('link') },
    { label: '在终端中打开', key: 'terminal', icon: () => icon('terminal') },
    { type: 'divider', key: 'd4' },
    {
      label: selected.length > 1 ? `属性（${selected.length} 项）` : '属性',
      key: 'props',
      icon: () => icon('info'),
    },
  ];
  ui.openContextMenu(e, options, async (key) => {
    switch (key) {
      case 'open':
        fs.openPaths(selected.length ? selected : [row.path]);
        break;
      case 'openwith':
        ui.openOpenWith(selected.length ? selected : [row.path]);
        break;
      case 'openarchive':
        ui.openArchive(row.path);
        break;
      case 'cut':
        fs.copySelected(true);
        break;
      case 'copy':
        fs.copySelected(false);
        break;
      case 'paste':
        fs.paste(row.path);
        break;
      case 'copypath':
        await copyText(selected.join('\n'));
        break;
      case 'copyas:name':
        await copyText(selected.map((p) => basename(p)).join('\n'));
        break;
      case 'copyas:path':
        await copyText(selected.join('\n'));
        break;
      case 'copyas:uri':
        await copyText(selected.map((p) => `file://${encodeURI(p)}`).join('\n'));
        break;
      case 'copyas:md':
        await copyText(
          selected
            .map((p) => `[${basename(p)}](file://${encodeURI(p)})`)
            .join('\n')
        );
        break;
      case 'copyto': {
        const dir = await pickDirectory('选择复制到的文件夹');
        if (dir) await fs.transferPathsTo(dir, selected, true);
        break;
      }
      case 'compress':
        await fs.compressPaths(selected);
        break;
      case 'compress_adv':
        ui.openCompress(selected);
        break;
      case 'batchrename':
        ui.openBatchRename(selected);
        break;
      case 'togglehidden':
        await fs.setAttributes(selected, { hidden: !row.isHidden });
        break;
      case 'togglereadonly':
        await fs.setAttributes(selected, { readonly: !row.readonly });
        break;
      case 'moveto': {
        const dir = await pickDirectory('选择移动到的文件夹');
        if (dir) await fs.transferPathsTo(dir, selected, false);
        break;
      }
      case 'send:trash':
        fs.deletePaths(selected, false);
        break;
      case 'send:Desktop':
      case 'send:Downloads':
      case 'send:Documents': {
        const folder = key.slice(5);
        const dest = joinPath(fs.home, folder);
        if (dest !== fs.activeTab?.path) {
          await fs.transferPathsTo(dest, selected, true);
        }
        break;
      }
      case 'symlink':
        fs.createSymlink(row.path);
        break;
      case 'pin':
        if (!settingsStore.settings.pinnedPaths.includes(row.path)) {
          settingsStore.settings.pinnedPaths.push(row.path);
        }
        break;
      case 'unpin':
        settingsStore.settings.pinnedPaths = settingsStore.settings.pinnedPaths.filter(
          (p) => p !== row.path
        );
        break;
      case 'rename':
        fs.startRename(row.path);
        break;
      case 'delete':
        fs.deletePaths(selected, false);
        break;
      case 'permdelete':
        fs.deletePaths(selected, true);
        break;
      case 'quicklook':
        fs.quickLook(row.path);
        break;
      case 'reveal':
        fs.revealInFinder(row.path);
        break;
      case 'terminal':
        fs.openTerminal(row.path);
        break;
      case 'props':
        if (selected.length > 1) {
          const set = new Set(selected);
          ui.openMultiProperties(
            rows.value
              .filter((r) => set.has(r.path))
              .map((r) => ({ name: r.name, path: r.path, isDir: r.isDir, size: r.size }))
          );
        } else {
          ui.openProperties(row.path);
        }
        break;
    }
  });
}

async function copyText(text: string) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const ta = document.createElement('textarea');
    ta.value = text;
    document.body.appendChild(ta);
    ta.select();
    try {
      document.execCommand('copy');
    } catch {
      // ignore
    }
    document.body.removeChild(ta);
  }
}

function onBlankContextMenu(e: MouseEvent) {
  const t = tab.value;
  if (!t || t.path === TRASH_PATH) return;
  const s = settingsStore.settings;
  const viewChildren = [
    { label: `${s.viewMode === 'details' ? '✓ ' : ''}详细信息`, key: 'view:details', icon: () => icon('list') },
    { label: `${s.viewMode === 'icons' ? '✓ ' : ''}图标`, key: 'view:icons', icon: () => icon('grid') },
    {
      label: '图标大小',
      key: 'iconsize',
      children: (['sm', 'md', 'lg', 'xl'] as const).map((k) => ({
        label: `${s.iconSize === k ? '✓ ' : ''}${{ sm: '小图标', md: '中图标', lg: '大图标', xl: '超大图标' }[k]}`,
        key: `iconsize:${k}`,
      })),
    },
    { type: 'divider', key: 'vd1' },
    { label: `${s.showHidden ? '✓ ' : ''}显示隐藏文件`, key: 'toggle:hidden' },
    { label: `${s.showExtensions ? '✓ ' : ''}显示文件扩展名`, key: 'toggle:ext' },
  ];
  const options: any[] = [
    { label: '查看', key: 'view', icon: () => icon('grid'), children: viewChildren },
    { label: '排序方式', key: 'sortmenu', icon: () => icon('sort'), children: buildSortSubmenu() },
    { type: 'divider', key: 'd1' },
    { label: '刷新', key: 'refresh', icon: () => icon('refresh') },
    { label: '新建', key: 'new', icon: () => icon('add'), children: [
      { label: '文件夹', key: 'new:folder', icon: () => icon('folderAdd') },
      { label: '文本文档', key: 'new:text', icon: () => icon('documentAdd') },
    ] },
    { label: '粘贴', key: 'paste', icon: () => icon('paste') },
    { type: 'divider', key: 'd2' },
    { label: '在终端中打开', key: 'terminal', icon: () => icon('terminal') },
    { label: '查找重复文件…', key: 'duplicates', icon: () => icon('copy') },
    { label: '快捷键速查', key: 'shortcuts', icon: () => icon('info') },
    { label: '属性', key: 'props', icon: () => icon('info') },
  ];
  ui.openContextMenu(e, options, (key) => {
    if (key.startsWith('sort:')) {
      const k = key.slice(5) as SortKey;
      if (fs.sortState.key === k) {
        settingsStore.setSortForDir(t.path, k, fs.sortState.order === 'asc' ? 'desc' : 'asc');
      } else {
        settingsStore.setSortForDir(t.path, k, 'asc');
      }
      return;
    }
    if (key.startsWith('view:') || key.startsWith('iconsize:') || key.startsWith('toggle:') || key.startsWith('col:')) {
      applyViewMenuKey(key);
      return;
    }
    switch (key) {
      case 'refresh':
        fs.refresh();
        break;
      case 'new:folder':
        fs.createFolder();
        break;
      case 'new:text':
        fs.createTextFile();
        break;
      case 'paste':
        fs.paste();
        break;
      case 'terminal':
        fs.openTerminal(t.path);
        break;
      case 'duplicates':
        ui.openDuplicates(t.path);
        break;
      case 'shortcuts':
        ui.shortcutsVisible = true;
        break;
      case 'props':
        ui.openProperties(t.path);
        break;
    }
  });
}

function closeSearch() {
  fs.clearSearch();
}
</script>
<template>
  <div class="command-bar">
    <n-dropdown
      trigger="click"
      placement="bottom-start"
      size="small"
      :options="newOptions"
      :disabled="isTrash"
      @select="onNewSelect"
    >
      <n-button quaternary size="small" :disabled="isTrash" title="新建">
        <template #icon><n-icon :component="iconComponent('add')" /></template>
        新建
      </n-button>
    </n-dropdown>

    <n-divider vertical />

    <button class="cmd-btn" :disabled="!hasSelection || isTrash" title="剪切 (Ctrl+X)" @click="fs.copySelected(true)">
      <n-icon :size="17" :component="iconComponent('cut')" />
    </button>
    <button class="cmd-btn" :disabled="!hasSelection || isTrash" title="复制 (Ctrl+C)" @click="fs.copySelected(false)">
      <n-icon :size="17" :component="iconComponent('copy')" />
    </button>
    <button class="cmd-btn" :disabled="isTrash" title="粘贴 (Ctrl+V)" @click="fs.paste()">
      <n-icon :size="17" :component="iconComponent('paste')" />
    </button>
    <button class="cmd-btn" :disabled="!canRename" title="重命名 (F2)" @click="fs.startRename()">
      <n-icon :size="17" :component="iconComponent('rename')" />
    </button>
    <button class="cmd-btn" :disabled="!hasSelection || isTrash" title="删除 (Delete)" @click="fs.deleteSelected(false)">
      <n-icon :size="17" :component="iconComponent('delete')" />
    </button>

    <n-divider vertical />

    <button class="cmd-btn" :disabled="!fs.historyStatus.canUndo" title="撤销 (Ctrl+Z)" @click="fs.undo()">
      <n-icon :size="17" :component="iconComponent('undo')" />
    </button>
    <button class="cmd-btn" :disabled="!fs.historyStatus.canRedo" title="重做 (Ctrl+Y)" @click="fs.redo()">
      <n-icon :size="17" :component="iconComponent('redo')" />
    </button>

    <n-divider vertical />

    <n-popover trigger="click" placement="bottom-start" :width="390" :show-arrow="false">
      <template #trigger>
        <n-button
          quaternary
          size="small"
          :disabled="isTrash"
          :class="{ 'filter-btn-active': hasFilter }"
          title="筛选"
        >
          <template #icon><n-icon :component="iconComponent('filter')" /></template>
          筛选
          <span v-if="hasFilter" class="filter-badge"></span>
        </n-button>
      </template>
      <div class="filter-panel">
        <div class="filter-title">按属性筛选</div>
        <div class="filter-row">
          <label>名称正则</label>
          <n-input
            :value="filter.nameRegex"
            size="small"
            clearable
            placeholder="名称匹配（正则）"
            @update:value="(v: string) => fs.setAttrFilter({ nameRegex: v || '' })"
          />
        </div>
        <div v-if="regexInvalid" class="filter-error">正则表达式无效</div>
        <div class="filter-row">
          <label>文件名后缀</label>
          <n-input
            :value="filter.extensions"
            size="small"
            clearable
            placeholder="如 jpg, png, txt"
            @update:value="(v: string) => fs.setAttrFilter({ extensions: v || '' })"
          />
        </div>
        <div class="filter-row">
          <label>种类</label>
          <n-select
            :value="filter.kinds"
            size="small"
            multiple
            clearable
            :max-tag-count="2"
            :options="kindOptions"
            placeholder="全部种类"
            @update:value="(v: AttrFilterKind[]) => fs.setAttrFilter({ kinds: v || [] })"
          />
        </div>

        <div class="filter-row">
          <label>修改日期</label>
          <n-select
            :value="filter.modified.mode"
            size="small"
            :options="dateModeOptions"
            @update:value="(v: AttrFilterDateMode) => onDateModeChange('modified', v)"
          />
        </div>
        <div v-if="filter.modified.mode === 'month'" class="filter-row filter-subrow">
          <label></label>
          <div class="filter-inline">
            <n-select
              :value="filter.modified.year"
              size="small"
              :options="yearOptions"
              placeholder="年"
              @update:value="(v: number) => updateDate('modified', { year: v })"
            />
            <n-select
              :value="filter.modified.month"
              size="small"
              :options="monthOptions"
              placeholder="月"
              @update:value="(v: number) => updateDate('modified', { month: v })"
            />
          </div>
        </div>
        <div v-if="filter.modified.mode === 'range'" class="filter-row filter-subrow">
          <label></label>
          <n-date-picker
            :value="rangeValue('modified')"
            type="daterange"
            size="small"
            clearable
            class="filter-range-picker"
            @update:value="(v: [number, number] | null) => onRangeChange('modified', v)"
          />
        </div>

        <div class="filter-row">
          <label>创建日期</label>
          <n-select
            :value="filter.created.mode"
            size="small"
            :options="dateModeOptions"
            @update:value="(v: AttrFilterDateMode) => onDateModeChange('created', v)"
          />
        </div>
        <div v-if="filter.created.mode === 'month'" class="filter-row filter-subrow">
          <label></label>
          <div class="filter-inline">
            <n-select
              :value="filter.created.year"
              size="small"
              :options="yearOptions"
              placeholder="年"
              @update:value="(v: number) => updateDate('created', { year: v })"
            />
            <n-select
              :value="filter.created.month"
              size="small"
              :options="monthOptions"
              placeholder="月"
              @update:value="(v: number) => updateDate('created', { month: v })"
            />
          </div>
        </div>
        <div v-if="filter.created.mode === 'range'" class="filter-row filter-subrow">
          <label></label>
          <n-date-picker
            :value="rangeValue('created')"
            type="daterange"
            size="small"
            clearable
            class="filter-range-picker"
            @update:value="(v: [number, number] | null) => onRangeChange('created', v)"
          />
        </div>

        <div class="filter-row">
          <label>大小 (MB)</label>
          <div class="filter-size-row">
            <n-input-number
              :value="filter.minSizeMb"
              size="small"
              :min="0"
              :show-button="false"
              placeholder="最小"
              @update:value="(v: number | null) => fs.setAttrFilter({ minSizeMb: v })"
            />
            <span class="filter-size-sep">–</span>
            <n-input-number
              :value="filter.maxSizeMb"
              size="small"
              :min="0"
              :show-button="false"
              placeholder="最大"
              @update:value="(v: number | null) => fs.setAttrFilter({ maxSizeMb: v })"
            />
          </div>
        </div>
        <div class="filter-hint">后缀与大小筛选仅对文件生效</div>
        <div class="filter-actions">
          <n-button size="tiny" :disabled="!hasFilter" @click="fs.clearAttrFilter()">
            清除筛选
          </n-button>
          <span class="filter-count">匹配 {{ fs.displayRows.length }} 项</span>
        </div>
      </div>
    </n-popover>

    <n-dropdown trigger="click" size="small" :options="sortOptions" @select="onSortSelect">
      <n-button quaternary size="small" :disabled="isTrash" title="排序方式">
        <template #icon><n-icon :component="iconComponent('sort')" /></template>
        排序
      </n-button>
    </n-dropdown>

    <n-dropdown trigger="click" size="small" :options="viewOptions" @select="onViewSelect">
      <n-button quaternary size="small" :disabled="isTrash" title="查看">
        <template #icon><n-icon :component="iconComponent('grid')" /></template>
        查看
      </n-button>
    </n-dropdown>

    <n-dropdown trigger="click" size="small" :options="toolsOptions" @select="onToolsSelect">
      <n-button quaternary size="small" title="工具">
        <template #icon><n-icon :component="iconComponent('more')" /></template>
        工具
      </n-button>
    </n-dropdown>

    <div class="cmd-spacer"></div>

    <button class="cmd-btn" title="显示/隐藏侧边栏" @click="ui.sidebarCollapsed = !ui.sidebarCollapsed">
      <n-icon :size="17" :component="iconComponent('panelLeft')" />
    </button>
    <button
      class="cmd-btn"
      :class="{ active: settingsStore.settings.previewVisible }"
      title="显示/隐藏预览窗格"
      @click="settingsStore.settings.previewVisible = !settingsStore.settings.previewVisible"
    >
      <n-icon :size="17" :component="iconComponent('panelRight')" />
    </button>
    <button
      class="cmd-btn"
      :class="{ active: settingsStore.settings.dualPane }"
      title="双栏模式"
      @click="toggleDualPane"
    >
      <n-icon :size="17" :component="iconComponent('dualPane')" />
    </button>
    <button class="cmd-btn" title="设置" @click="ui.settingsVisible = true">
      <n-icon :size="17" :component="iconComponent('settings')" />
    </button>
  </div>
</template>

<script setup lang="ts">
import { computed, h } from 'vue';
import {
  NButton,
  NDatePicker,
  NDivider,
  NDropdown,
  NIcon,
  NInput,
  NInputNumber,
  NPopover,
  NSelect,
} from 'naive-ui';
import { useActiveFs } from '../stores/pane';
import { useFsStore, useSecondaryFsStore } from '../stores/fs';
import { useSettingsStore } from '../stores/settings';
import { useUiStore } from '../stores/ui';
import { useRemoteStore } from '../stores/remote';
import { icon, iconComponent } from '../icons';
import { isLocalFsPath, isRootPath, TRASH_PATH } from '../utils/path';
import type {
  AttrFilterDateMode,
  AttrFilterKind,
  DateAttrFilter,
  IconSize,
  SortKey,
  ViewMode,
} from '../types';
import { isValidRegex } from '../utils/filter';

const fs = useActiveFs();
const primaryFs = useFsStore();
const secondaryFs = useSecondaryFsStore();
const settingsStore = useSettingsStore();
const ui = useUiStore();
const remoteStore = useRemoteStore();

const isTrash = computed(() => fs.activeTab?.path === TRASH_PATH);
const hasSelection = computed(() => fs.selectedPaths.length > 0);
const canRename = computed(() => hasSelection.value && !isTrash.value);
const filter = computed(() => fs.attrFilter);
const hasFilter = computed(() => fs.hasAttrFilter);

const kindOptions: { label: string; value: AttrFilterKind }[] = [
  { label: '文件夹', value: 'folder' },
  { label: '文档', value: 'document' },
  { label: '图片', value: 'image' },
  { label: '视频', value: 'video' },
  { label: '音频', value: 'audio' },
  { label: '压缩包', value: 'archive' },
  { label: '代码', value: 'code' },
  { label: '应用程序', value: 'app' },
  { label: '其他', value: 'other' },
];

const dateModeOptions: { label: string; value: AttrFilterDateMode }[] = [
  { label: '不限', value: 'any' },
  { label: '今天', value: 'today' },
  { label: '最近 7 天', value: '7d' },
  { label: '最近 30 天', value: '30d' },
  { label: '最近一年', value: 'year' },
  { label: '按年/月', value: 'month' },
  { label: '自定义范围', value: 'range' },
];

const currentYear = new Date().getFullYear();
const yearOptions = Array.from({ length: 50 }, (_, i) => {
  const y = currentYear - i;
  return { label: String(y), value: y };
});
const monthOptions = Array.from({ length: 12 }, (_, i) => ({
  label: `${String(i + 1).padStart(2, '0')}`,
  value: i + 1,
}));

const regexInvalid = computed(
  () => !!filter.value.nameRegex.trim() && !isValidRegex(filter.value.nameRegex)
);

function updateDate(which: 'modified' | 'created', patch: Partial<DateAttrFilter>) {
  const cur = filter.value[which];
  fs.setAttrFilter({ [which]: { ...cur, ...patch } });
}

function onDateModeChange(which: 'modified' | 'created', mode: AttrFilterDateMode) {
  const cur = filter.value[which];
  const patch: Partial<DateAttrFilter> = { mode };
  if (mode === 'month') {
    const now = new Date();
    if (cur.year == null) patch.year = now.getFullYear();
    if (cur.month == null) patch.month = now.getMonth() + 1;
  }
  updateDate(which, patch);
}

function rangeValue(which: 'modified' | 'created'): [number, number] | null {
  const d = filter.value[which];
  if (d.start == null && d.end == null) return null;
  if (d.start != null && d.end != null) return [d.start, d.end];
  if (d.start != null) return [d.start, d.start];
  return [d.end as number, d.end as number];
}

function onRangeChange(which: 'modified' | 'created', v: [number, number] | null) {
  updateDate(which, { start: v?.[0] ?? null, end: v?.[1] ?? null });
}

const newOptions = [
  { label: '文件夹', key: 'folder', icon: () => icon('folderAdd') },
  { label: '文本文档', key: 'text', icon: () => icon('documentAdd') },
];

const SORT_LABELS: Record<SortKey, string> = {
  name: '名称',
  modified: '修改日期',
  created: '创建日期',
  type: '类型',
  size: '大小',
};

const sortOptions = computed(() => {
  const cur = fs.sortState;
  const mark = (k: SortKey) => (cur.key === k ? (cur.order === 'asc' ? ' ↑' : ' ↓') : '');
  return (Object.keys(SORT_LABELS) as SortKey[]).map((k) => ({
    label: `${SORT_LABELS[k]}${mark(k)}`,
    key: `sort:${k}`,
  }));
});

const viewOptions = computed(() => {
  const s = settingsStore.settings;
  const sizeMarks: Record<IconSize, string> = {
    sm: '小图标',
    md: '中图标',
    lg: '大图标',
    xl: '超大图标',
  };
  const cols = [
    { label: `${s.columnVisibility.modified ? '✓ ' : ''}修改日期列`, key: 'col:modified' },
    { label: `${s.columnVisibility.type ? '✓ ' : ''}类型列`, key: 'col:type' },
    { label: `${s.columnVisibility.size ? '✓ ' : ''}大小列`, key: 'col:size' },
  ];
  return [
    { label: `${s.viewMode === 'details' ? '✓ ' : ''}详细信息`, key: 'view:details', icon: () => icon('list') },
    { label: `${s.viewMode === 'icons' ? '✓ ' : ''}图标`, key: 'view:icons', icon: () => icon('grid') },
    {
      label: '图标大小',
      key: 'iconsize',
      children: (Object.keys(sizeMarks) as IconSize[]).map((k) => ({
        label: `${s.iconSize === k ? '✓ ' : ''}${sizeMarks[k]}`,
        key: `iconsize:${k}`,
      })),
    },
    { type: 'divider', key: 'd1' },
    { label: `${s.showHidden ? '✓ ' : ''}显示隐藏文件`, key: 'toggle:hidden' },
    { label: `${s.showExtensions ? '✓ ' : ''}显示文件扩展名`, key: 'toggle:ext' },
    { type: 'divider', key: 'd2' },
    { label: '列显示', key: 'columns', children: cols },
  ];
});

function onNewSelect(key: string) {
  if (key === 'folder') fs.createFolder();
  else if (key === 'text') fs.createTextFile();
}

function onSortSelect(key: string) {
  if (key.startsWith('sort:')) {
    const k = key.slice(5) as SortKey;
    if (fs.sortState.key === k) {
      settingsStore.setSortForDir(fs.activeTab!.path, k, fs.sortState.order === 'asc' ? 'desc' : 'asc');
    } else {
      settingsStore.setSortForDir(fs.activeTab!.path, k, 'asc');
    }
  }
}

const toolsOptions = computed(() => [
  { label: '全局文件搜索…', key: 'globalsearch' },
  { label: '磁盘空间分析…', key: 'diskusage' },
  { label: '垃圾清理…', key: 'cleaner' },
  { label: '文件夹对比…', key: 'compare' },
  { type: 'divider', key: 'td0' },
  { label: '查找重复文件…', key: 'duplicates' },
  { label: '批量重命名…', key: 'batchrename', disabled: fs.selectedPaths.length < 2 },
  { label: '批量修改属性…', key: 'batchattrs', disabled: fs.selectedPaths.length === 0 },
  { label: '校验清单…', key: 'checksum' },
  { label: '远程连接…', key: 'remote' },
  { label: '共享…', key: 'share', disabled: fs.selectedPaths.length === 0 },
  { label: '压缩为 ZIP', key: 'compress', disabled: fs.selectedPaths.length === 0 },
  { label: '压缩为…（7Z / 加密 / 分卷）', key: 'compress_adv', disabled: fs.selectedPaths.length === 0 },
  { type: 'divider', key: 'td1' },
  ...(settingsStore.settings.historyEnabled
    ? [{ label: '操作历史', key: 'history' }]
    : []),
  { label: '快捷键速查', key: 'shortcuts' },
  { label: '自定义快捷键…', key: 'customShortcuts' },
  { type: 'divider', key: 'td2' },
  { label: '关于软件', key: 'about' },
]);

function toggleDualPane() {
  settingsStore.settings.dualPane = !settingsStore.settings.dualPane;
  if (!settingsStore.settings.dualPane) ui.activePane = 'primary';
}

function openFolderCompare() {
  // 双栏模式始终左窗格为左侧、右窗格为右侧；单栏模式取当前窗格
  const leftFs = settingsStore.settings.dualPane ? primaryFs : fs;
  const p = leftFs.activeTab?.path;
  const left = p && isLocalFsPath(p) && !isRootPath(p) ? p : leftFs.home;
  let right = '';
  if (settingsStore.settings.dualPane) {
    const sp = secondaryFs.activeTab?.path;
    if (sp && isLocalFsPath(sp) && !isRootPath(sp) && sp !== left) right = sp;
  }
  // 仅填充路径，由用户点击“开始对比”后再扫描，避免误选大目录卡顿
  ui.openCompare(left, right);
}

function onToolsSelect(key: string) {
  if (key === 'globalsearch') ui.openGlobalSearch();
  else if (key === 'diskusage') {
    const p = fs.activeTab?.path;
    ui.openDiskUsage(p && isLocalFsPath(p) && !isRootPath(p) ? p : fs.home);
  } else if (key === 'cleaner') ui.openCleaner();
  else if (key === 'compare') openFolderCompare();
  else if (key === 'duplicates') ui.openDuplicates(fs.activeTab?.path || fs.home);
  else if (key === 'batchrename') ui.openBatchRename(fs.selectedPaths);
  else if (key === 'batchattrs') ui.openBatchAttrs(fs.selectedPaths);
  else if (key === 'checksum') {
    const baseDir = fs.activeTab?.path || fs.home;
    const selected = fs.selectedPaths;
    const paths = (selected.length
      ? fs.displayRows.filter((r) => selected.includes(r.path) && !r.isDir)
      : fs.displayRows.filter((r) => !r.isDir)
    ).map((r) => r.path);
    ui.openChecksum(paths, baseDir);
  } else if (key === 'share') ui.openShare(fs.selectedPaths);
  else if (key === 'remote') remoteStore.openDialog();
  else if (key === 'compress') fs.compressPaths(fs.selectedPaths);
  else if (key === 'compress_adv') ui.openCompress(fs.selectedPaths);
  else if (key === 'history') {
    if (settingsStore.settings.historyEnabled) ui.historyVisible = true;
  }
  else if (key === 'shortcuts') ui.shortcutsVisible = true;
  else if (key === 'customShortcuts') ui.customShortcutsVisible = true;
  else if (key === 'about') ui.aboutVisible = true;
}

function onViewSelect(key: string) {
  const s = settingsStore.settings;
  if (key.startsWith('view:')) {
    s.viewMode = key.slice(5) as ViewMode;
  } else if (key.startsWith('iconsize:')) {
    s.iconSize = key.slice(9) as IconSize;
  } else if (key === 'toggle:hidden') {
    s.showHidden = !s.showHidden;
  } else if (key === 'toggle:ext') {
    s.showExtensions = !s.showExtensions;
  } else if (key.startsWith('col:')) {
    const col = key.slice(4) as 'modified' | 'type' | 'size';
    s.columnVisibility[col] = !s.columnVisibility[col];
  }
}
</script>
import { defineStore } from 'pinia';
import { ref } from 'vue';
import type { AppItem, ConflictDialogState, FileProps } from '../types';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';
import { parentPath } from '../utils/path';

export interface ContextMenuState {
  show: boolean;
  x: number;
  y: number;
  placement: 'bottom-start' | 'top-start';
  options: unknown[];
  onSelect: (key: string) => void;
}

export interface MultiPropsItem {
  name: string;
  path: string;
  isDir: boolean;
  size: number;
}

export interface TextCompareTarget {
  leftPath: string | null;
  rightPath: string | null;
  relativePath: string;
  leftRoot: string;
  rightRoot: string;
}

export interface MultiProps {
  count: number;
  fileCount: number;
  dirCount: number;
  totalSize: number;
  location: string;
  items: MultiPropsItem[];
}

export const useUiStore = defineStore('ui', () => {
  const settingsVisible = ref(false);
  const sidebarCollapsed = ref(false);
  const activePane = ref<'primary' | 'secondary'>('primary');
  const properties = ref<{
    visible: boolean;
    data: FileProps | null;
    multiple: MultiProps | null;
    loading: boolean;
  }>({
    visible: false,
    data: null,
    multiple: null,
    loading: false,
  });
  const conflict = ref<ConflictDialogState | null>(null);
  const permissionVisible = ref(false);
  const openWith = ref<{ visible: boolean; paths: string[] }>({ visible: false, paths: [] });
  const archiveDialog = ref<{ visible: boolean; path: string }>({ visible: false, path: '' });
  const batchRename = ref<{ visible: boolean; paths: string[] }>({ visible: false, paths: [] });
  const duplicates = ref<{ visible: boolean; root: string }>({ visible: false, root: '' });
  const shortcutsVisible = ref(false);
  const historyVisible = ref(false);
  const aboutVisible = ref(false);
  const customShortcutsVisible = ref(false);
  const compressDialog = ref<{ visible: boolean; paths: string[] }>({ visible: false, paths: [] });
  const shareDialog = ref<{ visible: boolean; paths: string[] }>({ visible: false, paths: [] });
  const batchAttrsDialog = ref<{ visible: boolean; paths: string[] }>({ visible: false, paths: [] });
  const checksumDialog = ref<{ visible: boolean; paths: string[]; baseDir: string }>({
    visible: false,
    paths: [],
    baseDir: '',
  });
  const diskUsage = ref<{ visible: boolean; root: string }>({ visible: false, root: '' });
  const globalSearchVisible = ref(false);
  const cleanerVisible = ref(false);
  const compareDialog = ref<{ visible: boolean; left: string; right: string }>({
    visible: false,
    left: '',
    right: '',
  });
  const textCompare = ref<{ visible: boolean } & TextCompareTarget>({
    visible: false,
    leftPath: null,
    rightPath: null,
    relativePath: '',
    leftRoot: '',
    rightRoot: '',
  });
  const apps = ref<AppItem[]>([]);
  const appsLoaded = ref(false);
  const addressFocusTick = ref(0);
  const searchFocusTick = ref(0);
  const tabListTick = ref(0);
  const contextMenu = ref<ContextMenuState>({
    show: false,
    x: 0,
    y: 0,
    placement: 'bottom-start',
    options: [],
    onSelect: () => {},
  });

  async function ensureApps() {
    if (appsLoaded.value) return;
    try {
      apps.value = await api.listApps();
      appsLoaded.value = true;
    } catch {
      apps.value = [];
    }
  }

  async function openProperties(path: string) {
    properties.value = { visible: true, data: null, multiple: null, loading: true };
    try {
      properties.value.data = await api.getProperties(path);
    } catch (e) {
      message.error(extractError(e));
      properties.value.visible = false;
    } finally {
      properties.value.loading = false;
    }
  }

  function closeProperties() {
    properties.value.visible = false;
  }

  function showConflict(state: ConflictDialogState) {
    conflict.value = state;
  }

  function hideConflict() {
    conflict.value = null;
  }

  function openMultiProperties(items: MultiPropsItem[]) {
    if (!items.length) return;
    const fileCount = items.filter((i) => !i.isDir).length;
    const dirCount = items.length - fileCount;
    const totalSize = items.reduce((sum, i) => sum + (i.isDir ? 0 : i.size), 0);
    const parents = new Set(items.map((i) => parentPath(i.path)));
    const location = parents.size === 1 ? Array.from(parents)[0] : '多个位置';
    properties.value = {
      visible: true,
      data: null,
      multiple: {
        count: items.length,
        fileCount,
        dirCount,
        totalSize,
        location,
        items,
      },
      loading: false,
    };
  }

  function openOpenWith(paths: string | string[]) {
    const list = Array.isArray(paths) ? paths : [paths];
    openWith.value = { visible: true, paths: list };
  }

  function closeOpenWith() {
    openWith.value.visible = false;
  }

  function openArchive(path: string) {
    archiveDialog.value = { visible: true, path };
  }

  function closeArchive() {
    archiveDialog.value.visible = false;
  }

  function openBatchRename(paths: string[]) {
    if (!paths.length) return;
    batchRename.value = { visible: true, paths: [...paths] };
  }

  function closeBatchRename() {
    batchRename.value.visible = false;
  }

  function openDuplicates(root: string) {
    duplicates.value = { visible: true, root };
  }

  function closeDuplicates() {
    duplicates.value.visible = false;
  }

  function openCompress(paths: string[]) {
    if (!paths.length) return;
    compressDialog.value = { visible: true, paths: [...paths] };
  }

  function closeCompress() {
    compressDialog.value.visible = false;
  }

  function openShare(paths: string[]) {
    if (!paths.length) return;
    shareDialog.value = { visible: true, paths: [...paths] };
  }

  function closeShare() {
    shareDialog.value.visible = false;
  }

  function openBatchAttrs(paths: string[]) {
    if (!paths.length) return;
    batchAttrsDialog.value = { visible: true, paths: [...paths] };
  }

  function closeBatchAttrs() {
    batchAttrsDialog.value.visible = false;
  }

  function openChecksum(paths: string[], baseDir: string) {
    checksumDialog.value = { visible: true, paths: [...paths], baseDir };
  }

  function closeChecksum() {
    checksumDialog.value.visible = false;
  }

  function openDiskUsage(root: string) {
    diskUsage.value = { visible: true, root: root || '' };
  }

  function closeDiskUsage() {
    diskUsage.value.visible = false;
  }

  function openGlobalSearch() {
    globalSearchVisible.value = true;
  }

  function closeGlobalSearch() {
    globalSearchVisible.value = false;
  }

  function openCleaner() {
    cleanerVisible.value = true;
  }

  function closeCleaner() {
    cleanerVisible.value = false;
  }

  function openCompare(left = '', right = '') {
    compareDialog.value = {
      visible: true,
      left: left || '',
      right: right || '',
    };
  }

  function closeCompare() {
    compareDialog.value.visible = false;
  }

  function openTextCompare(target: TextCompareTarget) {
    textCompare.value = { visible: true, ...target };
  }

  function closeTextCompare() {
    textCompare.value.visible = false;
  }

  function triggerAddressFocus() {
    addressFocusTick.value++;
  }

  function triggerSearchFocus() {
    searchFocusTick.value++;
  }

  function triggerTabList() {
    tabListTick.value++;
  }

  function openContextMenu(
    e: MouseEvent,
    options: unknown[],
    onSelect: (key: string) => void
  ) {
    e.preventDefault();
    e.stopPropagation();
    const winH = typeof window !== 'undefined' ? window.innerHeight : 800;
    const winW = typeof window !== 'undefined' ? window.innerWidth : 1200;
    const estHeight = Math.min(
      winH - 16,
      (options as Array<{ type?: string }>).reduce(
        (h, o) => h + (o?.type === 'divider' ? 12 : 36),
        24
      )
    );
    const below = winH - e.clientY - 8;
    const above = e.clientY - 8;
    let placement: 'bottom-start' | 'top-start' = 'bottom-start';
    let y = e.clientY;
    if (below >= estHeight) {
      placement = 'bottom-start';
      y = e.clientY;
    } else if (above >= estHeight) {
      placement = 'top-start';
      y = e.clientY;
    } else if (above > below) {
      placement = 'top-start';
      y = Math.min(winH - 8, Math.max(e.clientY, estHeight + 8));
    } else {
      placement = 'bottom-start';
      y = Math.max(8, winH - estHeight - 8);
    }
    // 避免靠右边缘时菜单超出窗口
    const x = Math.min(e.clientX, Math.max(0, winW - 240));
    contextMenu.value = {
      show: true,
      x,
      y,
      placement,
      options,
      onSelect,
    };
  }

  function closeContextMenu() {
    contextMenu.value.show = false;
  }

  return {
    settingsVisible,
    sidebarCollapsed,
    activePane,
    properties,
    conflict,
    permissionVisible,
    openWith,
    archiveDialog,
    batchRename,
    duplicates,
    shortcutsVisible,
    historyVisible,
    aboutVisible,
    customShortcutsVisible,
    compressDialog,
    shareDialog,
    batchAttrsDialog,
    checksumDialog,
    diskUsage,
    globalSearchVisible,
    cleanerVisible,
    compareDialog,
    textCompare,
    apps,
    addressFocusTick,
    searchFocusTick,
    tabListTick,
    contextMenu,
    ensureApps,
    openProperties,
    openMultiProperties,
    closeProperties,
    showConflict,
    hideConflict,
    openOpenWith,
    closeOpenWith,
    openArchive,
    closeArchive,
    openBatchRename,
    closeBatchRename,
    openDuplicates,
    closeDuplicates,
    openCompress,
    closeCompress,
    openShare,
    closeShare,
    openBatchAttrs,
    closeBatchAttrs,
    openChecksum,
    closeChecksum,
    openDiskUsage,
    closeDiskUsage,
    openGlobalSearch,
    closeGlobalSearch,
    openCleaner,
    closeCleaner,
    openCompare,
    closeCompare,
    openTextCompare,
    closeTextCompare,
    triggerAddressFocus,
    triggerSearchFocus,
    triggerTabList,
    openContextMenu,
    closeContextMenu,
  };
});
<template>
  <div
    class="app-shell"
    :class="{
      dark: settingsStore.isDark,
      compact: settingsStore.settings.density === 'compact',
      'no-animations': !settingsStore.settings.animations,
      'high-contrast': settingsStore.settings.highContrast,
      ['font-' + settingsStore.settings.fontSize]: true,
    }"
    :style="shellStyle"
  >
    <template v-if="fs.loaded">
      <RibbonBar v-if="settingsStore.settings.toolbarStyle === 'ribbon'" />
      <CommandBar v-else />
      <div class="main-area">
        <Sidebar />
        <div class="content-area">
          <div class="panes-wrap">
            <div class="pane-slot" :style="primarySlotStyle">
              <PaneView pane-id="primary" />
            </div>
            <template v-if="settingsStore.settings.dualPane">
              <div
                class="pane-divider"
                title="拖动调整左右窗格宽度"
                @mousedown.prevent="startPaneResize"
              ></div>
              <div class="pane-slot" :style="secondarySlotStyle">
                <PaneView pane-id="secondary" />
              </div>
            </template>
          </div>
          <PreviewPane v-if="settingsStore.settings.previewVisible && !isTrash" />
        </div>
      </div>
      <StatusBar />
    </template>
    <div v-else class="boot-loading">
      <n-spin size="large" />
      <div>正在加载…</div>
    </div>

    <TransferPanel />
    <ConflictDialog />
    <PropertiesDialog />
    <SettingsModal />
    <PermissionDialog />
    <OpenWithDialog />
    <UpdateDialog />
    <ArchiveDialog />
    <BatchRenameDialog />
    <DuplicatesDialog />
    <ShortcutsDialog />
    <AboutDialog />
    <HistoryDialog v-if="settingsStore.settings.historyEnabled" />
    <CompressDialog />
    <ShareDialog />
    <BatchAttributesDialog />
    <ChecksumDialog />
    <RemoteConnectionsDialog />
    <RemoteConnectionEditDialog />
    <CustomShortcutsDialog />
    <DiskUsageDialog />
    <CleanerDialog />
    <GlobalSearchDialog />
    <FolderCompareDialog />
    <TextCompareDialog />

    <n-dropdown
      trigger="manual"
      :placement="ui.contextMenu.placement"
      size="small"
      :show="ui.contextMenu.show"
      :x="ui.contextMenu.x"
      :y="ui.contextMenu.y"
      :options="ui.contextMenu.options as any"
      @select="onContextSelect"
      @clickoutside="ui.closeContextMenu()"
      @keydown.esc="ui.closeContextMenu()"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, watch, type CSSProperties } from 'vue';
import { NDropdown, NSpin } from 'naive-ui';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { listen } from '@tauri-apps/api/event';
import { useFsStore, useSecondaryFsStore } from '../stores/fs';
import { getActiveFs, useActiveFs } from '../stores/pane';
import { useUiStore } from '../stores/ui';
import { useSettingsStore } from '../stores/settings';
import { useRemoteStore } from '../stores/remote';
import { parentPath, TRASH_PATH } from '../utils/path';
import { isRemotePath } from '../utils/remote';
import CommandBar from './CommandBar.vue';
import RibbonBar from './RibbonBar.vue';
import Sidebar from './Sidebar.vue';
import PaneView from './PaneView.vue';
import StatusBar from './StatusBar.vue';
import TransferPanel from './TransferPanel.vue';
import ConflictDialog from './ConflictDialog.vue';
import PropertiesDialog from './PropertiesDialog.vue';
import SettingsModal from './SettingsModal.vue';
import PermissionDialog from './PermissionDialog.vue';
import OpenWithDialog from './OpenWithDialog.vue';
import UpdateDialog from './UpdateDialog.vue';
import PreviewPane from './PreviewPane.vue';
import ArchiveDialog from './ArchiveDialog.vue';
import BatchRenameDialog from './BatchRenameDialog.vue';
import DuplicatesDialog from './DuplicatesDialog.vue';
import ShortcutsDialog from './ShortcutsDialog.vue';
import AboutDialog from './AboutDialog.vue';
import HistoryDialog from './HistoryDialog.vue';
import CompressDialog from './CompressDialog.vue';
import CustomShortcutsDialog from './CustomShortcutsDialog.vue';
import ShareDialog from './ShareDialog.vue';
import BatchAttributesDialog from './BatchAttributesDialog.vue';
import ChecksumDialog from './ChecksumDialog.vue';
import RemoteConnectionsDialog from './RemoteConnectionsDialog.vue';
import RemoteConnectionEditDialog from './RemoteConnectionEditDialog.vue';
import DiskUsageDialog from './DiskUsageDialog.vue';
import CleanerDialog from './CleanerDialog.vue';
import GlobalSearchDialog from './GlobalSearchDialog.vue';
import FolderCompareDialog from './FolderCompareDialog.vue';
import TextCompareDialog from './TextCompareDialog.vue';
import { autoCheckForUpdates } from '../lib/updater';
import { resolveLocale } from '../utils/i18n';
import { message } from '../services/feedback';
import { api } from '../services/api';
import { getFontFamilyCss } from '../utils/font';
import { getThemePalette, resolveAccent } from '../utils/themes';

const fs = useFsStore();
const secondaryFs = useSecondaryFsStore();
const activeFs = useActiveFs();
const ui = useUiStore();
const settingsStore = useSettingsStore();

const isTrash = computed(() => activeFs.activeTab?.path === TRASH_PATH);

const shellStyle = computed<CSSProperties>(() => {
  const p = getThemePalette(settingsStore.settings.colorTheme, settingsStore.isDark);
  return {
    '--bg': p.bg,
    '--bg-subtle': p.bgSubtle,
    '--titlebar': p.titlebar,
    '--border': p.border,
    '--border-strong': p.borderStrong,
    '--text': p.text,
    '--text-dim': p.textDim,
    '--hover': p.hover,
    '--selected': p.selected,
    '--selected-strong': p.selectedStrong,
    '--accent': resolveAccent(
      settingsStore.settings.colorTheme,
      settingsStore.settings.accentColor,
      settingsStore.isDark
    ),
    '--danger': p.danger,
    '--font-family': getFontFamilyCss(settingsStore.settings.fontFamily),
  } as CSSProperties;
});

const primarySlotStyle = computed<CSSProperties>(() => {
  if (!settingsStore.settings.dualPane) return { flex: '1 1 auto' };
  const pct = settingsStore.settings.paneRatio * 100;
  return { flex: `0 0 calc(${pct}% - 3px)` };
});

const secondarySlotStyle = computed<CSSProperties>(() => {
  const pct = settingsStore.settings.paneRatio * 100;
  return { flex: `0 0 calc(${100 - pct}% - 3px)` };
});

let unlistenDrop: (() => void) | null = null;
let unlistenMenu: (() => void) | null = null;

function handleMenuAction(action: string) {
  const f = getActiveFs();
  switch (action) {
    case 'app.about':
      ui.aboutVisible = true;
      break;
    case 'app.settings':
      ui.settingsVisible = true;
      break;
    case 'file.newTab':
      f.newTab(f.activeTab?.path);
      break;
    case 'file.newWindow':
      f.openNewWindow();
      break;
    case 'file.closeTab':
      f.closeTab(f.activeTabId);
      break;
    case 'file.reopenClosedTab':
      f.reopenClosedTab();
      break;
    default:
      if (action.startsWith('file.openRecent:')) {
        const path = action.slice('file.openRecent:'.length);
        if (path) f.openRecentFile(path);
      }
      break;
    case 'file.newFolder':
      f.createFolder();
      break;
    case 'file.newFile':
      f.createTextFile();
      break;
    case 'file.rename':
      f.startRename();
      break;
    case 'file.trash':
      f.deleteSelected(false);
      break;
    case 'edit.undo':
      f.undo();
      break;
    case 'edit.redo':
      f.redo();
      break;
    case 'edit.cut':
      f.copySelected(true);
      break;
    case 'edit.copy':
      f.copySelected(false);
      break;
    case 'edit.paste':
      f.paste();
      break;
    case 'edit.selectAll':
      f.selectAll();
      break;
    case 'view.back':
      f.back();
      break;
    case 'view.forward':
      f.forward();
      break;
    case 'view.up':
      f.up();
      break;
    case 'view.refresh':
      f.refresh();
      break;
    case 'view.toggleSidebar':
      ui.sidebarCollapsed = !ui.sidebarCollapsed;
      break;
    case 'view.togglePreview':
      settingsStore.settings.previewVisible = !settingsStore.settings.previewVisible;
      break;
    case 'view.toggleDualPane':
      settingsStore.settings.dualPane = !settingsStore.settings.dualPane;
      if (!settingsStore.settings.dualPane) ui.activePane = 'primary';
      break;
    case 'help.shortcuts':
      ui.shortcutsVisible = true;
      break;
    case 'help.customShortcuts':
      ui.customShortcutsVisible = true;
      break;
    case 'help.history':
      if (settingsStore.settings.historyEnabled) ui.historyVisible = true;
      break;
  }
}

function onKeydown(e: KeyboardEvent) {
  getActiveFs().handleKeydown(e);
}

function onMouseUp(e: MouseEvent) {
  // 鼠标侧键：后退 / 前进
  if (e.button === 3) {
    e.preventDefault();
    getActiveFs().back();
  } else if (e.button === 4) {
    e.preventDefault();
    getActiveFs().forward();
  }
}

let wheelAccum = 0;
let wheelResetTimer: ReturnType<typeof setTimeout> | undefined;
let lastSwipeNav = 0;
let viewWheelLocked = false;
let viewWheelUnlockTimer: ReturnType<typeof setTimeout> | undefined;
const isMacPlatform =
  typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform || navigator.userAgent);
const VIEW_CYCLE = ['details', 'sm', 'md', 'lg', 'xl'] as const;

function cycleViewMode(direction: number) {
  const s = settingsStore.settings;
  const iconOrder = ['sm', 'md', 'lg', 'xl'];
  const cur = s.viewMode === 'details' ? 0 : 1 + Math.max(0, iconOrder.indexOf(s.iconSize));
  const next = (cur + direction + VIEW_CYCLE.length) % VIEW_CYCLE.length;
  if (next === 0) {
    s.viewMode = 'details';
  } else {
    s.viewMode = 'icons';
    s.iconSize = VIEW_CYCLE[next] as typeof s.iconSize;
  }
}

function onWheelNav(e: WheelEvent) {
  const target = e.target as HTMLElement | null;
  const viewModifier = isMacPlatform ? e.metaKey : e.ctrlKey;
  if (
    viewModifier &&
    !e.altKey &&
    !e.shiftKey &&
    Math.abs(e.deltaY) >= 0.5 &&
    Math.abs(e.deltaY) >= Math.abs(e.deltaX)
  ) {
    if (
      target?.closest(
        'input, textarea, .n-select, .n-dropdown-menu, .n-modal-container, .n-modal-mask, .n-base-selection'
      )
    ) {
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    if (viewWheelUnlockTimer) clearTimeout(viewWheelUnlockTimer);
    viewWheelUnlockTimer = setTimeout(() => {
      viewWheelLocked = false;
      viewWheelUnlockTimer = undefined;
    }, 280);
    if (viewWheelLocked) return;
    viewWheelLocked = true;
    cycleViewMode(e.deltaY > 0 ? 1 : -1);
    return;
  }
  if (e.ctrlKey || Math.abs(e.deltaX) < Math.abs(e.deltaY) * 1.2) return;
  wheelAccum += e.deltaX;
  if (wheelResetTimer) clearTimeout(wheelResetTimer);
  wheelResetTimer = setTimeout(() => {
    wheelAccum = 0;
  }, 300);
  const now = Date.now();
  if (Math.abs(wheelAccum) >= 140 && now - lastSwipeNav > 650) {
    lastSwipeNav = now;
    if (wheelAccum > 0) getActiveFs().back();
    else getActiveFs().forward();
    wheelAccum = 0;
  }
}

async function handleExternalPaths(paths: string[]) {
  if (!paths.length) return;
  const f = getActiveFs();
  for (let i = 0; i < paths.length; i++) {
    const p = paths[i];
    try {
      const props = await api.getProperties(p);
      if (props.isDir) {
        await f.newTab(p);
      } else {
        await f.navigate(parentPath(p));
        f.selectSingle(p);
      }
    } catch {
      // ignore invalid path
    }
  }
}

let unlistenExternalPaths: (() => void) | null = null;
const unlisteners: (() => void)[] = [];

function onDocMouseDown(e: MouseEvent) {
  if (!ui.contextMenu.show) return;
  const target = e.target as HTMLElement | null;
  if (target?.closest('.n-dropdown-menu')) return;
  ui.closeContextMenu();
}

function onWindowBlur() {
  if (ui.contextMenu.show) ui.closeContextMenu();
}

function onVisibilityChange() {
  if (document.hidden && ui.contextMenu.show) ui.closeContextMenu();
}

// 屏蔽 WebView 自带的右键菜单（Reload / 检查元素等），只保留应用自己的菜单
function blockNativeContextMenu(e: MouseEvent) {
  e.preventDefault();
}

function onContextSelect(key: string) {
  const cb = ui.contextMenu.onSelect;
  ui.closeContextMenu();
  cb(String(key));
}

function startPaneResize(e: MouseEvent) {
  const wrap = (e.currentTarget as HTMLElement).parentElement;
  if (!wrap) return;
  const rect = wrap.getBoundingClientRect();
  const onMove = (ev: MouseEvent) => {
    const ratio = (ev.clientX - rect.left) / rect.width;
    settingsStore.settings.paneRatio = Math.min(0.8, Math.max(0.2, ratio));
  };
  const onUp = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
  };
  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', onUp);
}

async function setupExternalDrop() {
  try {
    unlistenDrop = await getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type !== 'drop') return;
      const payload = event.payload as unknown as {
        paths?: string[];
        position?: { x: number; y: number };
      };
      const paths = payload.paths || [];
      if (!paths.length) return;
      const dpr = window.devicePixelRatio || 1;
      const pos = payload.position || { x: 0, y: 0 };
      const x = pos.x / dpr;
      const y = pos.y / dpr;
      const el = document.elementFromPoint(x, y) as HTMLElement | null;
      let targetDir: string | undefined;
      let paneStore = getActiveFs();
      let archivePath: string | null = null;
      if (el) {
        const paneEl = el.closest('.pane-view') as HTMLElement | null;
        const isSecondaryPane = !!paneEl && !!paneEl.closest('.pane-slot') && paneEl === document.querySelectorAll('.pane-view')[1];
        if (isSecondaryPane) paneStore = secondaryFs;
        const archiveEl = el.closest('[data-archive-path]') as HTMLElement | null;
        const rowEl = el.closest('[data-row-is-dir="true"]') as HTMLElement | null;
        const dropEl = el.closest('[data-drop-path]') as HTMLElement | null;
        if (archiveEl?.dataset.archivePath) archivePath = archiveEl.dataset.archivePath;
        else if (rowEl?.dataset.path) targetDir = rowEl.dataset.path;
        else if (dropEl?.dataset.dropPath) targetDir = dropEl.dataset.dropPath;
      }
      if (archivePath) {
        api.archiveAddFiles(archivePath, paths).then(async () => {
          message.success(`已添加 ${paths.length} 个项目到压缩包`);
          await paneStore.refresh();
        }).catch((e) => message.error(String((e as { message?: string })?.message || e)));
        return;
      }
      const dest = targetDir || paneStore.activeTab?.path || '';
      if (isRemotePath(dest)) {
        paneStore.handleExternalDrop(paths, targetDir, 'copy');
        return;
      }
      api
        .pathsSameVolume(paths, dest)
        .catch(() => false)
        .then((same) =>
          paneStore.handleExternalDrop(
            paths,
            targetDir,
            same && settingsStore.settings.allowDragMove ? 'move' : 'copy'
          )
        );
    });
  } catch {
    // 外部拖入不可用时忽略
  }
}

watch(
  () => settingsStore.settings.trashAutoPurge,
  (enabled) => {
    if (enabled) void runTrashAutoPurge();
  }
);

let trashPurgeTimer: ReturnType<typeof setInterval> | undefined;

async function runTrashAutoPurge() {
  if (!settingsStore.settings.trashAutoPurge) return;
  try {
    const removed = await api.trashPurgeOld(30);
    if (removed > 0) window.dispatchEvent(new Event('fm:refresh-all'));
  } catch {
    // ignore
  }
}

watch(
  () => settingsStore.settings.historyEnabled,
  (enabled) => {
    if (!enabled) ui.historyVisible = false;
  }
);

watch(
  () => settingsStore.settings.dualPane,
  async (enabled) => {
    if (enabled) {
      try {
        await secondaryFs.init();
      } catch {
        // ignore
      }
    } else {
      ui.activePane = 'primary';
    }
  }
);

watch(
  [
    () => (settingsStore.settings.recentFiles || []).join('\n'),
    () => settingsStore.settings.language,
  ],
  () => {
    if (!('__TAURI_INTERNALS__' in window)) return;
    const lang = resolveLocale(settingsStore.settings.language);
    api
      .setRecentFiles(lang, settingsStore.settings.recentFiles || [])
      .catch(() => {});
  }
);

onMounted(async () => {
  window.addEventListener('keydown', onKeydown);
  window.addEventListener('mouseup', onMouseUp);
  window.addEventListener('wheel', onWheelNav, { passive: false, capture: true });
  document.addEventListener('mousedown', onDocMouseDown, true);
  document.addEventListener('contextmenu', blockNativeContextMenu, true);
  window.addEventListener('blur', onWindowBlur);
  document.addEventListener('visibilitychange', onVisibilityChange);
  useRemoteStore().startKeepalive();
  await fs.init();
  if (settingsStore.settings.dualPane) {
    try {
      await secondaryFs.init();
    } catch {
      // ignore
    }
  }
  await setupExternalDrop();
  try {
    unlistenMenu = await listen<string>('menu-action', (ev) => handleMenuAction(ev.payload));
  } catch {
    // 非 Tauri 环境忽略
  }
  try {
    unlisteners.push(
      await listen<{ path: string; pinned?: boolean }>('tab-merge', (ev) => {
        if (ev.payload?.path) {
          void fs.mergeIncomingTab(ev.payload.path, !!ev.payload.pinned);
        }
      })
    );
  } catch {
    // ignore
  }
  try {
    unlistenExternalPaths = await listen<string[]>('open-external-paths', (ev) => {
      void handleExternalPaths(ev.payload || []);
    });
    const pending = await api.takeServicePaths();
    if (pending.length) void handleExternalPaths(pending);
  } catch {
    // 非 Tauri 环境忽略
  }
  // 后台准备全局搜索索引；已有索引会直接加载
  void (async () => {
    try {
      const st = await api.indexStatus();
      if (!st.building && !st.ready) {
        await api.indexRebuild(null, false);
      }
    } catch {
      // ignore
    }
  })();
  // 启动后静默检查更新，失败不打扰
  autoCheckForUpdates().catch(() => {});
  void runTrashAutoPurge();
  trashPurgeTimer = setInterval(() => void runTrashAutoPurge(), 3600_000);
});

onBeforeUnmount(() => {
  if (viewWheelUnlockTimer) clearTimeout(viewWheelUnlockTimer);
  useRemoteStore().stopKeepalive();
  if (trashPurgeTimer) clearInterval(trashPurgeTimer);
  window.removeEventListener('keydown', onKeydown);
  window.removeEventListener('mouseup', onMouseUp);
  window.removeEventListener('wheel', onWheelNav, true);
  document.removeEventListener('mousedown', onDocMouseDown, true);
  document.removeEventListener('contextmenu', blockNativeContextMenu, true);
  window.removeEventListener('blur', onWindowBlur);
  document.removeEventListener('visibilitychange', onVisibilityChange);
  if (wheelResetTimer) clearTimeout(wheelResetTimer);
  unlistenDrop?.();
  unlistenMenu?.();
  unlistenExternalPaths?.();
  unlisteners.forEach((u) => u());
});
</script>
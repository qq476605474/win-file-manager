import { defineStore } from 'pinia';
import { computed, reactive, ref, watch } from 'vue';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { LogicalPosition, LogicalSize } from '@tauri-apps/api/dpi';
import type {
  ClipboardFiles,
  Crumb,
  Entry,
  FileProps,
  AttrFilter,
  HistoryStatus,
  SearchHit,
  Settings,
  SidebarData,
  TrashEntry,
  WindowState,
} from '../types';
import { api, errorCode, extractError } from '../services/api';
import { isArchiveName } from '../utils/format';
import { isMacPlatform } from '../utils/platform';
import { applyAttrFilter, defaultAttrFilter, hasActiveAttrFilter } from '../utils/filter';
import { findShortcutAction } from '../utils/shortcuts';
import { dialog, message } from '../services/feedback';
import { useSettingsStore } from './settings';
import { useTransferStore } from './transfer';
import { useUiStore } from './ui';
import { useRemoteStore } from './remote';
import {
  basename,
  isPathWithin,
  isRootPath,
  joinPath,
  parentPath,
  pathTitle,
  SHARED_PATH,
  TRASH_PATH,
} from '../utils/path';
import {
  filterEntries,
  searchHitsToEntries,
  sortEntries,
  sortSearchHits,
} from '../utils/sort';
import {
  isRemotePath,
  makeRemotePath,
  parseRemotePath,
  remoteJoin,
  remoteParentPath,
  remoteRootPath,
} from '../utils/remote';
import {
  computeSelection,
  moveFocus,
  selectRangeBetween,
} from '../utils/selection';

export interface RowItem extends Entry {
  parentPath?: string;
}

export interface TabState {
  id: string;
  path: string;
  title: string;
  history: string[];
  histIndex: number;
  breadcrumb: Crumb[];
  entries: Entry[];
  loading: boolean;
  error: string | null;
  selected: string[];
  anchor: string | null;
  focused: string | null;
  renamingPath: string | null;
  filterQuery: string;
  attrFilter: AttrFilter;
  searchActive: boolean;
  searchQuery: string;
  searchLoading: boolean;
  searchResults: SearchHit[];
  searchId: string | null;
  searchDone: boolean;
  pinned: boolean;
}

let tabSeq = 1;
function newTabId(): string {
  return `tab-${++tabSeq}-${Date.now()}`;
}

function isEditableTarget(t: EventTarget | null): boolean {
  const el = t as HTMLElement | null;
  if (!el || !el.tagName) return false;
  const tag = el.tagName.toLowerCase();
  return tag === 'input' || tag === 'textarea' || tag === 'select' || el.isContentEditable;
}

function uniqueName(existing: string[], base: string, ext = ''): string {
  const lower = new Set(existing.map((n) => n.toLowerCase()));
  let candidate = `${base}${ext}`;
  let i = 1;
  while (lower.has(candidate.toLowerCase())) {
    i++;
    candidate = `${base} (${i})${ext}`;
  }
  return candidate;
}

function createFsSetup(isSecondary: boolean) {
  return () => {
  const tabs = ref<TabState[]>([]);
  const activeTabId = ref('');
  const home = ref('');
  const sidebar = ref<SidebarData>({ places: [], volumes: [] });
  const loaded = ref(false);
  const windowLabel = ref('main');
  const trashEntries = ref<TrashEntry[]>([]);
  const clipboardInfo = ref<ClipboardFiles>({ paths: [], cut: false });
  const historyStatus = ref<HistoryStatus>({ canUndo: false, canRedo: false });
  const closedTabs: { path: string; pinned: boolean }[] = [];
  // 跟踪修饰键状态，避免个别 WebView 在鼠标事件上没有正确带上 metaKey/ctrlKey
  const heldModifiers = reactive({ meta: false, ctrl: false, shift: false, alt: false });

  let initialized = false;
  let typeBuffer = '';
  let typeTimer: ReturnType<typeof setTimeout> | undefined;
  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  let boundsTimer: ReturnType<typeof setTimeout> | undefined;

  const activeTab = computed<TabState | undefined>(
    () => tabs.value.find((t) => t.id === activeTabId.value) || tabs.value[0]
  );

  const sortState = computed(() => {
    const settingsStore = useSettingsStore();
    const tab = activeTab.value;
    if (!tab) return { key: 'name' as const, order: 'asc' as const };
    return settingsStore.getSortForDir(tab.path);
  });

  const displayRows = computed<RowItem[]>(() => {
    const tab = activeTab.value;
    if (!tab) return [];
    if (tab.path === TRASH_PATH) return [];
    const settings = useSettingsStore().settings;
    if (tab.searchActive) {
      const hits = sortSearchHits(
        tab.searchResults,
        sortState.value.key,
        sortState.value.order,
        settings.foldersFirst
      );
      const parentByPath = new Map(tab.searchResults.map((h) => [h.path, h.parent]));
      return searchHitsToEntries(hits).map((e) => ({
        ...e,
        parentPath: parentByPath.get(e.path) || parentPath(e.path),
      }));
    }
    const list = applyAttrFilter(
      filterEntries(tab.entries, tab.filterQuery, settings.showHidden),
      tab.attrFilter
    );
    const sorted = sortEntries(
      list,
      sortState.value.key,
      sortState.value.order,
      settings.foldersFirst
    );
    return sorted;
  });

  const orderedIds = computed(() => displayRows.value.map((r) => r.path));

  const selectedPaths = computed(() => activeTab.value?.selected ?? []);

  const attrFilter = computed<AttrFilter>(() => activeTab.value?.attrFilter ?? defaultAttrFilter());
  const hasAttrFilter = computed(() => hasActiveAttrFilter(activeTab.value?.attrFilter));

  function setAttrFilter(patch: Partial<AttrFilter>) {
    const tab = activeTab.value;
    if (!tab) return;
    Object.assign(tab.attrFilter, patch);
  }

  function clearAttrFilter() {
    const tab = activeTab.value;
    if (!tab) return;
    Object.assign(tab.attrFilter, defaultAttrFilter());
  }

  const canGoBack = computed(() => {
    const tab = activeTab.value;
    return !!tab && tab.histIndex > 0;
  });
  const canGoForward = computed(() => {
    const tab = activeTab.value;
    return !!tab && tab.histIndex < tab.history.length - 1;
  });
  const canGoUp = computed(() => {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH || tab.path === SHARED_PATH || isRootPath(tab.path)) return false;
    if (isRemotePath(tab.path)) return !!remoteParentPath(tab.path);
    return true;
  });

  function makeTab(path: string): TabState {
    return reactive({
      id: newTabId(),
      path,
      title: pathTitle(path),
      history: [path],
      histIndex: 0,
      breadcrumb: [],
      entries: [],
      loading: false,
      error: null,
      selected: [],
      anchor: null,
      focused: null,
      renamingPath: null,
      filterQuery: '',
      attrFilter: defaultAttrFilter(),
      searchActive: false,
      searchQuery: '',
      searchLoading: false,
      searchResults: [],
      searchId: null,
      searchDone: false,
      pinned: false,
    }) as TabState;
  }

  async function refreshHistoryStatus() {
    try {
      historyStatus.value = await api.historyStatus();
    } catch {
      // ignore
    }
  }

  async function refreshClipboardState() {
    try {
      clipboardInfo.value = await api.clipboardGetFiles();
    } catch {
      clipboardInfo.value = { paths: [], cut: false };
    }
  }

  async function loadTrash() {
    try {
      trashEntries.value = await api.trashList();
    } catch (e) {
      message.error(extractError(e));
      trashEntries.value = [];
    }
  }

  function addRecent(list: string[], value: string, max: number): string[] {
    const rest = list.filter((x) => x !== value);
    rest.unshift(value);
    return rest.slice(0, max);
  }

  function recordRecentPath(path: string) {
    if (!path || path.endsWith('://') || isRemotePath(path)) return;
    const st = useSettingsStore().settings;
    if (st.recentEnabled === false) return;
    st.recentPaths = addRecent(st.recentPaths || [], path, 12);
  }

  function recordRecentFile(path: string) {
    if (!path) return;
    const st = useSettingsStore().settings;
    if (st.recentEnabled === false) return;
    st.recentFiles = addRecent(st.recentFiles || [], path, 12);
  }

  async function openRecentFile(path: string) {
    recordRecentFile(path);
    try {
      if (isRemotePath(path)) {
        const rp = parseRemotePath(path);
        if (!rp) return;
        const local = await api.remoteFetchTemp(rp.connectionId, rp.path);
        await api.openPath(local);
        return;
      }
      await api.openPath(path);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  function applyRemoteTabMeta(tab: TabState, connectionId: string, remotePath: string) {
    const remoteStore = useRemoteStore();
    const conn = remoteStore.byId.get(connectionId);
    const connName = conn?.name || `远程 (${connectionId})`;
    const crumbs: Crumb[] = [{ name: connName, path: remoteRootPath(connectionId) }];
    const segs = remotePath.split('/').filter(Boolean);
    let acc = '';
    for (const seg of segs) {
      acc += '/' + seg;
      crumbs.push({ name: seg, path: makeRemotePath(connectionId, acc) });
    }
    tab.breadcrumb = crumbs;
    const subName = segs.length ? segs[segs.length - 1] : '';
    tab.title = subName ? `${connName} / ${subName}` : connName;
  }

  async function loadTab(tab: TabState, resetSelection = false) {
    const wasRemote = isRemotePath(tab.path);
    const prevRemotePath = tab.path;
    let keepRemoteOnError = false;
    tab.loading = true;
    tab.error = null;
    try {
      if (tab.path === TRASH_PATH) {
        tab.breadcrumb = [{ name: '回收站', path: TRASH_PATH }];
        tab.entries = [];
        tab.title = '回收站';
        await loadTrash();
      } else if (tab.path === SHARED_PATH) {
        tab.breadcrumb = [{ name: '共享', path: SHARED_PATH }];
        tab.title = '共享';
        tab.entries = await api.listShared();
      } else if (isRemotePath(tab.path)) {
        const rp = parseRemotePath(tab.path);
        if (!rp) throw new Error('无效的远程路径');
        const remoteStore = useRemoteStore();
        await remoteStore.ensureLoaded();
        const normalized = makeRemotePath(rp.connectionId, rp.path);
        tab.path = normalized;
        if (tab.history[tab.histIndex] !== normalized) {
          tab.history[tab.histIndex] = normalized;
        }
        // 先设置面包屑与标题，再发起网络请求：即使连接失败或很慢，标签页也不会显示内部 ID
        applyRemoteTabMeta(tab, rp.connectionId, rp.path);
        // 同一目录刷新时保留旧列表，避免闪烁；切换目录/连接时清空旧内容
        const sameRemoteDir = wasRemote && !resetSelection && prevRemotePath === normalized;
        if (!sameRemoteDir) {
          tab.entries = [];
          tab.selected = [];
          tab.focused = null;
          tab.anchor = null;
        } else if (tab.entries.length > 0) {
          keepRemoteOnError = true;
        }
        remoteStore.markChecking(rp.connectionId);
        const remoteStarted = Date.now();
        const stillUsingConnection = () => {
          if (!tabs.value.includes(tab)) return false;
          const cur = parseRemotePath(tab.path);
          return !!cur && cur.connectionId === rp.connectionId;
        };
        let rawEntries;
        try {
          rawEntries = await api.remoteListDir(rp.connectionId, rp.path);
          if (stillUsingConnection()) {
            remoteStore.markOnline(rp.connectionId, Date.now() - remoteStarted);
          }
        } catch (err) {
          if (stillUsingConnection()) {
            remoteStore.markOffline(rp.connectionId, extractError(err));
          }
          throw err;
        }
        tab.entries = rawEntries.map((e) => ({
          name: e.name,
          path: remoteJoin(normalized, e.name),
          isDir: e.isDir,
          isSymlink: e.isSymlink,
          size: e.size,
          modified: e.modified,
          created: 0,
          isHidden: e.name.startsWith('.'),
          readonly: e.readonly,
          extension: e.extension,
        }));
      } else {
        const listing = await api.listDir(tab.path);
        tab.path = listing.path;
        if (tab.history[tab.histIndex] !== listing.path) {
          tab.history[tab.histIndex] = listing.path;
        }
        tab.breadcrumb = listing.breadcrumb;
        tab.entries = listing.entries;
        tab.title = pathTitle(listing.path);
        recordRecentPath(listing.path);
      }
      if (resetSelection) {
        tab.selected = [];
        tab.focused = null;
        tab.anchor = null;
      } else {
        const exists = new Set(orderedIds.value);
        tab.selected = tab.selected.filter((p) => {
          if (tab.searchActive) return tab.searchResults.some((h) => h.path === p);
          return exists.has(p) || tab.entries.some((e) => e.path === p);
        });
      }
    } catch (e) {
      tab.error = extractError(e);
      if (isRemotePath(tab.path) && !keepRemoteOnError) {
        tab.entries = [];
        tab.selected = [];
        tab.focused = null;
        tab.anchor = null;
      }
      if (errorCode(e) === 'PERMISSION_DENIED' && isMacPlatform()) {
        useUiStore().permissionVisible = true;
      }
    } finally {
      tab.loading = false;
    }
  }

  async function refresh() {
    const tab = activeTab.value;
    if (!tab) return;
    if (tab.searchActive) {
      // 搜索模式下重新执行搜索
      await submitSearch(tab.searchQuery);
      return;
    }
    await loadTab(tab, false);
  }

  let lastRemoteFocusRefresh = 0;

  /** 精确通知某些目录发生变化：只让显示同一目录的其他标签页/窗格静默刷新 */
  function dispatchDirsChanged(paths: string[], exceptTabIds: string[] = []) {
    const clean = [...new Set(paths.filter((p) => !!p && !p.endsWith('://')))];
    if (!clean.length || typeof window === 'undefined') return;
    window.dispatchEvent(
      new CustomEvent('fm:dir-changed', { detail: { paths: clean, exceptTabIds } })
    );
  }

  function onDirsChanged(ev: Event) {
    const detail = (ev as CustomEvent<{ paths?: string[]; exceptTabIds?: string[] }>).detail;
    if (!detail?.paths?.length) return;
    const except = new Set(detail.exceptTabIds || []);
    const targets = new Set<TabState>();
    for (const t of tabs.value) {
      if (except.has(t.id)) continue;
      if (!detail.paths.includes(t.path)) continue;
      if (t.loading || t.renamingPath || t.searchActive) continue;
      targets.add(t);
    }
    for (const t of targets) void loadTab(t, false);
  }

  function refreshRemoteOnFocus() {
    const now = Date.now();
    if (now - lastRemoteFocusRefresh < 1200) return;
    const t = activeTab.value;
    if (t && isRemotePath(t.path) && t.path && !t.loading && !t.renamingPath && !t.searchActive) {
      lastRemoteFocusRefresh = now;
      void loadTab(t, false);
    }
  }

  function prunePinnedPathsAfterDelete(deleted: string[]) {
    if (!deleted.length) return;
    const st = useSettingsStore().settings;
    const gone = (p: string) => deleted.some((d) => isPathWithin(p, d));
    if ((st.pinnedPaths || []).some(gone)) {
      st.pinnedPaths = (st.pinnedPaths || []).filter((p) => !gone(p));
    }
    if ((st.treePinnedPaths || []).some(gone)) {
      st.treePinnedPaths = (st.treePinnedPaths || []).filter((p) => !gone(p));
    }
  }

  function updatePinnedPathsAfterRename(oldPath: string, newPath: string) {
    if (!oldPath || !newPath || oldPath === newPath) return;
    const st = useSettingsStore().settings;
    const replace = (list: string[]) =>
      (list || []).map((p) => {
        if (p === oldPath) return newPath;
        if (isPathWithin(p, oldPath)) return newPath + p.slice(oldPath.length);
        return p;
      });
    if ((st.pinnedPaths || []).some((p) => isPathWithin(p, oldPath))) {
      st.pinnedPaths = replace(st.pinnedPaths || []);
    }
    if ((st.treePinnedPaths || []).some((p) => isPathWithin(p, oldPath))) {
      st.treePinnedPaths = replace(st.treePinnedPaths || []);
    }
  }

  async function newTab(path?: string) {
    const target = path || home.value || (await api.getHome());
    if (!home.value) home.value = await api.getHome();
    const tab = makeTab(target);
    tabs.value.push(tab);
    activeTabId.value = tab.id;
    await loadTab(tab, true);
    return tab;
  }

  async function mergeIncomingTab(path: string, pinned = false) {
    const tab = await newTab(path);
    if (!tab) return;
    if (pinned) tab.pinned = true;
    if (pinned) {
      tabs.value = [...tabs.value.filter((t) => t.pinned), ...tabs.value.filter((t) => !t.pinned)];
    }
    activeTabId.value = tab.id;
  }

  function rememberClosed(list: TabState[]) {
    for (const t of list) {
      if (t.path) closedTabs.push({ path: t.path, pinned: t.pinned });
    }
    if (closedTabs.length > 30) closedTabs.splice(0, closedTabs.length - 30);
  }

  function closeTab(id: string, force = false) {
    const idx = tabs.value.findIndex((t) => t.id === id);
    if (idx < 0) return;
    const target = tabs.value[idx];
    if (target.pinned && !force) return;
    rememberClosed([target]);
    if (tabs.value.length === 1) {
      const nt = makeTab(home.value || '/');
      tabs.value = [nt];
      activeTabId.value = nt.id;
      loadTab(nt, true);
      return;
    }
    const wasActive = activeTabId.value === id;
    tabs.value.splice(idx, 1);
    if (wasActive) {
      const next = tabs.value[Math.min(idx, tabs.value.length - 1)];
      activeTabId.value = next.id;
    }
  }

  function closeOtherTabs(id: string) {
    const removed = tabs.value.filter((t) => t.id !== id && !t.pinned);
    rememberClosed(removed);
    tabs.value = tabs.value.filter((t) => t.id === id || t.pinned);
    activeTabId.value = id;
  }

  function closeTabsLeft(id: string) {
    const idx = tabs.value.findIndex((t) => t.id === id);
    if (idx <= 0) return;
    const left = tabs.value.slice(0, idx);
    rememberClosed(left.filter((t) => !t.pinned));
    const keptPinned = left.filter((t) => t.pinned);
    tabs.value = [...keptPinned, ...tabs.value.slice(idx)];
    if (!tabs.value.some((t) => t.id === activeTabId.value)) {
      activeTabId.value = tabs.value[0].id;
    }
  }

  function closeTabsRight(id: string) {
    const idx = tabs.value.findIndex((t) => t.id === id);
    if (idx < 0) return;
    const right = tabs.value.slice(idx + 1);
    rememberClosed(right.filter((t) => !t.pinned));
    tabs.value = [...tabs.value.slice(0, idx + 1), ...right.filter((t) => t.pinned)];
    if (!tabs.value.some((t) => t.id === activeTabId.value)) {
      activeTabId.value = tabs.value[tabs.value.length - 1].id;
    }
  }

  function closeAllTabs() {
    const removed = tabs.value.filter((t) => !t.pinned);
    rememberClosed(removed);
    const pinned = tabs.value.filter((t) => t.pinned);
    if (pinned.length) {
      tabs.value = pinned;
      activeTabId.value = pinned[0].id;
    } else {
      const nt = makeTab(home.value || '/');
      tabs.value = [nt];
      activeTabId.value = nt.id;
      loadTab(nt, true);
    }
  }

  function togglePinTab(id: string) {
    const tab = tabs.value.find((t) => t.id === id);
    if (!tab) return;
    tab.pinned = !tab.pinned;
    // 固定标签页排在前面，取消固定后恢复普通顺序末尾
    tabs.value = [...tabs.value.filter((t) => t.pinned), ...tabs.value.filter((t) => !t.pinned)];
  }

  async function reopenClosedTab() {
    const last = closedTabs.pop();
    if (!last) {
      message.info('没有可重新打开的标签页');
      return;
    }
    const tab = await newTab(last.path);
    if (last.pinned && tab) {
      tab.pinned = true;
      tabs.value = [...tabs.value.filter((t) => t.pinned), ...tabs.value.filter((t) => !t.pinned)];
    }
  }

  async function duplicateTab(id: string) {
    const tab = tabs.value.find((t) => t.id === id);
    if (!tab) return;
    await newTab(tab.path);
  }

  function moveTab(id: string, targetIndex: number) {
    const tab = tabs.value.find((t) => t.id === id);
    if (!tab) return;
    const from = tabs.value.findIndex((t) => t.id === id);
    const remaining = tabs.value.filter((_, i) => i !== from);
    let insert = Math.max(0, Math.min(targetIndex, tabs.value.length));
    if (insert > from) insert -= 1;
    const pinnedCount = remaining.filter((t) => t.pinned).length;
    if (tab.pinned) insert = Math.min(insert, pinnedCount);
    else insert = Math.max(insert, pinnedCount);
    insert = Math.max(0, Math.min(insert, remaining.length));
    const next = [...remaining];
    next.splice(insert, 0, tab);
    tabs.value = next;
  }

  function switchTab(id: string) {
    const tab = tabs.value.find((t) => t.id === id);
    if (!tab) return;
    activeTabId.value = id;
  }

  function nextTab() {
    const idx = tabs.value.findIndex((t) => t.id === activeTabId.value);
    if (idx >= 0) activeTabId.value = tabs.value[(idx + 1) % tabs.value.length].id;
  }

  function prevTab() {
    const idx = tabs.value.findIndex((t) => t.id === activeTabId.value);
    if (idx >= 0)
      activeTabId.value = tabs.value[(idx - 1 + tabs.value.length) % tabs.value.length].id;
  }

  async function navigate(path: string, opts: { newTab?: boolean; replace?: boolean } = {}) {
    if (!path) return;
    if (opts.newTab || !activeTab.value) {
      await newTab(path);
      return;
    }
    const tab = activeTab.value;
    const same = tab.path === path && !tab.searchActive;
    if (same) {
      await loadTab(tab);
      return;
    }
    tab.searchActive = false;
    tab.searchQuery = '';
    tab.searchResults = [];
    tab.searchLoading = false;
    tab.searchId = null;
    tab.searchDone = false;
    tab.filterQuery = '';
    Object.assign(tab.attrFilter, defaultAttrFilter());
    tab.renamingPath = null;
    if (opts.replace) {
      tab.history[tab.histIndex] = path;
    } else {
      tab.history = tab.history.slice(0, tab.histIndex + 1);
      tab.history.push(path);
      tab.histIndex = tab.history.length - 1;
    }
    tab.path = path;
    tab.title = pathTitle(path);
    await loadTab(tab, true);
  }

  async function back() {
    const tab = activeTab.value;
    if (!tab || tab.histIndex <= 0) return;
    tab.histIndex--;
    tab.searchActive = false;
    tab.filterQuery = '';
    Object.assign(tab.attrFilter, defaultAttrFilter());
    tab.path = tab.history[tab.histIndex];
    tab.title = pathTitle(tab.path);
    await loadTab(tab, true);
  }

  async function forward() {
    const tab = activeTab.value;
    if (!tab || tab.histIndex >= tab.history.length - 1) return;
    tab.histIndex++;
    tab.searchActive = false;
    tab.filterQuery = '';
    Object.assign(tab.attrFilter, defaultAttrFilter());
    tab.path = tab.history[tab.histIndex];
    tab.title = pathTitle(tab.path);
    await loadTab(tab, true);
  }

  async function up() {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH || tab.path === SHARED_PATH || isRootPath(tab.path)) return;
    if (isRemotePath(tab.path)) {
      const parent = remoteParentPath(tab.path);
      if (parent && parent !== tab.path) await navigate(parent);
      return;
    }
    await navigate(parentPath(tab.path));
  }

  function setSort(key: Settings['sortByDir'][string]['key']) {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    const settingsStore = useSettingsStore();
    const cur = settingsStore.getSortForDir(tab.path);
    const order = cur.key === key ? (cur.order === 'asc' ? 'desc' : 'asc') : 'asc';
    settingsStore.setSortForDir(tab.path, key, order);
  }

  function selectRowByIndex(index: number, e: MouseEvent) {
    const tab = activeTab.value;
    if (!tab) return;
    const row = displayRows.value[index];
    if (!row) return;
    const shift = e.shiftKey;
    const meta = e.ctrlKey || e.metaKey;
    const mode: 'single' | 'toggle' | 'range' = shift ? 'range' : meta ? 'toggle' : 'single';
    const res = computeSelection({
      selected: tab.selected,
      anchor: tab.anchor,
      targetId: row.path,
      orderedIds: orderedIds.value,
      mode,
    });
    tab.selected = res.selected;
    tab.anchor = res.anchor;
    tab.focused = row.path;
  }

  function selectSingle(path: string) {
    const tab = activeTab.value;
    if (!tab) return;
    tab.selected = [path];
    tab.focused = path;
    tab.anchor = path;
  }

  function selectAll() {
    const tab = activeTab.value;
    if (!tab) return;
    const ids = orderedIds.value;
    tab.selected = [...ids];
    tab.anchor = ids[0] ?? null;
    if (!tab.focused) tab.focused = ids[0] ?? null;
  }

  function setSelection(paths: string[]) {
    const tab = activeTab.value;
    if (!tab) return;
    tab.selected = [...paths];
    tab.anchor = paths[0] ?? null;
    tab.focused = paths[0] ?? null;
  }

  async function createSymlink(path: string) {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    try {
      await api.createSymlink(path, tab.path);
      await refresh();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  function clearSelection() {
    const tab = activeTab.value;
    if (!tab) return;
    tab.selected = [];
    tab.focused = null;
    tab.anchor = null;
  }

  function moveFocusBy(delta: number, extend: boolean) {
    const tab = activeTab.value;
    if (!tab) return;
    const ids = orderedIds.value;
    if (!ids.length) return;
    const next = moveFocus(ids, tab.focused, delta);
    if (!next) return;
    tab.focused = next;
    if (extend) {
      if (!tab.anchor) tab.anchor = tab.selected[0] ?? next;
      tab.selected = selectRangeBetween(ids, tab.anchor, next);
    } else {
      tab.selected = [next];
      tab.anchor = next;
    }
  }

  function moveFocusToIndex(index: number, extend: boolean) {
    const tab = activeTab.value;
    if (!tab) return;
    const ids = orderedIds.value;
    if (!ids.length) return;
    const clamped = Math.max(0, Math.min(ids.length - 1, index));
    const next = ids[clamped];
    tab.focused = next;
    if (extend) {
      if (!tab.anchor) tab.anchor = tab.selected[0] ?? next;
      tab.selected = selectRangeBetween(ids, tab.anchor, next);
    } else {
      tab.selected = [next];
      tab.anchor = next;
    }
  }

  function handleTypeAhead(ch: string) {
    if (typeTimer) clearTimeout(typeTimer);
    typeTimer = setTimeout(() => {
      typeBuffer = '';
    }, 900);
    typeBuffer += ch.toLowerCase();
    const tab = activeTab.value;
    if (!tab) return;
    const rows = displayRows.value;
    let idx = rows.findIndex((r) => r.name.toLowerCase().startsWith(typeBuffer));
    if (idx < 0) {
      const single = rows.findIndex((r) => r.name.toLowerCase().startsWith(ch.toLowerCase()));
      idx = single;
      typeBuffer = ch.toLowerCase();
    }
    if (idx >= 0) {
      const p = rows[idx].path;
      tab.focused = p;
      tab.selected = [p];
      tab.anchor = p;
    }
  }

  function getSelectedPaths(): string[] {
    return activeTab.value?.selected ?? [];
  }

  function startRename(path?: string) {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    const target = path || tab.focused || tab.selected[0];
    if (!target) return;
    tab.renamingPath = target;
  }

  async function commitRename(newName: string) {
    const tab = activeTab.value;
    if (!tab || !tab.renamingPath) return;
    const oldPath = tab.renamingPath;
    const trimmed = newName.trim();
    const oldName = basename(oldPath);
    if (!trimmed || trimmed === oldName) {
      tab.renamingPath = null;
      return;
    }
    // 先退出编辑态，点击其他位置时后续操作不被阻塞；失败按正常保存失败提示并保留原名
    tab.renamingPath = null;
    try {
      if (isRemotePath(oldPath)) {
        const rp = parseRemotePath(oldPath);
        if (!rp) throw new Error('无效的远程路径');
        await api.remoteRename(rp.connectionId, rp.path, trimmed);
        const idx = oldPath.lastIndexOf('/');
        const newPath = oldPath.slice(0, idx + 1) + trimmed;
        const dot = trimmed.lastIndexOf('.');
        const newExt = dot > 0 ? trimmed.slice(dot + 1).toLowerCase() : '';
        // 重命名成功后就地更新当前列表，避免再次请求远程目录导致闪烁
        tab.entries = tab.entries.map((e) =>
          e.path === oldPath ? { ...e, name: trimmed, path: newPath, extension: newExt } : e
        );
        tab.selected = tab.selected.map((p) => (p === oldPath ? newPath : p));
        if (tab.focused === oldPath) tab.focused = newPath;
        if (tab.anchor === oldPath) tab.anchor = newPath;
        dispatchDirsChanged([tab.path], [tab.id]);
        return;
      }
      const newPath = await api.renamePath(oldPath, trimmed);
      tab.selected = tab.selected.map((p) => (p === oldPath ? newPath : p));
      if (tab.focused === oldPath) tab.focused = newPath;
      if (tab.anchor === oldPath) tab.anchor = newPath;
      updatePinnedPathsAfterRename(oldPath, newPath);
      await refresh();
      await refreshHistoryStatus();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  function cancelRename() {
    const tab = activeTab.value;
    if (tab) tab.renamingPath = null;
  }

  async function createFolder() {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    const name = uniqueName(tab.entries.map((e) => e.name), '新建文件夹');
    try {
      if (isRemotePath(tab.path)) {
        const rp = parseRemotePath(tab.path);
        if (!rp) return;
        await api.remoteCreateDir(rp.connectionId, rp.path, name);
        const p = remoteJoin(tab.path, name);
        if (!tab.searchActive) {
          const now = Date.now();
          tab.entries = [
            ...tab.entries,
            {
              name,
              path: p,
              isDir: true,
              isSymlink: false,
              size: 0,
              modified: now,
              created: now,
              isHidden: name.startsWith('.'),
              readonly: false,
              extension: '',
            },
          ];
        } else {
          await refresh();
        }
        tab.selected = [p];
        tab.focused = p;
        tab.anchor = p;
        tab.renamingPath = p;
        dispatchDirsChanged([tab.path], [tab.id]);
        return;
      }
      const p = await api.createFolder(tab.path, name);
      await refresh();
      tab.selected = [p];
      tab.focused = p;
      tab.anchor = p;
      tab.renamingPath = p;
      await refreshHistoryStatus();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function createTextFile() {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    if (isRemotePath(tab.path)) {
      message.info('远程目录暂不支持直接新建文本文档，可使用上传文件');
      return;
    }
    const name = uniqueName(tab.entries.map((e) => e.name), '新建文本文档', '.txt');
    try {
      const p = await api.createFile(tab.path, name);
      await refresh();
      tab.selected = [p];
      tab.focused = p;
      tab.anchor = p;
      tab.renamingPath = p;
      await refreshHistoryStatus();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function copySelected(cut = false) {
    const paths = getSelectedPaths();
    if (!paths.length) return;
    if (paths.some((p) => isRemotePath(p))) {
      message.info('远程文件请使用右键“下载到…”或直接拖拽到本地文件夹');
      return;
    }
    try {
      await api.clipboardSetFiles(paths, cut);
      await refreshClipboardState();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function startTransferOp(
    op: 'copy' | 'move',
    sources: string[],
    dest: string,
    opts?: { clearCut?: boolean }
  ) {
    const transferStore = useTransferStore();
    await transferStore.planAndStart(op, sources, dest, {
      clearCut: opts?.clearCut,
      onDone: async (p) => {
        if (opts?.clearCut) await refreshClipboardState();
        await refresh();
        window.dispatchEvent(new Event('fm:refresh-all'));
        if (activeTab.value?.path === TRASH_PATH) await loadTrash();
        if (p.status === 'done') {
          const tab = activeTab.value;
          if (tab && tab.path !== TRASH_PATH) {
            // 选择目标目录中新增/移动的项
          }
        }
      },
    });
  }

  async function paste(dest?: string) {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    const target = dest || tab.path;
    const clip = await api.clipboardGetFiles().catch(() => ({ paths: [], cut: false }));
    if (!clip.paths.length) {
      message.info('剪贴板中没有文件');
      return;
    }
    await refreshClipboardState();
    if (isRemotePath(target)) {
      const rp = parseRemotePath(target);
      if (!rp) return;
      const local = clip.paths.filter((p) => !isRemotePath(p));
      if (!local.length) {
        message.info('没有可上传的本地文件');
        return;
      }
      try {
        const remoteStore = useRemoteStore();
        const conn = remoteStore.byId.get(rp.connectionId);
        const targetDir = makeRemotePath(rp.connectionId, rp.path);
        message.info('已开始上传到远程目录…');
        await useTransferStore().startRemoteTransfer(
          {
            id: rp.connectionId,
            name: conn?.name || rp.connectionId,
            protocol: conn?.protocol || '',
          },
          'upload',
          local,
          targetDir,
          {
            onDone: (p) => {
              dispatchDirsChanged([targetDir]);
              if (p.status === 'done') message.success(`已上传 ${local.length} 个项目`);
            },
          }
        );
      } catch (e) {
        message.error(extractError(e));
      }
      return;
    }
    await startTransferOp(clip.cut ? 'move' : 'copy', clip.paths, target, {
      clearCut: clip.cut,
    });
  }

  async function transferPathsTo(targetDir: string, paths: string[], copy: boolean) {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    if (isRemotePath(targetDir)) {
      const rp = parseRemotePath(targetDir);
      if (!rp) return;
      const locals = paths.filter((p) => !isRemotePath(p));
      if (!locals.length) {
        message.info('暂不支持远程目录之间的直接复制/移动');
        return;
      }
      try {
        const remoteStore = useRemoteStore();
        const conn = remoteStore.byId.get(rp.connectionId);
        const targetDir = makeRemotePath(rp.connectionId, rp.path);
        message.info('已开始上传到远程目录…');
        await useTransferStore().startRemoteTransfer(
          {
            id: rp.connectionId,
            name: conn?.name || rp.connectionId,
            protocol: conn?.protocol || '',
          },
          'upload',
          locals,
          targetDir,
          {
            onDone: (p) => {
              dispatchDirsChanged([targetDir]);
              if (p.status === 'done') message.success(`已上传 ${locals.length} 个项目`);
            },
          }
        );
      } catch (e) {
        message.error(extractError(e));
      }
      return;
    }
    const remotePaths = paths.filter((p) => isRemotePath(p));
    if (remotePaths.length) {
      if (remotePaths.length !== paths.length) {
        message.warning('不能同时把本地和远程项目放到一起操作');
        return;
      }
      const groups = new Map<string, string[]>();
      for (const p of remotePaths) {
        const rp = parseRemotePath(p);
        if (!rp) continue;
        const list = groups.get(rp.connectionId) || [];
        list.push(rp.path);
        groups.set(rp.connectionId, list);
      }
      try {
        const remoteStore = useRemoteStore();
        const transferStore = useTransferStore();
        message.info('已开始从远程目录下载…');
        for (const [connId, rels] of groups) {
          const conn = remoteStore.byId.get(connId);
          await transferStore.startRemoteTransfer(
            {
              id: connId,
              name: conn?.name || connId,
              protocol: conn?.protocol || '',
            },
            'download',
            rels,
            targetDir,
            {
              onDone: (p) => {
                dispatchDirsChanged([targetDir]);
                if (p.status === 'done') message.success(`已下载 ${rels.length} 个项目到 ${targetDir}`);
              },
            }
          );
        }
      } catch (e) {
        message.error(extractError(e));
      }
      return;
    }
    const valid = paths.filter((p) => {
      if (p === targetDir || isPathWithin(targetDir, p)) {
        message.warning('不能将文件夹复制或移动到自身或其子文件夹中');
        return false;
      }
      if (!copy && parentPath(p) === targetDir) return false;
      return true;
    });
    if (!valid.length) return;
    await startTransferOp(copy ? 'copy' : 'move', valid, targetDir);
  }

  async function doDelete(paths: string[], permanent: boolean) {
    try {
      if (permanent) await api.permanentDelete(paths);
      else await api.trashDelete(paths);
      prunePinnedPathsAfterDelete(paths);
      await refresh();
      if (activeTab.value?.path === TRASH_PATH) await loadTrash();
      await refreshHistoryStatus();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function deleteSelected(permanent = false) {
    const paths = getSelectedPaths();
    if (!paths.length) return;
    await deletePaths(paths, permanent);
  }

  async function deletePaths(paths: string[], permanent = false) {
    if (!paths.length) return;
    const settings = useSettingsStore().settings;
    if (paths.some((p) => isRemotePath(p))) {
      const groups = new Map<string, string[]>();
      for (const p of paths) {
        const rp = parseRemotePath(p);
        if (!rp) continue;
        const list = groups.get(rp.connectionId) || [];
        list.push(rp.path);
        groups.set(rp.connectionId, list);
      }
      const run = async () => {
        try {
          for (const [connId, rels] of groups) {
            await api.remoteDelete(connId, rels);
          }
          message.success(`已删除 ${paths.length} 个远程项目`);
          const gone = new Set(paths);
          const affectedDirs = new Set<string>();
          const updatedTabIds: string[] = [];
          for (const t of tabs.value) {
            if (!isRemotePath(t.path)) continue;
            const hit = t.entries.some((e) => gone.has(e.path));
            if (!hit) continue;
            t.entries = t.entries.filter((e) => !gone.has(e.path));
            t.selected = t.selected.filter((p) => !gone.has(p));
            if (t.focused && gone.has(t.focused)) t.focused = null;
            if (t.anchor && gone.has(t.anchor)) t.anchor = null;
            affectedDirs.add(t.path);
            updatedTabIds.push(t.id);
          }
          if (affectedDirs.size) {
            dispatchDirsChanged([...affectedDirs], updatedTabIds);
          }
        } catch (e) {
          message.error(extractError(e));
        }
      };
      if (settings.deleteConfirm) {
        dialog.warning({
          title: '删除远程项目',
          content: `确定要永久删除选中的 ${paths.length} 个远程项目吗？远程删除无法从回收站恢复。`,
          positiveText: '永久删除',
          negativeText: '取消',
          onPositiveClick: () => {
            void run();
          },
        });
      } else {
        await run();
      }
      return;
    }
    if (!permanent && settings.deleteConfirm) {
      dialog.warning({
        title: '删除',
        content: `确定要将选中的 ${paths.length} 项移至回收站吗？`,
        positiveText: '移至回收站',
        negativeText: '取消',
        onPositiveClick: () => {
          doDelete(paths, false);
        },
      });
    } else if (permanent) {
      dialog.warning({
        title: '永久删除',
        content: `确定要永久删除选中的 ${paths.length} 项吗？此操作无法撤销。`,
        positiveText: '永久删除',
        negativeText: '取消',
        onPositiveClick: () => {
          doDelete(paths, true);
        },
      });
    } else {
      await doDelete(paths, false);
    }
  }

  async function restoreTrash(ids: string[]) {
    if (!ids.length) return;
    try {
      const restored = await api.trashRestore(ids);
      message.success(`已还原 ${restored.length} 项`);
      await loadTrash();
      if (activeTab.value?.path !== TRASH_PATH) await refresh();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function purgeTrash(ids: string[]) {
    if (!ids.length) return;
    dialog.warning({
      title: '永久删除',
      content: `确定要永久删除选中的 ${ids.length} 项吗？此操作无法撤销。`,
      positiveText: '永久删除',
      negativeText: '取消',
      onPositiveClick: async () => {
        try {
          await api.trashPurge(ids);
          await loadTrash();
        } catch (e) {
          message.error(extractError(e));
        }
      },
    });
  }

  async function emptyTrash() {
    if (!trashEntries.value.length) {
      message.info('回收站为空');
      return;
    }
    dialog.warning({
      title: '清空回收站',
      content: `确定要永久删除回收站中的 ${trashEntries.value.length} 项吗？`,
      positiveText: '清空',
      negativeText: '取消',
      onPositiveClick: async () => {
        try {
          await api.trashEmpty();
          await loadTrash();
          message.success('回收站已清空');
        } catch (e) {
          message.error(extractError(e));
        }
      },
    });
  }

  async function openRow(row: Entry) {
    if (row.isDir && !row.name.toLowerCase().endsWith('.app')) {
      await navigate(row.path);
      return;
    }
    if (isRemotePath(row.path)) {
      const rp = parseRemotePath(row.path);
      if (!rp) return;
      try {
        message.info('正在下载并打开远程文件…');
        const local = await api.remoteFetchTemp(rp.connectionId, rp.path);
        await api.openPath(local);
      } catch (e) {
        message.error(extractError(e));
      }
      return;
    }
    if (!row.isDir && isArchiveName(row.name)) {
      recordRecentFile(row.path);
      useUiStore().openArchive(row.path);
      return;
    }
    try {
      recordRecentFile(row.path);
      await api.openPath(row.path);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function ejectVolume(path: string) {
    try {
      await api.ejectVolume(path);
      message.success(`已推出 ${basename(path)}`);
      sidebar.value = await api.getSidebar();
      const t = activeTab.value;
      if (
        t &&
        t.path !== TRASH_PATH &&
        isPathWithin(t.path, path)
      ) {
        await navigate(home.value || '/');
      } else {
        await refresh();
      }
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function batchRename(items: { from: string; toName: string }[]) {
    try {
      const res = await api.renameMany(items);
      await refresh();
      await refreshHistoryStatus();
      return res;
    } catch (e) {
      message.error(extractError(e));
      throw e;
    }
  }

  async function setAttributes(
    paths: string[],
    changes: { hidden?: boolean | null; readonly?: boolean | null }
  ) {
    if (!paths.length) return;
    try {
      for (const p of paths) {
        await api.setFileAttr(p, changes.hidden ?? null, changes.readonly ?? null);
      }
      await refresh();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function compressPaths(paths: string[], destDir?: string) {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH || !paths.length) return;
    try {
      const out = await api.archiveCompress(paths, destDir || tab.path);
      message.success(`已压缩为 ${basename(out)}`);
      await refresh();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function openWith(path: string, appPath: string) {
    try {
      await api.openWith(path, appPath);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function openPaths(paths: string[]) {
    if (!paths.length) return;
    if (paths.length === 1) {
      const row = displayRows.value.find((r) => r.path === paths[0]);
      if (row) {
        await openRow(row);
        return;
      }
    }
    try {
      await api.openPaths(paths);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function openWithMany(paths: string[], appPath: string) {
    if (!paths.length) return;
    try {
      await api.openWithMany(paths, appPath);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function revealInFinder(path: string) {
    try {
      if (isRemotePath(path)) {
        message.info('远程文件请先下载到本地');
        return;
      }
      await api.revealInFinder(path);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function openTerminal(path: string) {
    try {
      if (isRemotePath(path)) {
        message.info('远程目录暂不支持打开本地终端');
        return;
      }
      const target = path || activeTab.value?.path || home.value;
      const dir = target === TRASH_PATH ? home.value : (await api.getProperties(target).catch(() => null))?.isDir
        ? target
        : parentPath(target);
      await api.openTerminal(dir || home.value);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function quickLook(path: string) {
    try {
      if (isRemotePath(path)) {
        const rp = parseRemotePath(path);
        if (!rp) return;
        const local = await api.remoteFetchTemp(rp.connectionId, rp.path);
        await api.quickLookToggle(local);
        return;
      }
      await api.quickLookToggle(path);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function undo() {
    try {
      const res = await api.undo();
      historyStatus.value = res.status;
      message.info(res.message);
      await refresh();
      if (activeTab.value?.path === TRASH_PATH) await loadTrash();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function redo() {
    try {
      const res = await api.redo();
      historyStatus.value = res.status;
      message.info(res.message);
      await refresh();
      if (activeTab.value?.path === TRASH_PATH) await loadTrash();
    } catch (e) {
      message.error(extractError(e));
    }
  }

  function setFilterQuery(q: string) {
    const tab = activeTab.value;
    if (!tab) return;
    if (tab.searchActive) {
      tab.searchActive = false;
      if (tab.searchId) api.searchCancel(tab.searchId).catch(() => {});
      tab.searchId = null;
      tab.searchResults = [];
      tab.searchDone = false;
    }
    tab.filterQuery = q;
    tab.selected = [];
    tab.focused = null;
    tab.anchor = null;
  }

  async function submitSearch(q: string) {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    if (isRemotePath(tab.path)) {
      message.info('远程目录暂不支持递归搜索，可使用即时过滤');
      return;
    }
    const query = q.trim();
    if (!query) {
      await clearSearch();
      return;
    }
    if (tab.searchId) {
      api.searchCancel(tab.searchId).catch(() => {});
    }
    tab.searchActive = true;
    tab.searchQuery = query;
    tab.searchResults = [];
    tab.searchLoading = true;
    tab.searchDone = false;
    tab.selected = [];
    tab.focused = null;
    tab.anchor = null;
    try {
      tab.searchId = await api.searchStart(tab.path, query);
    } catch (e) {
      tab.searchLoading = false;
      message.error(extractError(e));
    }
  }

  async function clearSearch() {
    const tab = activeTab.value;
    if (!tab) return;
    if (tab.searchId) {
      api.searchCancel(tab.searchId).catch(() => {});
    }
    tab.searchActive = false;
    tab.searchQuery = '';
    tab.searchResults = [];
    tab.searchLoading = false;
    tab.searchId = null;
    tab.searchDone = false;
    tab.selected = [];
    tab.focused = null;
    tab.anchor = null;
  }

  async function handleExternalDrop(
    paths: string[],
    targetDir?: string,
    op: 'copy' | 'move' = 'copy'
  ) {
    const tab = activeTab.value;
    if (!tab || tab.path === TRASH_PATH) return;
    const dest = targetDir || tab.path;
    const valid = paths.filter((p) => p && p !== dest);
    if (!valid.length) return;
    if (isRemotePath(dest)) {
      await transferPathsTo(dest, valid, true);
      return;
    }
    await startTransferOp(op, valid, dest);
  }

  async function openNewWindow(path?: string) {
    try {
      const label = `win-${Date.now()}`;
      const url = path ? `/?path=${encodeURIComponent(path)}` : '/';
      const w = new WebviewWindow(label, {
        url,
        title: 'WinFile',
        width: 1100,
        height: 720,
      });
      w.once('tauri://error', (e) => {
        message.error(`无法创建窗口: ${String((e as { payload?: unknown }).payload ?? '')}`);
      });
    } catch (e) {
      message.error(extractError(e));
    }
  }

  function executeAction(action: string) {
    const tab = activeTab.value;
    if (!tab) return;
    const ui = useUiStore();
    const settings = useSettingsStore().settings;
    switch (action) {
      case 'newTab':
        newTab(tab.path);
        break;
      case 'closeTab':
        closeTab(tab.id);
        break;
      case 'nextTab':
        nextTab();
        break;
      case 'prevTab':
        prevTab();
        break;
      case 'tabList':
        ui.triggerTabList();
        break;
      case 'reopenClosedTab':
        reopenClosedTab();
        break;
      case 'newWindow':
        openNewWindow();
        break;
      case 'newFolder':
        createFolder();
        break;
      case 'newFile':
        createTextFile();
        break;
      case 'open': {
        const p = tab.focused ?? getSelectedPaths()[0];
        if (!p) return;
        const row = displayRows.value.find((r) => r.path === p);
        if (row) openRow(row);
        break;
      }
      case 'rename':
        startRename();
        break;
      case 'copy':
        copySelected(false);
        break;
      case 'cut':
        copySelected(true);
        break;
      case 'paste':
        paste();
        break;
      case 'delete':
        deleteSelected(false);
        break;
      case 'permanentDelete':
        deleteSelected(true);
        break;
      case 'undo':
        undo();
        break;
      case 'redo':
        redo();
        break;
      case 'quickLook': {
        const p = getSelectedPaths()[0] ?? tab.focused;
        if (p) quickLook(p);
        break;
      }
      case 'properties': {
        const p = getSelectedPaths()[0] ?? tab.focused;
        if (p) ui.openProperties(p);
        break;
      }
      case 'selectAll':
        selectAll();
        break;
      case 'search':
        ui.triggerSearchFocus();
        break;
      case 'globalSearch':
        ui.openGlobalSearch();
        break;
      case 'address':
        ui.triggerAddressFocus();
        break;
      case 'refresh':
        refresh();
        break;
      case 'back':
        back();
        break;
      case 'forward':
        forward();
        break;
      case 'up':
        up();
        break;
      case 'togglePreview':
        settings.previewVisible = !settings.previewVisible;
        break;
      case 'toggleSidebar':
        ui.sidebarCollapsed = !ui.sidebarCollapsed;
        break;
      case 'toggleHidden':
        settings.showHidden = !settings.showHidden;
        break;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    const tab = activeTab.value;
    if (!tab) return;
    const ui = useUiStore();
    const ctrl = e.ctrlKey || e.metaKey;
    const key = e.key;

    if (isEditableTarget(e.target)) {
      if (key === 'Escape') (e.target as HTMLElement).blur();
      return;
    }

    if (ui.contextMenu.show) {
      ui.closeContextMenu();
      if (key === 'Escape') {
        e.preventDefault();
        return;
      }
    }

    const action = findShortcutAction(e, useSettingsStore().settings.customShortcuts || {});
    if (action) {
      e.preventDefault();
      executeAction(action);
      return;
    }

    if (key === 'Escape') {
      if (tab.searchActive) clearSearch();
      else if (tab.filterQuery) setFilterQuery('');
      else clearSelection();
      return;
    }
    if (key === 'ArrowDown') {
      e.preventDefault();
      if (ctrl) moveFocusToIndex(displayRows.value.length - 1, e.shiftKey);
      else moveFocusBy(1, e.shiftKey);
      return;
    }
    if (key === 'ArrowUp') {
      e.preventDefault();
      if (ctrl) moveFocusToIndex(0, e.shiftKey);
      else moveFocusBy(-1, e.shiftKey);
      return;
    }
    if (key === 'Home') {
      e.preventDefault();
      moveFocusToIndex(0, e.shiftKey);
      return;
    }
    if (key === 'End') {
      e.preventDefault();
      moveFocusToIndex(displayRows.value.length - 1, e.shiftKey);
      return;
    }
    if (key === 'PageDown') {
      e.preventDefault();
      moveFocusBy(15, e.shiftKey);
      return;
    }
    if (key === 'PageUp') {
      e.preventDefault();
      moveFocusBy(-15, e.shiftKey);
      return;
    }
    if (key.length === 1 && !ctrl && !e.altKey) {
      handleTypeAhead(key);
    }
  }

  async function saveStateNow() {
    if (!windowLabel.value) return;
    try {
      const win = getCurrentWindow();
      let bounds: WindowState['bounds'] | undefined;
      try {
        const factor = await win.scaleFactor();
        const pos = await win.outerPosition();
        const size = await win.outerSize();
        const maximized = await win.isMaximized();
        bounds = {
          x: Math.round(pos.x / factor),
          y: Math.round(pos.y / factor),
          width: Math.round(size.width / factor),
          height: Math.round(size.height / factor),
          maximized,
        };
      } catch {
        bounds = undefined;
      }
      const state: WindowState = {
        tabs: tabs.value.map((t) => ({ path: t.path, pinned: t.pinned })),
        activeIndex: Math.max(
          0,
          tabs.value.findIndex((t) => t.id === activeTabId.value)
        ),
        bounds,
      };
      await api.saveWindowState(windowLabel.value, state);
    } catch (e) {
    }
  }

  function scheduleSave() {
    if (!loaded.value) return;
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveStateNow();
    }, 350);
  }

  function scheduleBoundsSave() {
    clearTimeout(boundsTimer);
    boundsTimer = setTimeout(() => {
      saveStateNow();
    }, 500);
  }

  async function init() {
    if (initialized) return;
    initialized = true;
    const win = getCurrentWindow();
    windowLabel.value = win.label || 'main';
    const settingsStore = useSettingsStore();
    const ui = useUiStore();
    const transferStore = useTransferStore();

    if (isSecondary) {
      windowLabel.value = 'secondary';
      await settingsStore.load();
      await transferStore.init();
      home.value = await api.getHome();
      sidebar.value = await api.getSidebar();
      await listen<{ path: string }>('fs-changed', (ev) => {
        const t = activeTab.value;
        if (!t) return;
        if (t.path === ev.payload.path && !t.renamingPath && !t.searchActive) {
          loadTab(t, false);
        }
      });
      await listen<{ searchId: string; entries: SearchHit[] }>('search-result', (ev) => {
        const t = tabs.value.find((x) => x.searchId === ev.payload.searchId);
        if (t) t.searchResults.push(...ev.payload.entries);
      });
      await listen<{ searchId: string; total: number; cancelled: boolean }>(
        'search-done',
        (ev) => {
          const t = tabs.value.find((x) => x.searchId === ev.payload.searchId);
          if (t) {
            t.searchLoading = false;
            t.searchDone = true;
          }
        }
      );
      window.addEventListener('fm:refresh-all', () => {
        const t = activeTab.value;
        if (t && !isRemotePath(t.path) && !t.loading) void loadTab(t, false);
      });
      window.addEventListener('fm:dir-changed', onDirsChanged);
      window.addEventListener('focus', () => refreshRemoteOnFocus());
      document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'visible') refreshRemoteOnFocus();
      });
      const startPath = settingsStore.settings.secondaryPath || home.value;
      const t = makeTab(startPath || home.value);
      tabs.value.push(t);
      activeTabId.value = t.id;
      loaded.value = true;
      await loadTab(t, true);
      watch(
        () => activeTab.value?.path,
        (path) => {
          if (path && path !== TRASH_PATH && path !== SHARED_PATH) {
            if (!isRemotePath(path)) api.watchDir(path).catch(() => {});
            settingsStore.settings.secondaryPath = path;
          }
        },
        { immediate: true }
      );
      return;
    }

    await settingsStore.load();
    try {
      await useRemoteStore().load();
    } catch {
      // ignore
    }
    await transferStore.init();

    const syncModifiers = (e: KeyboardEvent) => {
      heldModifiers.meta = e.metaKey;
      heldModifiers.ctrl = e.ctrlKey;
      heldModifiers.shift = e.shiftKey;
      heldModifiers.alt = e.altKey;
    };
    window.addEventListener('keydown', syncModifiers, true);
    window.addEventListener('keyup', syncModifiers, true);
    window.addEventListener('blur', () => {
      heldModifiers.meta = false;
      heldModifiers.ctrl = false;
      heldModifiers.shift = false;
      heldModifiers.alt = false;
    });
    home.value = await api.getHome();
    sidebar.value = await api.getSidebar();
    await refreshHistoryStatus();
    await refreshClipboardState();

    // 全局事件监听
    await listen<{ path: string }>('fs-changed', (ev) => {
      const t = activeTab.value;
      if (!t) return;
      if (t.path === ev.payload.path && !t.renamingPath) {
        if (t.searchActive) return;
        loadTab(t, false);
      }
    });
    await listen<{ searchId: string; entries: SearchHit[] }>('search-result', (ev) => {
      const t = tabs.value.find((x) => x.searchId === ev.payload.searchId);
      if (t) t.searchResults.push(...ev.payload.entries);
    });
    await listen<{ searchId: string; total: number; cancelled: boolean }>(
      'search-done',
      (ev) => {
        const t = tabs.value.find((x) => x.searchId === ev.payload.searchId);
        if (t) {
          t.searchLoading = false;
          t.searchDone = true;
          if (!t.searchActive) return;
        }
      }
    );
    await listen<{ status: string; op: string }>('transfer-progress', (ev) => {
      if (['done', 'error', 'cancelled'].includes(ev.payload.status)) {
        // 由 transfer store 回调刷新，这里补充回收站刷新
      }
    });
    window.addEventListener('fm:refresh-all', () => {
      const t = activeTab.value;
      if (t && !isRemotePath(t.path) && !t.loading) void loadTab(t, false);
    });
    window.addEventListener('fm:dir-changed', onDirsChanged);
    window.addEventListener('focus', () => refreshRemoteOnFocus());
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'visible') refreshRemoteOnFocus();
    });

    // 恢复窗口状态
    let states: Record<string, WindowState> = {};
    try {
      states = (await api.loadWindowStates()) as Record<string, WindowState>;
    } catch {
      states = {};
    }

    const mine = states[windowLabel.value];
    if (windowLabel.value === 'main') {
      for (const label of Object.keys(states)) {
        if (label === 'main') continue;
        try {
          new WebviewWindow(label, {
            url: '/',
            title: 'WinFile',
            width: 1100,
            height: 720,
          });
        } catch {
          // 忽略重复/无效窗口
        }
      }
    }

    let queryPath = '';
    try {
      queryPath = new URLSearchParams(window.location.search).get('path') || '';
    } catch {
      queryPath = '';
    }
    let launchPaths: string[] = [];
    if (windowLabel.value === 'main') {
      try {
        launchPaths = await api.takeOpenPaths();
      } catch {
        launchPaths = [];
      }
    }
    const savedTabs: { path: string; pinned?: boolean }[] =
      mine && Array.isArray(mine.tabs) && mine.tabs.length > 0
        ? mine.tabs.filter((t) => t && t.path)
        : [];
    const restoredTabs: { path: string; pinned?: boolean }[] = [...savedTabs];
    for (const p of launchPaths) {
      if (!restoredTabs.some((t) => t.path === p)) restoredTabs.push({ path: p });
    }
    if (restoredTabs.length === 0) {
      restoredTabs.push({ path: queryPath || home.value });
    }
    for (const rt of restoredTabs) {
      const t = makeTab(rt.path);
      if (rt.pinned) t.pinned = true;
      tabs.value.push(t);
    }
    tabs.value = [...tabs.value.filter((t) => t.pinned), ...tabs.value.filter((t) => !t.pinned)];
    let activeIdx =
      mine && typeof mine.activeIndex === 'number'
        ? Math.min(Math.max(0, mine.activeIndex), tabs.value.length - 1)
        : 0;
    if (launchPaths.length > 0) {
      const targetPath = launchPaths[launchPaths.length - 1];
      const idx = tabs.value.findIndex((t) => t.path === targetPath);
      if (idx >= 0) activeIdx = idx;
    }
    activeTabId.value = tabs.value[activeIdx]?.id || tabs.value[0]?.id || '';
    loaded.value = true;

    if (mine?.bounds) {
      try {
        const b = mine.bounds;
        if (b.width > 300 && b.height > 200) {
          await win.setSize(new LogicalSize(b.width, b.height));
          await win.setPosition(new LogicalPosition(b.x, b.y));
        }
        if (b.maximized) await win.maximize();
      } catch (e) {
        // 忽略恢复尺寸失败
      }
    }

    const activeTabObj = activeTab.value;

    // 监听当前目录变化并设置文件监听
    watch(
      () => activeTab.value?.path,
      (p) => {
        if (p && p !== TRASH_PATH && p !== SHARED_PATH && !isRemotePath(p)) api.watchDir(p).catch(() => {});
      },
      { immediate: true }
    );

    // 同步正在使用的远程连接：关闭相关标签页或导航离开后立即释放（断开）连接状态
    watch(
      () =>
        tabs.value
          .map((t) => {
            if (!isRemotePath(t.path)) return '';
            return parseRemotePath(t.path)?.connectionId || '';
          })
          .filter(Boolean)
          .sort()
          .join('\n'),
      (key) => {
        const ids = new Set(key ? key.split('\n') : []);
        useRemoteStore().setActiveConnections(ids);
      },
      { immediate: true }
    );

    // 状态持久化
    watch(
      [() => tabs.value.map((t) => `${t.path}|${t.pinned ? 1 : 0}`), activeTabId],
      () => scheduleSave()
    );
    try {
      await win.onMoved(() => scheduleBoundsSave());
      await win.onResized(() => scheduleBoundsSave());
      await win.onCloseRequested(() => {
        clearTimeout(saveTimer);
        if (windowLabel.value !== 'main') {
          api.removeWindowState(windowLabel.value).catch(() => {});
        } else {
          saveStateNow();
        }
      });
    } catch {
      // ignore
    }
    // 先把会话保存下来，再异步加载各标签内容：
    // 受保护目录（如下载/桌面）首次访问会弹系统授权框，不能让它阻塞启动
    scheduleSave();
    for (const t of tabs.value) {
      if (t.id !== activeTabObj?.id) loadTab(t, true);
    }
    if (activeTabObj) loadTab(activeTabObj, true);

    // 其他程序或第二次启动通过命令行参数请求打开目录（单实例转发）
    const applyOpenPaths = async (paths: string[]) => {
      for (const p of paths) {
        const existing = tabs.value.find((t) => t.path === p);
        if (existing) {
          activeTabId.value = existing.id;
          void loadTab(existing, false);
        } else {
          await newTab(p);
        }
      }
    };
    await listen('fm:open-path', async () => {
      let paths: string[] = [];
      try {
        paths = await api.takeOpenPaths();
      } catch {
        return;
      }
      if (paths.length) await applyOpenPaths(paths);
    });
    // 补处理初始化期间到达的打开请求
    try {
      const pending = await api.takeOpenPaths();
      if (pending.length) await applyOpenPaths(pending);
    } catch {
      // ignore
    }
  }

  return {
    // state
    tabs,
    activeTabId,
    activeTab,
    home,
    sidebar,
    loaded,
    windowLabel,
    trashEntries,
    clipboardInfo,
    historyStatus,
    heldModifiers,
    displayRows,
    orderedIds,
    selectedPaths,
    attrFilter,
    hasAttrFilter,
    setAttrFilter,
    clearAttrFilter,
    sortState,
    canGoBack,
    canGoForward,
    canGoUp,
    // init
    init,
    // tabs
    newTab,
    mergeIncomingTab,
    closeTab,
    closeOtherTabs,
    closeTabsLeft,
    closeTabsRight,
    closeAllTabs,
    togglePinTab,
    reopenClosedTab,
    duplicateTab,
    switchTab,
    moveTab,
    nextTab,
    prevTab,
    openNewWindow,
    // navigation
    navigate,
    back,
    forward,
    up,
    refresh,
    setSort,
    // selection
    selectRowByIndex,
    selectSingle,
    selectAll,
    setSelection,
    clearSelection,
    moveFocusBy,
    moveFocusToIndex,
    // rename/create/ops
    startRename,
    commitRename,
    cancelRename,
    createFolder,
    createTextFile,
    createSymlink,
    copySelected,
    paste,
    transferPathsTo,
    deleteSelected,
    deletePaths,
    handleExternalDrop,
    // trash
    loadTrash,
    restoreTrash,
    purgeTrash,
    emptyTrash,
    // open
    openRow,
    openRecentFile,
    openWith,
    openPaths,
    openWithMany,
    revealInFinder,
    openTerminal,
    quickLook,
    batchRename,
    ejectVolume,
    setAttributes,
    compressPaths,
    // history
    undo,
    redo,
    refreshHistoryStatus,
    // search/filter
    setFilterQuery,
    submitSearch,
    clearSearch,
    // keyboard
    handleKeydown,
    // misc
    refreshClipboardState,
  };
  };
}

export const useFsStore = defineStore('fs', createFsSetup(false));
export const useSecondaryFsStore = defineStore('fs-secondary', createFsSetup(true)) as unknown as typeof useFsStore;
export type FsStore = ReturnType<typeof useFsStore>;

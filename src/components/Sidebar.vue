<template>
  <div
    class="sidebar"
    :class="{ collapsed: ui.sidebarCollapsed }"
    :style="{ width: settingsStore.settings.sidebarWidth + 'px' }"
  >
    <div v-if="ui.sidebarCollapsed" class="sidebar-rail">
      <button
        v-for="it in railItems"
        :key="it.path"
        class="rail-btn"
        :class="{ active: navSource === 'quick' && activePlaceKey === it.path }"
        :title="it.name"
        :data-drop-path="dropPathFor(it.path)"
        @click="navigateFrom('quick', it.path)"
        @contextmenu.prevent="onPlaceContext($event, it.path)"
      >
        <n-icon :size="18" :component="iconComponent(it.icon)" />
      </button>
      <button
        v-for="c in settingsStore.settings.sidebarShowRemote ? remoteStore.connections : []"
        :key="'rail-remote-' + c.id"
        class="rail-btn"
        :class="{ active: navSource === 'remote' && activeRemoteId === c.id }"
        :title="c.name"
        :data-drop-path="remoteRootPath(c.id)"
        @click="navigateFrom('remote', remoteRootPath(c.id))"
        @contextmenu.prevent="onRemoteContext($event, c)"
      >
        <n-icon :size="18" :component="iconComponent('network')" />
      </button>
    </div>
    <div v-else class="sidebar-inner">
      <div class="sidebar-search">
        <n-input v-model:value="sideQuery" size="tiny" clearable placeholder="搜索侧边栏" />
      </div>
      <template v-if="settingsStore.settings.sidebarShowQuickAccess">
        <div class="side-section-title">快速访问</div>
        <n-menu
          :options="quickOptions"
          :value="navSource === 'quick' ? activePlaceKey : null"
          :render-label="renderQuickLabel"
          :indent="14"
          :root-indent="12"
          :default-expanded-keys="[]"
          @update:value="onNav"
        />
      </template>

      <template v-for="grp in visibleGroups" :key="grp.id">
        <div class="side-group" @contextmenu.prevent="onGroupContext($event, grp.id)">
          <div class="side-section-title side-group-title">{{ grp.name }}</div>
          <div
            v-for="it in grp.items"
            :key="grp.id + ':' + it.path"
            class="side-item side-group-item"
            :class="{ active: navSource === 'group' && fs.activeTab?.path === it.path }"
            :title="it.path"
            :data-drop-path="dropPathFor(it.path)"
            @click="navigateFrom('group', it.path)"
            @contextmenu.prevent.stop="onGroupItemContext($event, grp.id, it.path)"
          >
            <n-icon :size="15" :component="iconComponent('folder')" />
            <span class="side-label">{{ it.name }}</span>
          </div>
          <div v-if="!grp.items.length" class="side-empty">空分组</div>
        </div>
      </template>

      <template v-if="settingsStore.settings.sidebarShowRemote">
        <div class="side-section-title side-section-with-action">
          <span>远程</span>
          <button class="side-clear" title="管理远程连接" @click="remoteStore.openDialog()">管理</button>
        </div>
        <div v-if="!remoteConnections.length" class="side-empty remote-hint" @click="remoteStore.openDialog()">
          添加远程连接…
        </div>
        <div
          v-for="c in remoteConnections"
          :key="'remote-' + c.id"
          class="cloud-item remote-item"
          :class="{ active: navSource === 'remote' && activeRemoteId === c.id }"
          :data-drop-path="remoteRootPath(c.id)"
          :title="`${c.protocol}://${c.host}${c.share ? '/' + c.share : ''}${c.root || ''}`"
          @click="navigateFrom('remote', remoteRootPath(c.id))"
          @contextmenu.prevent="onRemoteContext($event, c)"
        >
          <n-icon :size="15" :component="iconComponent('network')" />
          <span class="side-label">{{ c.name }}</span>
          <span
            class="remote-status-dot"
            :class="remoteStore.statusOf(c.id).status"
            :title="remoteStatusTitle(c.id)"
          ></span>
        </div>
      </template>

      <template v-if="settingsStore.settings.sidebarShowLocations && cloudPlaces.length">
        <div class="side-section-title">位置</div>
        <div class="cloud-list">
          <div
            v-for="pl in cloudPlaces"
            :key="'cloud-' + pl.path"
            class="cloud-item"
            :class="{ active: navSource === 'cloud' && fs.activeTab?.path === pl.path }"
            :data-drop-path="dropPathFor(pl.path)"
            :title="pl.path"
            @click="navigateFrom('cloud', pl.path)"
            @contextmenu.prevent="onPlaceContext($event, pl.path, 'cloud')"
          >
            <n-icon :size="15" :component="iconComponent(pl.icon)" />
            <span class="side-label">{{ pl.name }}</span>
          </div>
        </div>
      </template>

      <template v-if="settingsStore.settings.recentEnabled && recentPaths.length">
        <div class="side-section-title side-section-with-action">
          <span>最近访问位置</span>
          <button class="side-clear" @click="clearRecent('paths')">清除</button>
        </div>
        <div class="recent-list">
          <div
            v-for="p in recentPaths"
            :key="'rp-' + p"
            class="recent-item"
            :data-drop-path="p"
            :title="p"
            @click="navigateFrom('recent', p)"
            @contextmenu.prevent="onRecentContext($event, p, 'path')"
          >
            <n-icon :size="15" :component="iconComponent('folder')" />
            <span class="side-label">{{ basename(p) }}</span>
          </div>
        </div>
      </template>

      <template v-if="settingsStore.settings.recentEnabled && recentFiles.length">
        <div class="side-section-title side-section-with-action">
          <span>最近访问文件</span>
          <button class="side-clear" @click="clearRecent('files')">清除</button>
        </div>
        <div class="recent-list">
          <div
            v-for="p in recentFiles"
            :key="'rf-' + p"
            class="recent-item"
            :title="p"
            @click="fs.openRecentFile(p)"
            @contextmenu.prevent="onRecentContext($event, p, 'file')"
          >
            <n-icon :size="15" :component="iconComponent(fileIcon(p))" />
            <span class="side-label">{{ basename(p) }}</span>
          </div>
        </div>
      </template>

      <template v-if="settingsStore.settings.sidebarShowTree">
        <div class="side-section-title">目录树</div>
        <div class="tree-wrap">
          <n-tree
            :key="treeDataKey"
            block-line
            :data="treeData"
            :on-load="onLoadTree"
            :selected-keys="[]"
            :default-expanded-keys="[]"
            :render-label="renderTreeLabel as any"
            :cancelable="false"
            @update:selected-keys="onTreeSelect"
          />
        </div>
      </template>

      <template v-if="settingsStore.settings.sidebarShowDisks">
        <div class="side-section-title">磁盘</div>
        <div class="volume-list">
        <div
          v-for="v in fs.sidebar.volumes"
          :key="v.path"
          class="volume-item"
          :class="{ active: navSource === 'volume' && activeVolumePath === v.path }"
          :data-drop-path="v.path"
          @click="navigateFrom('volume', v.path)"
          @contextmenu.prevent="onVolumeContext($event, v.path)"
        >
          <div class="volume-head">
            <n-icon :size="16" :component="iconComponent('volume')" />
            <span class="volume-name" :title="v.path">{{ v.name }}</span>
            <button
              v-if="v.ejectable"
              class="volume-eject"
              title="推出"
              @click.stop="fs.ejectVolume(v.path)"
            >
              <n-icon :size="14" :component="iconComponent('eject')" />
            </button>
          </div>
          <n-progress
            type="line"
            :percentage="capacity(v)"
            :show-indicator="false"
            :height="4"
            :processing="false"
          />
          <div class="volume-info">
            {{ formatSize(v.available, settingsStore.settings.unit1024) }} 可用 /
            {{ formatSize(v.total, settingsStore.settings.unit1024) }}
          </div>
        </div>
          <div v-if="!fs.sidebar.volumes.length" class="side-empty">无磁盘信息</div>
        </div>
      </template>
    </div>
    <div class="sidebar-resizer" title="拖动调整宽度" @mousedown.prevent="startResize"></div>
  </div>
</template>

<script setup lang="ts">
import { computed, h, onBeforeUnmount, onMounted, ref, watch, type VNodeChild } from 'vue';
import {
  NIcon,
  NInput,
  NMenu,
  NProgress,
  NTree,
  type MenuOption,
  type TreeOption,
} from 'naive-ui';
import type { Volume } from '../types';
import { api } from '../services/api';
import { useActiveFs } from '../stores/pane';
import { useSettingsStore } from '../stores/settings';
import { useUiStore } from '../stores/ui';
import { useRemoteStore } from '../stores/remote';
import { icon, iconComponent } from '../icons';
import { formatSize, iconKey } from '../utils/format';
import {
  basename,
  isLocalFsPath,
  isPathWithin,
  isRootPath,
  isWindowsPath,
  rootDisplayName,
  TRASH_PATH,
} from '../utils/path';
import { isDefaultQuickAccessPlace, placeKey } from '../utils/place';
import { naturalCompare } from '../utils/sort';
import { promptGroupName } from '../utils/groupDialog';
import { isRemotePath, parseRemotePath, remoteRootPath } from '../utils/remote';
import { isWindowsPlatform, revealInFileManagerLabel } from '../utils/platform';
import { writeClipboardText } from '../utils/inputClipboard';
import { dialog } from '../services/feedback';

const fs = useActiveFs();
const settingsStore = useSettingsStore();
const ui = useUiStore();
const remoteStore = useRemoteStore();

const isCloudPlace = (p: { icon: string }) => p.icon === 'cloud' || p.icon === 'network';

const sideQuery = ref('');
const q = computed(() => sideQuery.value.trim().toLowerCase());
function matchesSide(name: string, _path: string): boolean {
  const key = q.value;
  if (!key) return true;
  return name.toLowerCase().includes(key);
}

const allCloudPlaces = computed(() => fs.sidebar.places.filter(isCloudPlace));
const cloudPlaces = computed(() =>
  allCloudPlaces.value.filter((x) => matchesSide(x.name, x.path))
);

const railItems = computed(() => {
  const pinned = settingsStore.settings.pinnedPaths;
  const hidden = new Set(settingsStore.settings.quickAccessHidden || []);
  const places = fs.sidebar.places.filter(
    (pl) => isDefaultQuickAccessPlace(pl) && !hidden.has(placeKey(pl))
  );
  return [
    ...places.map((pl) => ({ name: pl.name, path: pl.path, icon: pl.icon })),
    ...pinned
      .filter((p) => !fs.sidebar.places.some((pl) => pl.path === p))
      .map((p) => ({ name: basename(p), path: p, icon: 'pin' })),
  ];
});

const visibleGroups = computed(() => {
  const groups = settingsStore.settings.sidebarGroups || [];
  return groups
    .map((g) => {
      const nameMatches = !!q.value && g.name.toLowerCase().includes(q.value);
      const items = g.paths
        .filter((p) => nameMatches || matchesSide(basename(p), p))
        .map((p) => ({ path: p, name: basename(p) }));
      return { id: g.id, name: g.name, items };
    })
    .filter((g) => {
      if (!q.value) return true;
      return g.items.length > 0 || g.name.toLowerCase().includes(q.value);
    });
});

const remoteConnections = computed(() =>
  remoteStore.connections.filter((c) => matchesSide(c.name, c.host))
);

const activeRemoteId = computed(() => {
  const p = fs.activeTab?.path || '';
  return parseRemotePath(p)?.connectionId || null;
});

// 侧边栏高亮只跟随用户实际点击的区块，避免同一路径在快速访问/目录树/位置中同时亮起
type SidebarNavSource =
  | 'quick'
  | 'group'
  | 'remote'
  | 'cloud'
  | 'recent'
  | 'tree'
  | 'volume'
  | 'other';
const navSource = ref<SidebarNavSource>('other');
let pendingNav: { source: SidebarNavSource; path: string } | null = null;

function normalizeNavPath(p: string): string {
  if (isRootPath(p)) return p;
  return p.length > 1 ? p.replace(/[\\/]+$/, '') : p;
}

async function navigateFrom(
  source: SidebarNavSource,
  path: string,
  opts?: { newTab?: boolean; replace?: boolean }
) {
  navSource.value = source;
  pendingNav = { source, path };
  try {
    await fs.navigate(path, opts);
  } finally {
    if (pendingNav && pendingNav.path === path) pendingNav = null;
  }
}

watch(
  () => fs.activeTab?.path,
  (p) => {
    if (
      pendingNav &&
      p &&
      normalizeNavPath(p) === normalizeNavPath(pendingNav.path)
    ) {
      navSource.value = pendingNav.source;
    } else {
      navSource.value = 'other';
    }
    pendingNav = null;
  }
);

function remoteStatusTitle(id: string): string {
  const st = remoteStore.statusOf(id);
  if (st.status === 'online') {
    return st.latencyMs > 0 ? `在线 · ${st.latencyMs} ms` : '在线';
  }
  if (st.status === 'offline') return st.lastError ? `离线：${st.lastError}` : '离线';
  if (st.status === 'checking') return '连接中…';
  return '未检测';
}

function onRemoteContext(e: MouseEvent, c: import('../types').RemoteConnection) {
  const options = [
    { label: '打开', key: 'open' },
    { label: '编辑连接', key: 'edit' },
    { label: '测试连接', key: 'test' },
    { type: 'divider', key: 'd' },
    { label: '删除连接', key: 'delete' },
  ];
  ui.openContextMenu(e, options, async (key) => {
    if (key === 'open') void navigateFrom('remote', remoteRootPath(c.id));
    else if (key === 'edit') remoteStore.openEditor('edit', c);
    else if (key === 'test') {
      try {
        const res = await remoteStore.test(c.id);
        dialog.success({ title: '连接成功', content: `${c.name}：${res}` });
      } catch (err) {
        dialog.error({
          title: '连接失败',
          content: String((err as { message?: string })?.message || err),
        });
      }
    } else if (key === 'delete') {
      dialog.warning({
        title: '删除远程连接',
        content: `确定删除远程连接“${c.name}”吗？`,
        positiveText: '删除',
        negativeText: '取消',
        onPositiveClick: async () => {
          try {
            await remoteStore.remove(c.id);
          } catch (err) {
            dialog.error({ title: '删除失败', content: String((err as { message?: string })?.message || err) });
          }
        },
      });
    }
  });
}

function onGroupContext(e: MouseEvent, groupId: string) {
  const options = [
    { label: '重命名分组', key: 'rename' },
    { label: '删除分组', key: 'delete' },
  ];
  ui.openContextMenu(e, options, (key) => {
    const groups = settingsStore.settings.sidebarGroups || [];
    const group = groups.find((g) => g.id === groupId);
    if (!group) return;
    if (key === 'rename') {
      promptGroupName('重命名分组', group.name, (name) => {
        group.name = name;
      });
    } else if (key === 'delete') {
      settingsStore.settings.sidebarGroups = groups.filter((g) => g.id !== groupId);
    }
  });
}

function onGroupItemContext(e: MouseEvent, groupId: string, path: string) {
  const options = [
    { label: '在新标签页中打开', key: 'newtab' },
    { label: '从分组中移除', key: 'remove' },
    { label: '属性', key: 'props' },
  ];
  ui.openContextMenu(e, options, (key) => {
    if (key === 'newtab') void navigateFrom('group', path, { newTab: true });
    else if (key === 'remove') {
      const group = (settingsStore.settings.sidebarGroups || []).find((g) => g.id === groupId);
      if (group) group.paths = group.paths.filter((p) => p !== path);
    } else if (key === 'props') ui.openProperties(path);
  });
}

function dropPathFor(path: string): string | undefined {
  return path.endsWith('://') ? undefined : path;
}

const quickOptions = computed<MenuOption[]>(() => {
  const pinned = settingsStore.settings.pinnedPaths;
  const hidden = new Set(settingsStore.settings.quickAccessHidden || []);
  const places = fs.sidebar.places.filter(
    (pl) => isDefaultQuickAccessPlace(pl) && !hidden.has(placeKey(pl))
  );
  const items: { name: string; path: string }[] = [
    // 系统常用位置放在上方，用户自定义固定的放在下方
    ...places.map((pl) => ({ name: pl.name, path: pl.path })),
    ...pinned
      .filter((p) => !fs.sidebar.places.some((pl) => pl.path === p))
      .map((p) => ({ name: basename(p), path: p })),
  ];
  return items
    .filter((it) => matchesSide(it.name, it.path))
    .map((it) => ({ label: it.name, key: it.path }));
});

const activePlaceKey = computed(() => {
  const p = fs.activeTab?.path || '';
  const hit = fs.sidebar.places.find((x) => x.path === p);
  if (hit) return hit.path;
  return settingsStore.settings.pinnedPaths.includes(p) ? p : null;
});

const activeVolumePath = computed(() => {
  const p = fs.activeTab?.path || '';
  const matches = fs.sidebar.volumes.filter((v) => isPathWithin(p, v.path));
  matches.sort((a, b) => b.path.length - a.path.length);
  return matches[0]?.path || null;
});

function renderQuickLabel(option: MenuOption): VNodeChild {
  const key = String(option.key);
  const place = fs.sidebar.places.find((p) => p.path === key);
  const pinned = settingsStore.settings.pinnedPaths.includes(key);
  return h(
    'div',
    {
      class: 'side-item',
      'data-drop-path': key.endsWith('://') ? undefined : key,
      onContextmenu: (e: MouseEvent) => onPlaceContext(e, key, 'quick'),
    },
    [
      h(NIcon, {
        size: 16,
        component: iconComponent(place?.icon || (pinned ? 'pin' : 'folder')),
      }),
      h('span', { class: 'side-label' }, String(option.label ?? '')),
    ]
  );
}

function onPlaceContext(e: MouseEvent, path: string, source: 'quick' | 'cloud' = 'quick') {
  e.preventDefault();
  e.stopPropagation();
  const pinned = settingsStore.settings.pinnedPaths.includes(path);
  const virtual = path.endsWith('://');
  const options = [
    { label: '在新标签页中打开', key: 'newtab', icon: () => icon('newWindow') },
    ...(virtual
      ? []
      : [
          pinned
            ? { label: '取消固定快速访问', key: 'unpin', icon: () => icon('pin') }
            : { label: '固定到快速访问', key: 'pin', icon: () => icon('pin') },
          { label: revealInFileManagerLabel(), key: 'reveal', icon: () => icon('link') },
          { label: '在终端中打开', key: 'terminal', icon: () => icon('terminal') },
          { label: '复制路径', key: 'copyPath', icon: () => icon('copyPath') },
        ]),
  ];
  ui.openContextMenu(e, options, async (key) => {
    if (key === 'newtab') void navigateFrom(source, path, { newTab: true });
    else if (key === 'pin') {
      if (!settingsStore.settings.pinnedPaths.includes(path)) {
        settingsStore.settings.pinnedPaths.push(path);
      }
    } else if (key === 'unpin') {
      settingsStore.settings.pinnedPaths = settingsStore.settings.pinnedPaths.filter(
        (p) => p !== path
      );
    } else if (key === 'reveal') fs.revealInFinder(path);
    else if (key === 'terminal') fs.openTerminal(path);
    else if (key === 'copyPath') {
      await writeClipboardText(path);
    }
  });
}

function onVolumeContext(
  e: MouseEvent,
  path: string,
  source: 'volume' | 'tree' = 'volume'
) {
  const pinned = settingsStore.settings.pinnedPaths.includes(path);
  const options = [
    { label: '在新标签页中打开', key: 'newtab', icon: () => icon('newWindow') },
    pinned
      ? { label: '取消固定快速访问', key: 'unpin', icon: () => icon('pin') }
      : { label: '固定到快速访问', key: 'pin', icon: () => icon('pin') },
    { label: '分析磁盘占用…', key: 'diskusage', icon: () => icon('archive') },
    { label: revealInFileManagerLabel(), key: 'reveal', icon: () => icon('link') },
    { label: '在终端中打开', key: 'terminal', icon: () => icon('terminal') },
    ...(fs.sidebar.volumes.find((v) => v.path === path)?.ejectable
      ? [{ label: '推出', key: 'eject', icon: () => icon('eject') }]
      : []),
    { type: 'divider', key: 'd1' },
    { label: '属性', key: 'props', icon: () => icon('info') },
  ];
  ui.openContextMenu(e, options, (key) => {
    if (key === 'newtab') void navigateFrom(source, path, { newTab: true });
    else if (key === 'pin') {
      if (!settingsStore.settings.pinnedPaths.includes(path)) {
        settingsStore.settings.pinnedPaths.push(path);
      }
    } else if (key === 'unpin') {
      settingsStore.settings.pinnedPaths = settingsStore.settings.pinnedPaths.filter(
        (p) => p !== path
      );
    } else if (key === 'reveal') fs.revealInFinder(path);
    else if (key === 'terminal') fs.openTerminal(path);
    else if (key === 'eject') fs.ejectVolume(path);
    else if (key === 'props') ui.openProperties(path);
    else if (key === 'diskusage') ui.openDiskUsage(path);
  });
}

function onNav(key: string) {
  void navigateFrom('quick', key);
}

const recentPaths = computed(() =>
  (settingsStore.settings.recentPaths || [])
    .filter((p) => matchesSide(basename(p), p))
    .slice(0, 8)
);
const recentFiles = computed(() =>
  (settingsStore.settings.recentFiles || [])
    .filter((p) => matchesSide(basename(p), p))
    .slice(0, 6)
);

function clearRecent(kind: 'paths' | 'files') {
  if (kind === 'paths') settingsStore.settings.recentPaths = [];
  else settingsStore.settings.recentFiles = [];
}

function removeRecent(path: string, kind: 'path' | 'file') {
  if (kind === 'path') {
    settingsStore.settings.recentPaths = settingsStore.settings.recentPaths.filter(
      (p) => p !== path
    );
  } else {
    settingsStore.settings.recentFiles = settingsStore.settings.recentFiles.filter(
      (p) => p !== path
    );
  }
}

function fileIcon(p: string): string {
  const name = basename(p);
  const idx = name.lastIndexOf('.');
  const ext = idx > 0 ? name.slice(idx + 1).toLowerCase() : '';
  return iconKey({ isDir: false, extension: ext, name });
}

function onRecentContext(e: MouseEvent, path: string, kind: 'path' | 'file') {
  const options = [
    { label: '从列表中移除', key: 'remove' },
    { label: '清空列表', key: 'clear' },
  ];
  ui.openContextMenu(e, options, (key) => {
    if (key === 'remove') removeRecent(path, kind);
    else if (key === 'clear') clearRecent(kind === 'path' ? 'paths' : 'files');
  });
}

onMounted(() => {
  void remoteStore.ensureLoaded();
  void pruneMissingPinnedPaths(true);
  window.addEventListener('focus', onPinPruneFocus);
  document.addEventListener('visibilitychange', onPinPruneVisibility);
});

onBeforeUnmount(() => {
  window.removeEventListener('focus', onPinPruneFocus);
  document.removeEventListener('visibilitychange', onPinPruneVisibility);
});

function capacity(v: Volume): number {
  if (!v.total) return 0;
  return Math.min(100, Math.max(0, Math.round(((v.total - v.available) / v.total) * 100)));
}

// 目录树：第一个根节点固定为系统根目录，其余为用户固定的目录
interface TreeRootEntry {
  prefix: string;
  path: string;
  pinned: boolean;
}

const treeSystemRoot = computed(() => {
  if (!isWindowsPlatform()) return '/';
  const volume = fs.sidebar.volumes.find(
    (v) => !v.removable && /^[A-Za-z]:[\\/]?$/.test(v.path)
  );
  return volume?.path || 'C:\\';
});

const treeRoots = computed<TreeRootEntry[]>(() => {
  const rootPath = treeSystemRoot.value;
  const pinned = (settingsStore.settings.treePinnedPaths || []).filter(
    (p) => typeof p === 'string' && isLocalFsPath(p) && !isRootPath(p) && !p.endsWith('://')
  );
  return [
    { prefix: 'r0', path: rootPath, pinned: false },
    ...[...new Set(pinned)].map((path, i) => ({ prefix: `r${i + 1}`, path, pinned: true })),
  ];
});
const treeDataKey = computed(() => treeRoots.value.map((r) => r.path).join('\n'));

function treeNodeKey(prefix: string, path: string): string {
  return `${prefix}:${path}`;
}
function treePathFromKey(key: string | number): string {
  const s = String(key);
  const i = s.indexOf(':');
  return i >= 0 ? s.slice(i + 1) : s;
}
function treePrefixFromKey(key: string | number): string {
  const s = String(key);
  const i = s.indexOf(':');
  return i >= 0 ? s.slice(0, i) : 'r0';
}
function treeRootLabel(path: string): string {
  if (isRootPath(path)) {
    return isWindowsPath(path) ? path.slice(0, 2) : rootDisplayName();
  }
  return basename(path) || path;
}

const treeData = ref<TreeOption[]>([]);
watch(
  treeRoots,
  (roots) => {
    treeData.value = roots.map((r) => ({
      key: treeNodeKey(r.prefix, r.path),
      label: treeRootLabel(r.path),
      isLeaf: false,
    }));
  },
  { immediate: true }
);

function isTreePinned(path: string): boolean {
  return (settingsStore.settings.treePinnedPaths || []).includes(path);
}

function toggleTreePinned(path: string) {
  if (!path || isRootPath(path) || path.endsWith('://') || !isLocalFsPath(path)) return;
  if (isTreePinned(path)) {
    settingsStore.settings.treePinnedPaths = (settingsStore.settings.treePinnedPaths || []).filter(
      (p) => p !== path
    );
  } else if (!settingsStore.settings.treePinnedPaths.includes(path)) {
    settingsStore.settings.treePinnedPaths = [...settingsStore.settings.treePinnedPaths, path];
  }
}

function onTreeNodeContext(e: MouseEvent, path: string) {
  e.preventDefault();
  e.stopPropagation();
  if (isRootPath(path)) {
    onVolumeContext(e, path, 'tree');
    return;
  }
  const pinned = isTreePinned(path);
  const options = [
    { label: '在新标签页中打开', key: 'newtab', icon: () => icon('newWindow') },
    pinned
      ? { label: '取消固定目录树', key: 'unpin', icon: () => icon('pin') }
      : { label: '固定到目录树', key: 'pin', icon: () => icon('pin') },
    { label: revealInFileManagerLabel(), key: 'reveal', icon: () => icon('link') },
    { label: '在终端中打开', key: 'terminal', icon: () => icon('terminal') },
    { label: '复制路径', key: 'copyPath', icon: () => icon('copyPath') },
    { type: 'divider', key: 'd' },
    { label: '属性', key: 'props', icon: () => icon('info') },
  ];
  ui.openContextMenu(e, options, async (key) => {
    if (key === 'newtab') void navigateFrom('tree', path, { newTab: true });
    else if (key === 'pin' || key === 'unpin') toggleTreePinned(path);
    else if (key === 'reveal') fs.revealInFinder(path);
    else if (key === 'terminal') fs.openTerminal(path);
    else if (key === 'copyPath') {
      await writeClipboardText(path);
    } else if (key === 'props') ui.openProperties(path);
  });
}

async function onLoadTree(node: TreeOption) {
  const prefix = treePrefixFromKey(node.key as string);
  const path = treePathFromKey(node.key as string);
  try {
    const listing = await api.listDir(path);
    const dirs = listing.entries
      .filter((e) => e.isDir && !e.isHidden)
      .sort((a, b) => naturalCompare(a.name, b.name));
    node.children = dirs.map((d) => ({
      key: treeNodeKey(prefix, d.path),
      label: d.name,
      isLeaf: false,
    }));
  } catch {
    node.children = [];
  }
}

const activeTreePath = computed(() => {
  const p = fs.activeTab?.path;
  return p && p !== TRASH_PATH && !isRemotePath(p) ? p : '';
});

function renderTreeLabel(props: any): VNodeChild {
  const node = (props?.option ?? props?.node ?? props) as TreeOption;
  const key = String(node.key);
  const path = treePathFromKey(key);
  const pinnedTop = treeRoots.value.some(
    (r) => r.pinned && r.path === path && treeNodeKey(r.prefix, r.path) === key
  );
  return h(
    'div',
    {
      class: [
        'side-item',
        'tree-item',
        path === activeTreePath.value && navSource.value === 'tree' ? 'active' : '',
      ],
      'data-drop-path': path,
      title: path,
      onContextmenu: (e: MouseEvent) => onTreeNodeContext(e, path),
    },
    [
      h(NIcon, { size: 15, component: iconComponent(isRootPath(path) ? 'volume' : 'folder') }),
      h('span', { class: 'side-label' }, String(node.label ?? '')),
      ...(pinnedTop
        ? [h(NIcon, { size: 12, class: 'tree-pin-ico', component: iconComponent('pin') })]
        : []),
    ]
  );
}

function onTreeSelect(keys: Array<string | number>) {
  const k = keys[0];
  if (k === undefined) return;
  void navigateFrom('tree', treePathFromKey(k));
}

// 清理已经不存在的固定路径（文件夹被删除或外接卷拔掉后自动从左侧列表移除）
let pruningPins = false;
let lastPinPrune = 0;
async function pruneMissingPinnedPaths(force = false) {
  if (pruningPins) return;
  const now = Date.now();
  if (!force && now - lastPinPrune < 3000) return;
  lastPinPrune = now;
  const st = settingsStore.settings;
  const paths = [
    ...new Set([...(st.pinnedPaths || []), ...(st.treePinnedPaths || [])]),
  ].filter((p) => typeof p === 'string' && isLocalFsPath(p));
  if (!paths.length) return;
  pruningPins = true;
  try {
    const missing = new Set<string>();
    await Promise.all(
      paths.map(async (p) => {
        try {
          const props = await api.getProperties(p);
          if (!props.isDir) missing.add(p);
        } catch {
          missing.add(p);
        }
      })
    );
    if (!missing.size) return;
    if ((st.pinnedPaths || []).some((p) => missing.has(p))) {
      st.pinnedPaths = (st.pinnedPaths || []).filter((p) => !missing.has(p));
    }
    if ((st.treePinnedPaths || []).some((p) => missing.has(p))) {
      st.treePinnedPaths = (st.treePinnedPaths || []).filter((p) => !missing.has(p));
    }
  } finally {
    pruningPins = false;
  }
}

function onPinPruneFocus() {
  void pruneMissingPinnedPaths();
}
function onPinPruneVisibility() {
  if (!document.hidden) void pruneMissingPinnedPaths();
}

watch(
  () => fs.activeTab?.path,
  () => {
    void pruneMissingPinnedPaths();
  }
);

function startResize(e: MouseEvent) {
  const startX = e.clientX;
  const startW = settingsStore.settings.sidebarWidth;
  const onMove = (ev: MouseEvent) => {
    settingsStore.settings.sidebarWidth = Math.min(
      720,
      Math.max(160, startW + ev.clientX - startX)
    );
  };
  const onUp = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
  };
  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', onUp);
}
</script>
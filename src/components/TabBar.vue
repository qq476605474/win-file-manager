<template>
  <div class="tab-bar">
    <div ref="scrollRef" class="tab-scroll" @wheel.prevent="onWheel">
      <div
        v-for="tab in fs.tabs"
        :key="tab.id"
        class="tab-item"
        :class="{ active: tab.id === fs.activeTabId, pinned: tab.pinned, dragging: dragTabId === tab.id, 'dragging-out': dragOutId === tab.id }"
        :data-tab-id="tab.id"
        :data-drop-path="tab.path === TRASH_PATH ? undefined : tab.path"
        @pointerdown.left="onTabPointerDown($event, tab)"
        @dblclick="fs.duplicateTab(tab.id)"
        @auxclick.middle.prevent="fs.closeTab(tab.id)"
        @contextmenu.prevent.stop="openTabMenu($event, tab)"
      >
        <n-icon
          :size="14"
          :component="tab.pinned ? iconComponent('pin') : tab.path === TRASH_PATH ? iconComponent('trash') : iconComponent('folder')"
          class="tab-ico"
        />
        <span class="tab-title">{{ tab.title }}</span>
        <button v-if="!tab.pinned" class="tab-close" title="关闭标签页" @click.stop="fs.closeTab(tab.id)" @mousedown.stop>
          <n-icon :size="12" :component="iconComponent('dismiss')" />
        </button>
      </div>
      <div v-if="dragIndicator" class="tab-drop-indicator" :style="dragIndicator"></div>
    </div>

    <n-dropdown
      trigger="manual"
      placement="bottom-end"
      size="small"
      :show="showAllTabs"
      :options="tabListOptions"
      @select="onSelectTab"
      @clickoutside="showAllTabs = false"
      @keydown.esc="showAllTabs = false"
    >
      <button
        class="tab-add tab-all-btn"
        :class="{ active: showAllTabs }"
        title="所有标签页 (Ctrl+Shift+A)"
        @click="showAllTabs = !showAllTabs"
      >
        <n-icon :size="15" :component="iconComponent('chevronDown')" />
      </button>
    </n-dropdown>

    <button class="tab-add" title="新建标签页 (Ctrl+T)" @click="newTab">
      <n-icon :size="15" :component="iconComponent('add')" />
    </button>
    <button class="tab-add" title="新建窗口 (Ctrl+N)" @click="fs.openNewWindow()">
      <n-icon :size="15" :component="iconComponent('newWindow')" />
    </button>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import { NDropdown, NIcon } from 'naive-ui';
import { emitTo } from '@tauri-apps/api/event';
import { cursorPosition, getAllWindows, getCurrentWindow } from '@tauri-apps/api/window';
import type { TabState } from '../stores/fs';
import { usePaneFs } from '../stores/pane';
import { TRASH_PATH } from '../utils/path';
import { iconComponent, icon } from '../icons';
import { useUiStore } from '../stores/ui';

const fs = usePaneFs();
const ui = useUiStore();
const scrollRef = ref<HTMLElement | null>(null);
const showAllTabs = ref(false);
const dragOutId = ref<string | null>(null);
const dragTabId = ref<string | null>(null);
const dragIndicator = ref<{ left: string; top: string; height: string } | null>(null);

const tabListOptions = computed(() =>
  fs.tabs.map((tab) => ({
    label: `${tab.id === fs.activeTabId ? '✓ ' : ''}${tab.title}`,
    key: tab.id,
  }))
);

function onSelectTab(key: string | number) {
  showAllTabs.value = false;
  fs.switchTab(String(key));
}

watch(
  () => ui.tabListTick,
  (tick) => {
    if (tick > 0) showAllTabs.value = true;
  }
);

watch(
  () => fs.activeTabId,
  async () => {
    await nextTick();
    const el = scrollRef.value?.querySelector('.tab-item.active') as HTMLElement | null;
    el?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
);

function newTab() {
  fs.newTab(fs.activeTab?.path);
}

function onWheel(e: WheelEvent) {
  const el = (e.currentTarget as HTMLElement) || null;
  if (el) el.scrollLeft += e.deltaY;
}

function onTabPointerDown(e: PointerEvent, tab: TabState) {
  if (e.button !== 0) return;
  const targetEl = e.target as HTMLElement | null;
  if (targetEl?.closest('.tab-close')) return;
  fs.switchTab(tab.id);
  const el = e.currentTarget as HTMLElement;
  try {
    el.setPointerCapture(e.pointerId);
  } catch {
    // ignore
  }
  const startX = e.clientX;
  const startY = e.clientY;
  let dragging = false;
  let targetIndex = -1;
  let outOfBar = false;

  const cleanup = () => {
    window.removeEventListener('pointermove', onMove);
    window.removeEventListener('pointerup', onUp);
    window.removeEventListener('pointercancel', onCancel);
    try {
      el.releasePointerCapture(e.pointerId);
    } catch {
      // ignore
    }
    dragTabId.value = null;
    dragOutId.value = null;
    dragIndicator.value = null;
  };

  const onMove = (ev: PointerEvent) => {
    if (!dragging) {
      if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 7) return;
      dragging = true;
      dragTabId.value = tab.id;
    }
    const strip = scrollRef.value;
    const stripRect = strip?.getBoundingClientRect();
    const outsideWindow =
      ev.clientX < 0 ||
      ev.clientY < 0 ||
      ev.clientX > window.innerWidth ||
      ev.clientY > window.innerHeight;
    const outsideStrip =
      !stripRect ||
      ev.clientX < stripRect.left - 4 ||
      ev.clientX > stripRect.right + 4 ||
      ev.clientY < stripRect.top - 4 ||
      ev.clientY > stripRect.bottom + 28;
    if (outsideWindow || outsideStrip) {
      outOfBar = true;
      targetIndex = -1;
      dragOutId.value = tab.id;
      dragIndicator.value = null;
      return;
    }
    outOfBar = false;
    dragOutId.value = null;
    const items = Array.from(
      strip?.querySelectorAll<HTMLElement>('.tab-item') || []
    );
    let idx = items.length;
    let lineX = stripRect.right;
    for (let i = 0; i < items.length; i++) {
      const r = items[i].getBoundingClientRect();
      if (ev.clientX < r.left + r.width / 2) {
        idx = i;
        lineX = r.left;
        break;
      }
    }
    targetIndex = idx;
    dragIndicator.value = {
      left: `${Math.round(lineX)}px`,
      top: `${Math.round(stripRect.top + 4)}px`,
      height: `${Math.round(Math.max(12, stripRect.height - 8))}px`,
    };
  };

  const onUp = async () => {
    const wasDragging = dragging;
    const out = outOfBar;
    const idx = targetIndex;
    cleanup();
    if (!wasDragging) return;
    if (out) {
      // 优先合并到光标所在的其他 WinFile 窗口；否则拆分为新窗口
      let merged = false;
      try {
        if ('__TAURI_INTERNALS__' in window) {
          const cp = await cursorPosition();
          const current = getCurrentWindow();
          const wins = await getAllWindows();
          for (const w of wins) {
            if (w.label === current.label) continue;
            try {
              const pos = await w.outerPosition();
              const size = await w.outerSize();
              const scale = await w.scaleFactor();
              // outerPosition / outerSize 与 cursorPosition 均为物理像素
              void scale;
              if (
                cp.x >= pos.x &&
                cp.x <= pos.x + size.width &&
                cp.y >= pos.y &&
                cp.y <= pos.y + size.height
              ) {
                await emitTo(w.label, 'tab-merge', {
                  path: tab.path,
                  pinned: tab.pinned,
                });
                await w.setFocus().catch(() => {});
                merged = true;
                break;
              }
            } catch {
              // ignore window geometry failures
            }
          }
        }
      } catch {
        // 非 Tauri 环境或获取光标失败时回退为新窗口
      }
      if (!merged) {
        fs.openNewWindow(tab.path);
      }
      fs.closeTab(tab.id, true);
    } else if (idx >= 0) {
      fs.moveTab(tab.id, idx);
    }
  };

  const onCancel = () => cleanup();

  window.addEventListener('pointermove', onMove);
  window.addEventListener('pointerup', onUp);
  window.addEventListener('pointercancel', onCancel);
}

function openTabMenu(e: MouseEvent, tab: TabState) {
  const options = [
    { label: '新建标签页', key: 'new', icon: () => icon('add') },
    { label: '复制标签页', key: 'dup', icon: () => icon('copy') },
    { label: tab.pinned ? '取消固定标签页' : '固定标签页', key: 'pin', icon: () => icon('pin') },
    { label: '移动到新窗口', key: 'moveWindow', icon: () => icon('newWindow') },
    { type: 'divider', key: 'd1' },
    { label: '刷新', key: 'refresh', icon: () => icon('refresh') },
    { type: 'divider', key: 'd2' },
    { label: '重新打开关闭的标签页', key: 'reopen', icon: () => icon('refresh') },
    { type: 'divider', key: 'd3' },
    { label: '关闭标签页', key: 'close', disabled: tab.pinned },
    { label: '关闭其他标签页', key: 'closeOthers' },
    { label: '关闭左侧标签页', key: 'closeLeft' },
    { label: '关闭右侧标签页', key: 'closeRight' },
    { label: '关闭所有标签页', key: 'closeAll' },
  ];
  ui.openContextMenu(e, options, (key) => {
    switch (key) {
      case 'new':
        fs.newTab(tab.path);
        break;
      case 'dup':
        fs.duplicateTab(tab.id);
        break;
      case 'pin':
        fs.togglePinTab(tab.id);
        break;
      case 'moveWindow':
        fs.openNewWindow(tab.path);
        fs.closeTab(tab.id, true);
        break;
      case 'reopen':
        fs.reopenClosedTab();
        break;
      case 'refresh':
        fs.switchTab(tab.id);
        fs.refresh();
        break;
      case 'close':
        fs.closeTab(tab.id);
        break;
      case 'closeOthers':
        fs.switchTab(tab.id);
        fs.closeOtherTabs(tab.id);
        break;
      case 'closeLeft':
        fs.switchTab(tab.id);
        fs.closeTabsLeft(tab.id);
        break;
      case 'closeRight':
        fs.switchTab(tab.id);
        fs.closeTabsRight(tab.id);
        break;
      case 'closeAll':
        fs.closeAllTabs();
        break;
    }
  });
}
</script>
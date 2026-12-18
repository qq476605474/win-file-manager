<template>
  <div class="tab-bar">
    <div ref="scrollRef" class="tab-scroll" @wheel.prevent="onWheel">
      <div
        v-for="tab in fs.tabs"
        :key="tab.id"
        class="tab-item"
        :class="{ active: tab.id === fs.activeTabId }"
        :data-tab-id="tab.id"
        :data-drop-path="tab.path === TRASH_PATH ? undefined : tab.path"
        @mousedown.left="fs.switchTab(tab.id)"
        @dblclick="fs.duplicateTab(tab.id)"
        @auxclick.middle.prevent="fs.closeTab(tab.id)"
        @contextmenu.prevent.stop="openTabMenu($event, tab)"
      >
        <n-icon
          :size="15"
          :component="tab.path === TRASH_PATH ? iconComponent('trash') : iconComponent('folder')"
          class="tab-ico"
        />
        <span class="tab-title">{{ tab.title }}</span>
        <button class="tab-close" title="关闭标签页" @click.stop="fs.closeTab(tab.id)" @mousedown.stop>
          <n-icon :size="12" :component="iconComponent('dismiss')" />
        </button>
      </div>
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
import type { TabState } from '../stores/fs';
import { usePaneFs } from '../stores/pane';
import { TRASH_PATH } from '../utils/path';
import { iconComponent, icon } from '../icons';
import { useUiStore } from '../stores/ui';

const fs = usePaneFs();
const ui = useUiStore();
const scrollRef = ref<HTMLElement | null>(null);
const showAllTabs = ref(false);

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

function openTabMenu(e: MouseEvent, tab: TabState) {
  const options = [
    { label: '新建标签页', key: 'new', icon: () => icon('add') },
    { label: '复制标签页', key: 'dup', icon: () => icon('copy') },
    { type: 'divider', key: 'd1' },
    { label: '刷新', key: 'refresh', icon: () => icon('refresh') },
    { type: 'divider', key: 'd2' },
    { label: '关闭标签页', key: 'close' },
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
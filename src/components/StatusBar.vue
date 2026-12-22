<template>
  <div class="status-bar">
    <div class="status-left">
      <template v-if="isTrash">
        <span>回收站：{{ fs.trashEntries.length }} 项</span>
      </template>
      <template v-else>
        <span v-if="s.statusShowCount" @mousedown.prevent>{{ fs.displayRows.length }} 个项目</span>
        <template v-if="s.statusShowSelected && selectedPaths.length">
          <span v-if="s.statusShowCount" class="status-sep">|</span>
          <span @mousedown.prevent>已选中 {{ selectedPaths.length }} 项</span>
          <template v-if="s.statusShowSelectedName && singleSelectedName">
            <span class="status-sep">|</span>
            <span class="status-selected-name" :title="singleSelectedName" @mousedown.prevent>
              {{ singleSelectedName }}
            </span>
          </template>
          <template v-if="s.statusShowSize && selectedSize > 0">
            <span class="status-sep">|</span>
            <span @mousedown.prevent>大小 {{ formatSize(selectedSize, s.unit1024) }}</span>
          </template>
        </template>
        <template v-if="fs.activeTab?.searchActive">
          <span class="status-sep">|</span>
          <span>搜索结果</span>
        </template>
      </template>
    </div>
    <div class="status-right">
      <template v-if="s.statusShowCut && clipboardCutCount > 0">
        <span class="status-cut">剪切板中 {{ clipboardCutCount }} 项待移动</span>
        <span v-if="s.statusShowVolume && volume" class="status-sep">|</span>
      </template>
      <template v-if="s.statusShowVolume && volume">
        <span>
          {{ volume.name }}：可用 {{ formatSize(volume.available, s.unit1024) }} / 共
          {{ formatSize(volume.total, s.unit1024) }}
        </span>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useActiveFs } from '../stores/pane';
import { useSettingsStore } from '../stores/settings';
import { formatSize } from '../utils/format';
import { TRASH_PATH, basename } from '../utils/path';

const fs = useActiveFs();
const settingsStore = useSettingsStore();
const s = computed(() => settingsStore.settings);

const isTrash = computed(() => fs.activeTab?.path === TRASH_PATH);
const selectedPaths = computed(() => fs.activeTab?.selected ?? []);

const selectedSize = computed(() => {
  const set = new Set(selectedPaths.value);
  let total = 0;
  for (const row of fs.displayRows) {
    if (set.has(row.path) && !row.isDir) total += row.size;
  }
  return total;
});

const singleSelectedName = computed(() => {
  if (isTrash.value || selectedPaths.value.length !== 1) return '';
  const p = selectedPaths.value[0];
  const row = fs.displayRows.find((r) => r.path === p);
  return row ? row.name : basename(p);
});

const clipboardCutCount = computed(() =>
  fs.clipboardInfo.cut ? fs.clipboardInfo.paths.length : 0
);

const volume = computed(() => {
  const p = fs.activeTab?.path || '';
  if (!p || p === TRASH_PATH) return null;
  const matches = fs.sidebar.volumes.filter(
    (v) => p === v.path || p.startsWith(v.path === '/' ? '/' : v.path + '/')
  );
  matches.sort((a, b) => b.path.length - a.path.length);
  return matches[0] || null;
});
</script>
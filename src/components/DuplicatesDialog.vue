<template>
  <n-modal
    :show="ui.duplicates.visible"
    preset="card"
    title="查找重复文件"
    style="width: 840px"
    @update:show="(v: boolean) => !v && close()"
  >
    <div class="dup-body">
      <div class="dup-toolbar">
        <span class="dup-root" :title="ui.duplicates.root">扫描位置：{{ ui.duplicates.root }}</span>
        <div class="dup-spacer"></div>
        <n-button v-if="scanning" size="small" @click="cancelScan">取消扫描</n-button>
        <n-button v-else size="small" :loading="false" @click="startScan">重新扫描</n-button>
      </div>

      <div v-if="scanning" class="dup-progress">
        <n-progress type="line" :percentage="progressPercent ?? 0" :indeterminate="progressPercent == null" processing :height="6" :show-indicator="progressPercent != null" />
        <div class="dup-progress-text">
          <template v-if="phase === 'scan'">
            正在扫描文件… 已发现 {{ scanned }} 个文件
          </template>
          <template v-else>
            正在计算内容哈希… {{ hashed }}/{{ hashTotal }}
          </template>
          <span v-if="current" class="dup-current" :title="current"> {{ current }}</span>
        </div>
      </div>

      <template v-else>
        <div v-if="!groups.length" class="dup-empty">
          <n-empty size="small" description="没有发现重复文件" />
        </div>
        <template v-else>
          <div class="dup-summary">
            共发现 <strong>{{ groups.length }}</strong> 组重复文件，可释放约
            <strong>{{ formatSize(totalWasted, settingsStore.settings.unit1024) }}</strong>
            （默认每组保留第一个，勾选其余项后可删除）
          </div>
          <div class="dup-list">
            <div v-for="(g, gi) in groups" :key="g.hash + gi" class="dup-group">
              <div class="dup-group-head">
                <span class="dup-group-title">第 {{ gi + 1 }} 组</span>
                <span class="dup-group-meta">
                  {{ g.files.length }} 个文件 · 每个 {{ formatSize(g.size, settingsStore.settings.unit1024) }} ·
                  哈希 {{ g.hash.slice(0, 12) }}…
                </span>
              </div>
              <div v-for="file in g.files" :key="file" class="dup-file-row">
                <n-checkbox
                  :checked="checked.has(file)"
                  @update:checked="(v: boolean) => toggle(file, v)"
                />
                <span class="dup-file-name" :title="file">{{ basename(file) }}</span>
                <span class="dup-file-path" :title="file">{{ file }}</span>
                <n-button size="tiny" quaternary @click="fs.revealInFinder(file)">显示</n-button>
              </div>
            </div>
          </div>
        </template>
      </template>
    </div>
    <template #footer>
      <div class="modal-footer dup-footer">
        <span class="dup-selected-count">已勾选 {{ checked.size }} 项</span>
        <div class="dup-footer-right">
          <n-button @click="close()">关闭</n-button>
          <n-button
            type="error"
            :disabled="scanning || !checked.size"
            @click="deleteChecked"
          >
            移到回收站（{{ checked.size }}）
          </n-button>
        </div>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import { listen } from '@tauri-apps/api/event';
import { NButton, NCheckbox, NEmpty, NModal, NProgress } from 'naive-ui';
import type { DupDone, DupGroup, DupProgress } from '../types';
import { api, extractError } from '../services/api';
import { dialog, message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { useActiveFs } from '../stores/pane';
import { useSettingsStore } from '../stores/settings';
import { formatSize } from '../utils/format';
import { basename } from '../utils/path';

const ui = useUiStore();
const fs = useActiveFs();
const settingsStore = useSettingsStore();

const scanning = ref(false);
const phase = ref<'scan' | 'hash'>('scan');
const scanned = ref(0);
const hashed = ref(0);
const hashTotal = ref(0);
const current = ref('');
const groups = ref<DupGroup[]>([]);
const totalWasted = ref(0);
const checked = reactive(new Set<string>());
const checkedSize = computed(() => checked.size);
let activeId = '';
let unlistenProgress: (() => void) | null = null;
let unlistenDone: (() => void) | null = null;

const progressPercent = computed(() => {
  if (phase.value !== 'hash' || hashTotal.value <= 0) return null;
  return Math.min(100, Math.round((hashed.value / hashTotal.value) * 100));
});

function toggle(path: string, v: boolean) {
  if (v) checked.add(path);
  else checked.delete(path);
}

async function startScan() {
  scanning.value = true;
  phase.value = 'scan';
  scanned.value = 0;
  hashed.value = 0;
  hashTotal.value = 0;
  current.value = '';
  groups.value = [];
  totalWasted.value = 0;
  checked.clear();
  try {
    activeId = await api.dupStart(ui.duplicates.root);
  } catch (e) {
    scanning.value = false;
    message.error(extractError(e));
  }
}

async function cancelScan() {
  if (!activeId) return;
  try {
    await api.dupCancel(activeId);
  } catch {
    // ignore
  }
}

function close() {
  if (scanning.value) {
    cancelScan();
  }
  ui.closeDuplicates();
}

function deleteChecked() {
  const paths = Array.from(checked);
  if (!paths.length) return;
  dialog.warning({
    title: '移到回收站',
    content: `确定将勾选的 ${paths.length} 个重复文件移到回收站吗？`,
    positiveText: '移到回收站',
    negativeText: '取消',
    onPositiveClick: async () => {
      try {
        await api.trashDelete(paths);
      } catch (e) {
        message.error(extractError(e));
        return;
      }
      const removed = new Set(paths);
      groups.value = groups.value
        .map((g) => ({ ...g, files: g.files.filter((f) => !removed.has(f)) }))
        .filter((g) => g.files.length > 1);
      totalWasted.value = groups.value.reduce(
        (sum, g) => sum + g.size * (g.files.length - 1),
        0
      );
      checked.clear();
      message.success(`已将 ${paths.length} 个文件移到回收站`);
      fs.refresh();
    },
  });
}

watch(
  () => ui.duplicates.visible,
  (v) => {
    if (v) startScan();
  }
);

onMounted(async () => {
  try {
    unlistenProgress = await listen<DupProgress>('dup-progress', (ev) => {
      const p = ev.payload;
      if (!activeId || p.id !== activeId) return;
      phase.value = p.phase === 'hash' ? 'hash' : 'scan';
      scanned.value = p.scanned;
      hashed.value = p.hashed;
      hashTotal.value = p.total;
      current.value = p.current;
    });
    unlistenDone = await listen<DupDone>('dup-done', (ev) => {
      const p = ev.payload;
      if (!activeId || p.id !== activeId) return;
      scanning.value = false;
      groups.value = p.groups;
      totalWasted.value = p.totalWasted;
      if (p.cancelled) {
        message.info('已取消扫描');
        return;
      }
      // 默认每组保留第一个，勾选其余
      checked.clear();
      for (const g of p.groups) {
        for (let i = 1; i < g.files.length; i++) checked.add(g.files[i]);
      }
    });
  } catch {
    // ignore
  }
});

onBeforeUnmount(() => {
  unlistenProgress?.();
  unlistenDone?.();
});
</script>
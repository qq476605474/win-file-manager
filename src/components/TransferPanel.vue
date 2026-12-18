<template>
  <div v-if="visibleTasks.length" class="transfer-panel">
    <n-card
      v-for="t in visibleTasks"
      :key="t.taskId"
      size="small"
      class="transfer-card"
      :bordered="true"
      embedded
    >
      <div class="transfer-head">
        <n-icon :size="16" :component="iconComponent(t.op === 'copy' ? 'copy' : 'open')" />
        <span class="transfer-title">
          {{ t.status === 'done' ? '已完成' : t.status === 'cancelled' ? '已取消' : t.status === 'error' ? '出错' : t.op === 'copy' ? '正在复制' : '正在移动' }}
          · {{ t.doneItems }}/{{ t.total }} 项
        </span>
        <span class="transfer-status" :class="'st-' + t.status">{{ statusText(t.status) }}</span>
      </div>
      <n-progress
        type="line"
        :percentage="percent(t)"
        :status="t.status === 'error' ? 'error' : t.status === 'done' ? 'success' : 'default'"
        :height="6"
        :show-indicator="false"
      />
      <div v-if="t.total <= 1" class="transfer-current" :title="t.currentName">
        {{ t.currentName || basename(t.dest) }}
      </div>
      <div class="transfer-meta">
        <span v-if="t.bytesTotal > 0">
          {{ formatSize(t.bytesDone, unit1024) }} / {{ formatSize(t.bytesTotal, unit1024) }}
        </span>
        <span v-if="t.status === 'running' && t.speed > 0">{{ formatSpeed(t.speed, unit1024) }}</span>
        <span v-if="t.error" class="transfer-error" :title="t.error">{{ t.error }}</span>
      </div>
      <div class="transfer-actions">
        <template v-if="t.status === 'running' || t.status === 'paused'">
          <n-button size="tiny" @click="transfer.pause(t.taskId, t.status === 'running')">
            {{ t.status === 'running' ? '暂停' : '继续' }}
          </n-button>
          <n-button size="tiny" @click="transfer.cancel(t.taskId)">取消</n-button>
        </template>
        <n-button v-else size="tiny" @click="transfer.dismiss(t.taskId)">关闭</n-button>
      </div>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { NButton, NCard, NIcon, NProgress } from 'naive-ui';
import { useTransferStore } from '../stores/transfer';
import { useSettingsStore } from '../stores/settings';
import { iconComponent } from '../icons';
import { formatSize, formatSpeed } from '../utils/format';
import { basename } from '../utils/path';

const transfer = useTransferStore();
const settingsStore = useSettingsStore();
const unit1024 = computed(() => settingsStore.settings.unit1024);

const visibleTasks = computed(() => transfer.tasks.slice(0, 4));

function percent(t: { bytesDone: number; bytesTotal: number; doneItems: number; total: number; status: string }): number {
  if (t.status === 'done') return 100;
  if (t.bytesTotal > 0) return Math.min(100, Math.round((t.bytesDone / t.bytesTotal) * 100));
  if (t.total > 0) return Math.min(100, Math.round((t.doneItems / t.total) * 100));
  return 0;
}

function statusText(status: string): string {
  switch (status) {
    case 'running':
      return '进行中';
    case 'paused':
      return '已暂停';
    case 'done':
      return '完成';
    case 'cancelled':
      return '已取消';
    case 'error':
      return '失败';
    default:
      return '';
  }
}
</script>
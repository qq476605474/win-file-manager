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
        <n-icon :size="16" :component="iconComponent(t.kind === 'remote' ? 'network' : t.op === 'copy' ? 'copy' : 'open')" />
        <span class="transfer-title">
          <span>{{ titleText(t) }}</span> · {{ t.doneItems }}/{{ t.total }} 项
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
      <div
        v-if="t.total <= 1 || t.kind === 'remote'"
        class="transfer-current"
        :title="t.currentName || t.dest"
      >
        <template v-if="t.kind === 'remote' && t.connectionName">
          {{ t.connectionName }} · {{ t.currentName || basename(t.dest) }}
        </template>
        <template v-else>{{ t.currentName || basename(t.dest) }}</template>
      </div>
      <div class="transfer-meta">
        <span v-if="t.bytesTotal > 0">
          {{ formatSize(t.bytesDone, unit1024) }} / {{ formatSize(t.bytesTotal, unit1024) }}
        </span>
        <span v-if="t.status === 'running' && t.speed > 0">
          {{ formatSpeed(t.speed, unit1024) }}
        </span>
        <span v-if="etaText(t)">剩余 {{ etaText(t) }}</span>
        <span v-if="t.error" class="transfer-error" :title="t.error">{{ t.error }}</span>
      </div>
      <div v-if="t.failed && t.failed.length" class="transfer-failed">
        <div class="transfer-failed-head">
          <span>失败项（{{ t.failed.length }}）</span>
          <n-button
            v-if="t.failed.length > 1"
            size="tiny"
            quaternary
            @click="transfer.retryFailed(t.taskId)"
          >
            重试全部
          </n-button>
        </div>
        <div
          v-for="f in t.failed.slice(0, 5)"
          :key="f.source"
          class="transfer-failed-row"
        >
          <span class="transfer-failed-name" :title="f.error">{{ f.name }}</span>
          <n-button size="tiny" @click="transfer.retryFailed(t.taskId, [f.source])">
            重试
          </n-button>
        </div>
        <div v-if="t.failed.length > 5" class="transfer-failed-more">
          还有 {{ t.failed.length - 5 }} 项失败…
        </div>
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
import type { TransferProgress } from '../types';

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

function titleText(t: TransferProgress): string {
  if (t.status === 'done') return '已完成';
  if (t.status === 'cancelled') return '已取消';
  if (t.status === 'error') return '出错';
  if (t.status === 'paused') return t.kind === 'remote' ? (t.op === 'upload' ? '上传已暂停' : '下载已暂停') : '已暂停';
  if (t.kind === 'remote') return t.op === 'upload' ? '正在上传' : '正在下载';
  return t.op === 'copy' ? '正在复制' : '正在移动';
}

function etaText(t: TransferProgress): string {
  if (t.status !== 'running' || !t.speed || t.speed <= 0 || t.bytesTotal <= t.bytesDone) return '';
  const secs = Math.max(1, Math.ceil((t.bytesTotal - t.bytesDone) / t.speed));
  const two = (n: number) => String(n).padStart(2, '0');
  if (secs < 60) return `0:${two(secs)}`;
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  if (m >= 60) {
    const h = Math.floor(m / 60);
    return `${h}:${two(m % 60)}:${two(s)}`;
  }
  return `${m}:${two(s)}`;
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
<template>
  <n-modal
    :show="updater.promptVisible.value"
    preset="card"
    :title="`发现新版本 v${updater.available.value?.version ?? ''}`"
    style="width: 600px"
    :mask-closable="false"
    :closable="false"
  >
    <div class="update-body">
      <div v-if="updater.available.value" class="update-summary">
        当前版本 <strong>v{{ updater.available.value.currentVersion }}</strong>，最新版本
        <strong>v{{ updater.available.value.version }}</strong>。
        <span v-if="updater.available.value.date" class="update-date">
          发布于 {{ updater.available.value.date.slice(0, 10) }}
        </span>
      </div>

      <div v-if="notes" class="update-notes">{{ notes }}</div>

      <div v-if="phase === 'downloading' || phase === 'installing'" class="update-progress">
        <n-progress
          type="line"
          :percentage="updater.progressPercent.value ?? 0"
          :indeterminate="updater.progressPercent.value == null"
          :show-indicator="updater.progressPercent.value != null"
          processing
        />
        <div class="update-note">
          {{ phase === 'installing' ? '正在安装更新…' : '正在下载更新…' }}
          <span v-if="phase === 'downloading'"> {{ downloadText }}</span>
        </div>
      </div>

      <n-alert v-if="phase === 'ready' && !updater.error.value" type="success" :bordered="true">
        更新已下载并安装，应用即将自动重启。
      </n-alert>

      <n-alert v-if="updater.error.value" type="error" :bordered="true">
        {{ updater.error.value }}
      </n-alert>
    </div>

    <template #footer>
      <div class="modal-footer update-footer">
        <template v-if="phase === 'downloading' || phase === 'installing'">
          <span class="update-note">下载期间请不要关闭应用。</span>
        </template>
        <template v-else-if="phase === 'ready'">
          <span class="update-note">如果没有自动重启，可以点右侧按钮。</span>
          <n-button type="primary" @click="updater.restart()">立即重启</n-button>
        </template>
        <template v-else>
          <n-button @click="updater.later()">稍后更新</n-button>
          <div class="update-footer-right">
            <n-button quaternary @click="updater.ignore()">忽略当前版本</n-button>
            <n-button type="primary" @click="updater.install()">
              {{ phase === 'error' ? '重试更新' : '立即更新' }}
            </n-button>
          </div>
        </template>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { NAlert, NButton, NModal, NProgress } from 'naive-ui';
import { useUpdater } from '../lib/updater';

const updater = useUpdater();
const phase = updater.phase;

const notes = computed(() => {
  const body = updater.available.value?.body?.trim();
  if (!body) return '';
  return body
    .replace(/\r\n?/g, '\n')
    .replace(/^#{1,6}\s*/gm, '')
    .replace(/\*\*(.+?)\*\*/g, '$1')
    .replace(/^[-*]\s+/gm, '· ')
    .trim();
});

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

const downloadText = computed(() => {
  const done = formatBytes(updater.downloadedBytes.value);
  const total = updater.totalBytes.value;
  return total ? `${done} / ${formatBytes(total)}` : done;
});
</script>
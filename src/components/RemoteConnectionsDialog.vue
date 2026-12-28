<template>
  <n-modal
    :show="remoteStore.dialogVisible"
    preset="card"
    title="远程连接"
    style="width: 700px"
    @update:show="(v: boolean) => !v && remoteStore.closeDialog()"
  >
    <div class="remote-dialog">
      <div class="remote-list">
        <div class="remote-list-head">
          <span>已保存的连接</span>
          <n-button size="small" type="primary" @click="remoteStore.openEditor('new')">
            新建连接
          </n-button>
        </div>
        <div v-if="!remoteStore.connections.length" class="remote-empty">
          还没有远程连接，点击“新建连接”添加 SFTP / FTP / SMB / Rsync 远程目录。
        </div>
        <div
          v-for="c in remoteStore.connections"
          :key="c.id"
          class="remote-item"
        >
          <div class="remote-item-main">
            <div class="remote-item-name">
              <span
                class="remote-status-dot"
                :class="remoteStore.statusOf(c.id).status"
                :title="remoteStatusTitle(c.id)"
              ></span>
              {{ c.name }}
            </div>
            <div class="remote-item-sub">
              <n-tag size="tiny" :bordered="false">{{ c.protocol.toUpperCase() }}</n-tag>
              <span>{{ c.username }}@{{ c.host }}{{ c.share ? '/' + c.share : '' }}</span>
              <span v-if="c.proxyType && c.proxyType !== 'none'" class="remote-proxy-badge">
                代理 {{ c.proxyType.toUpperCase() }}
              </span>
            </div>
          </div>
          <div class="remote-item-actions">
            <n-button size="tiny" @click="connect(c)">连接</n-button>
            <n-button size="tiny" :loading="testingId === c.id" @click="testConnection(c)">
              测试
            </n-button>
            <n-button size="tiny" @click="remoteStore.openEditor('edit', c)">编辑</n-button>
            <n-button size="tiny" :loading="duplicatingId === c.id" @click="duplicateConnection(c)">
              复制连接
            </n-button>
            <n-button size="tiny" type="error" ghost @click="removeConnection(c)">删除</n-button>
          </div>
        </div>
        <div v-if="testMessage" class="remote-test-message" :class="{ error: testError }">
          {{ testMessage }}
        </div>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="remoteStore.closeDialog()">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';
import { NButton, NModal, NTag } from 'naive-ui';
import { useRemoteStore } from '../stores/remote';
import { useActiveFs } from '../stores/pane';
import { extractError } from '../services/api';
import { dialog, message } from '../services/feedback';
import { remoteRootPath } from '../utils/remote';
import type { RemoteConnection } from '../types';

const remoteStore = useRemoteStore();

function remoteStatusTitle(id: string): string {
  const st = remoteStore.statusOf(id);
  if (st.status === 'online') {
    return st.latencyMs > 0 ? `在线 · ${st.latencyMs} ms` : '在线';
  }
  if (st.status === 'offline') return st.lastError ? `离线：${st.lastError}` : '离线';
  if (st.status === 'checking') return '连接中…';
  return '未检测';
}
const fs = useActiveFs();
const testingId = ref<string | null>(null);
const duplicatingId = ref<string | null>(null);
const testMessage = ref('');
const testError = ref(false);

watch(
  () => remoteStore.dialogVisible,
  (v) => {
    if (v) {
      void remoteStore.load();
      testMessage.value = '';
    }
  }
);

async function testConnection(c: RemoteConnection) {
  testingId.value = c.id;
  testMessage.value = '';
  testError.value = false;
  try {
    const result = await remoteStore.test(c.id);
    testMessage.value = `连接成功：${c.name}（${result}）`;
  } catch (e) {
    testMessage.value = `连接失败：${extractError(e)}`;
    testError.value = true;
  } finally {
    testingId.value = null;
  }
}

async function duplicateConnection(c: RemoteConnection) {
  duplicatingId.value = c.id;
  try {
    await remoteStore.duplicate(c.id);
    message.success(`已复制连接「${c.name}」`);
  } catch (e) {
    message.error(extractError(e));
  } finally {
    duplicatingId.value = null;
  }
}

function removeConnection(c: RemoteConnection) {
  dialog.warning({
    title: '删除远程连接',
    content: `确定删除远程连接“${c.name}”吗？不会删除服务器上的文件。`,
    positiveText: '删除',
    negativeText: '取消',
    onPositiveClick: async () => {
      try {
        await remoteStore.remove(c.id);
        message.success('已删除连接');
      } catch (e) {
        message.error(extractError(e));
      }
    },
  });
}

function connect(c: RemoteConnection) {
  remoteStore.closeDialog();
  fs.navigate(remoteRootPath(c.id));
}
</script>

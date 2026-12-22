<template>
  <n-modal
    :show="ui.shareDialog.visible"
    preset="card"
    title="共享"
    style="width: 460px"
    @update:show="(v: boolean) => !v && ui.closeShare()"
  >
    <div class="share-body">
      <div class="share-target">
        将选中的 {{ ui.shareDialog.paths.length }} 个项目共享到：
      </div>
      <div v-if="loading" class="preview-status"><n-spin size="small" /> 正在读取分享服务…</div>
      <div v-else-if="error" class="preview-status">{{ error }}</div>
      <div v-else-if="!services.length" class="preview-status">
        当前系统没有可用的分享服务
      </div>
      <div v-else class="share-list">
        <button
          v-for="(svc, i) in services"
          :key="svc + i"
          class="share-item"
          @click="runShare(i)"
        >
          <n-icon :size="18" :component="iconComponent('share')" />
          <span>{{ svc }}</span>
        </button>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="ui.closeShare()">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue';
import { NButton, NIcon, NModal, NSpin } from 'naive-ui';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { iconComponent } from '../icons';

const ui = useUiStore();
const services = ref<string[]>([]);
const loading = ref(false);
const error = ref('');

watch(
  () => ui.shareDialog.visible,
  async (v) => {
    if (!v) return;
    services.value = [];
    error.value = '';
    loading.value = true;
    try {
      services.value = await api.listShareServices(ui.shareDialog.paths);
    } catch (e) {
      error.value = extractError(e);
    } finally {
      loading.value = false;
    }
  }
);

async function runShare(index: number) {
  try {
    await api.shareWithService(ui.shareDialog.paths, index);
    ui.closeShare();
  } catch (e) {
    message.error(extractError(e));
  }
}
</script>

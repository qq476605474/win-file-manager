<template>
  <n-modal
    :show="ui.compressDialog.visible"
    preset="card"
    title="压缩"
    style="width: 680px; max-width: calc(100vw - 32px)"
    @update:show="(v: boolean) => !v && ui.closeCompress()"
  >
    <div class="compress-body">
      <div class="compress-row compress-row-format">
        <label>压缩格式</label>
        <n-radio-group v-model:value="format" size="small" class="compress-format-group">
          <n-radio-button value="zip">ZIP（兼容性好）</n-radio-button>
          <n-radio-button value="7z">7Z（压缩率更高，需 7zz）</n-radio-button>
          <n-radio-button value="tar.gz">TAR.GZ（Linux 常用）</n-radio-button>
        </n-radio-group>
      </div>
      <div class="compress-row">
        <label>文件名</label>
        <n-input v-model:value="name" size="small" :placeholder="defaultName" clearable />
      </div>
      <div class="compress-row">
        <label>密码</label>
        <n-input
          v-model:value="password"
          type="password"
          show-password-on="click"
          size="small"
          placeholder="可选，留空表示不加密"
          clearable
        />
      </div>
      <div class="compress-row">
        <label>分卷大小</label>
        <n-select v-model:value="splitMb" size="small" class="compress-select" :options="splitOptions" />
      </div>
      <div class="compress-note">
        将压缩 {{ paths.length }} 个项目到当前文件夹。
        <template v-if="format === '7z' || splitMb > 0">
          7Z 与分卷压缩需要本机安装 7-Zip（7zz）。
        </template>
        <template v-if="format === 'zip' && password">
          ZIP 使用 AES-256 加密。
        </template>
        <template v-if="format === 'tar.gz'">
          TAR.GZ 不支持密码与分卷。
        </template>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="ui.closeCompress()">取消</n-button>
        <n-button type="primary" :loading="running" @click="startCompress">开始压缩</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { NButton, NInput, NModal, NRadioButton, NRadioGroup, NSelect } from 'naive-ui';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { useActiveFs } from '../stores/pane';
import { basename } from '../utils/path';

const ui = useUiStore();
const fs = useActiveFs();

const format = ref<'zip' | '7z' | 'tar.gz'>('zip');
const name = ref('');
const password = ref('');
const splitMb = ref(0);
const running = ref(false);

const paths = computed(() => ui.compressDialog.paths);

const defaultName = computed(() => {
  if (paths.value.length === 1) {
    const b = basename(paths.value[0]);
    const idx = b.lastIndexOf('.');
    return idx > 0 ? b.slice(0, idx) : b;
  }
  return '压缩文件';
});

const splitOptions = [
  { label: '不分卷', value: 0 },
  { label: '10 MB', value: 10 },
  { label: '50 MB', value: 50 },
  { label: '100 MB', value: 100 },
  { label: '500 MB', value: 500 },
  { label: '1024 MB', value: 1024 },
];

watch(
  () => ui.compressDialog.visible,
  (v) => {
    if (v) {
      format.value = 'zip';
      name.value = '';
      password.value = '';
      splitMb.value = 0;
    }
  }
);

async function startCompress() {
  const tab = fs.activeTab;
  const destDir = tab?.path && tab.path !== 'trash://' ? tab.path : fs.home;
  if (!destDir) return;
  running.value = true;
  try {
    const out = await api.archiveCompressAdvanced([...paths.value], destDir, {
      format: format.value,
      password: password.value || undefined,
      splitMb: splitMb.value,
      name: name.value.trim() || undefined,
    });
    message.success(`已创建 ${basename(out)}`);
    ui.closeCompress();
    await fs.refresh();
  } catch (e) {
    message.error(extractError(e));
  } finally {
    running.value = false;
  }
}
</script>
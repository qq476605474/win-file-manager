<template>
  <n-modal
    :show="ui.permissionVisible"
    preset="card"
    title="需要文件访问权限"
    style="width: 520px"
    @update:show="(v: boolean) => (ui.permissionVisible = v)"
  >
    <div class="perm-content">
      <p>访问该位置被系统拒绝。若要浏览桌面、文稿、下载、邮件等受保护目录，请为本应用开启“完全磁盘访问权限”：</p>
      <ol>
        <li>点击下方“打开系统设置”；</li>
        <li>在“隐私与安全性 → 完全磁盘访问权限”中打开本应用开关；</li>
        <li>如系统提示，重新启动本应用后生效。</li>
      </ol>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="ui.permissionVisible = false">稍后再说</n-button>
        <n-button type="primary" @click="openSettings">打开系统设置</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { NButton, NModal } from 'naive-ui';
import { api } from '../services/api';
import { useUiStore } from '../stores/ui';

const ui = useUiStore();

async function openSettings() {
  try {
    await api.openFullDiskAccessSettings();
  } catch {
    // ignore
  }
}
</script>
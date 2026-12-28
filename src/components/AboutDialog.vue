<template>
  <n-modal
    :show="ui.aboutVisible"
    preset="card"
    title="关于软件"
    style="width: 580px"
    @update:show="(v: boolean) => (ui.aboutVisible = v)"
  >
    <div class="about-body">
      <div class="about-title-row">
        <span class="about-title">WinFile</span>
        <n-tag size="small" :bordered="false">v{{ version }}</n-tag>
      </div>
      <div class="about-desc">
        {{ aboutDescription }}
      </div>

      <section class="about-section">
        <h3>主要功能</h3>
        <ul class="about-list">
          <li>多标签页 / 多窗口 / 会话恢复 / 双栏多窗格</li>
          <li>Windows 风格选择、快捷键与右键菜单，支持自定义快捷键</li>
          <li>复制、移动、冲突处理、后台进度、回收站与撤销重做</li>
          <li>右侧预览窗格：图片、文本、Markdown、PDF、音视频</li>
          <li>压缩包：zip / tar / tar.gz / gz / 7z / rar / 分卷，支持加密与 ZIP 增删条目</li>
          <li>{{ aboutFeatures }}</li>
        </ul>
      </section>

      <section class="about-section">
        <h3>说明</h3>
        <div class="about-desc">
          本应用为本地工具，不收集任何个人数据。
        </div>
      </section>

      <section class="about-section">
        <h3>软件更新</h3>
        <div class="settings-update about-update">
          <div class="settings-update-row">
            <n-button
              size="small"
              :loading="updater.checking.value"
              :disabled="updater.busy.value"
              @click="onCheckUpdate"
            >
              检查更新
            </n-button>
            <span class="settings-update-status">{{ updateStatusText }}</span>
          </div>
          <n-progress
            v-if="updater.phase.value === 'downloading' || updater.phase.value === 'installing'"
            type="line"
            :percentage="updater.progressPercent.value ?? 0"
            :indeterminate="updater.progressPercent.value == null"
            :show-indicator="updater.progressPercent.value != null"
            processing
          />
          <div
            v-if="updater.phase.value === 'available' && updater.available.value"
            class="settings-update-row"
          >
            <n-button type="primary" size="small" @click="updater.install()">
              下载并安装 v{{ updater.available.value.version }}
            </n-button>
            <span class="settings-update-status">发现新版本</span>
          </div>
          <div v-if="updater.phase.value === 'ready'" class="settings-update-row">
            <n-button type="primary" size="small" @click="updater.restart()">立即重启</n-button>
            <span class="settings-update-status">更新已安装</span>
          </div>
          <n-alert
            v-if="
              updater.phase.value === 'error' &&
              updater.lastCheckManual.value &&
              updater.error.value
            "
            type="error"
            :bordered="false"
            class="settings-update-error"
          >
            {{ updater.error.value }}
          </n-alert>
          <div class="about-desc about-update-note">
            启动时自动检查更新，发现新版本时提示（可在提示框中忽略该版本）。
          </div>
        </div>
      </section>

      <section class="about-section">
        <h3>作者</h3>
        <div class="about-desc">
          作者：<strong>qq476605474</strong><br />
          使用中遇到问题或有想要的功能，欢迎到 GitHub 提 issue；也欢迎来 B 站看看。
        </div>
        <div class="about-links">
          <n-button size="small" type="primary" secondary @click="open('https://github.com/qq476605474')">
            作者 GitHub
          </n-button>
          <n-button size="small" secondary @click="open('https://space.bilibili.com/29222259')">
            B 站主页
          </n-button>
        </div>
      </section>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button type="primary" @click="ui.aboutVisible = false">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { NAlert, NButton, NModal, NProgress, NTag } from 'naive-ui';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { useUpdater } from '../lib/updater';
import { isMacPlatform } from '../utils/platform';

const ui = useUiStore();
const updater = useUpdater();
const version = typeof __APP_VERSION__ !== 'undefined' ? __APP_VERSION__ : '0.3.0';
const isMac = isMacPlatform();
const aboutDescription = isMac
  ? '一款 macOS 优先、交互与外观贴近 Windows 资源管理器的文件管理器。支持多标签、双栏与预览窗格、批量重命名、重复文件查找、压缩包浏览解压、图片/视频缩略图与系统 Quick Look 预览等常用功能。'
  : '一款交互与外观贴近 Windows 资源管理器的跨平台文件管理器。支持多标签、双栏与预览窗格、批量重命名、重复文件查找、压缩包浏览解压、图片/视频缩略图与预览等常用功能。';
const aboutFeatures = isMac
  ? '批量重命名、重复文件查找、文件属性与哈希、Finder 标签与备注编辑'
  : '批量重命名、重复文件查找、文件属性与哈希、文件标签与备注编辑';

const updateStatusText = computed(() => {
  const phase = updater.phase.value;
  if (phase === 'checking') return '正在检查更新…';
  if (phase === 'up-to-date') return '已是最新版本';
  if (phase === 'available' && updater.available.value)
    return `发现新版本 v${updater.available.value.version}`;
  if (phase === 'downloading') return '正在下载更新…';
  if (phase === 'installing') return '正在安装更新…';
  if (phase === 'ready') return '更新已安装，等待重启';
  if (phase === 'error') return updater.lastCheckManual.value ? '检查或下载更新失败' : '';
  return '';
});

async function onCheckUpdate() {
  await updater.manualCheck();
}

async function open(url: string) {
  try {
    await api.openUrl(url);
  } catch (e) {
    message.error(extractError(e));
  }
}
</script>
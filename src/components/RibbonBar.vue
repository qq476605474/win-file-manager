<template>
  <div class="ribbon-bar">
    <div class="ribbon-scroll">
      <div class="ribbon-group">
      <div class="ribbon-group-items">
        <button class="ribbon-btn" :disabled="isTrash" @click="fs.createFolder()">
          <n-icon :size="20" :component="iconComponent('folderAdd')" />
          <span>新建文件夹</span>
        </button>
        <button class="ribbon-btn" :disabled="isTrash" @click="fs.createTextFile()">
          <n-icon :size="20" :component="iconComponent('documentAdd')" />
          <span>新建文本文档</span>
        </button>
        <button class="ribbon-btn" :disabled="!singlePath" @click="singlePath && ui.openProperties(singlePath)">
          <n-icon :size="20" :component="iconComponent('info')" />
          <span>属性</span>
        </button>
      </div>
      <div class="ribbon-group-title">文件</div>
    </div>

    <div class="ribbon-divider"></div>

    <div class="ribbon-group">
      <div class="ribbon-group-items">
        <button class="ribbon-btn" :disabled="!hasSelection || isTrash" @click="fs.copySelected(false)">
          <n-icon :size="20" :component="iconComponent('copy')" />
          <span>复制</span>
        </button>
        <button class="ribbon-btn" :disabled="!hasSelection || isTrash" @click="fs.copySelected(true)">
          <n-icon :size="20" :component="iconComponent('cut')" />
          <span>剪切</span>
        </button>
        <button class="ribbon-btn" :disabled="isTrash" @click="fs.paste()">
          <n-icon :size="20" :component="iconComponent('paste')" />
          <span>粘贴</span>
        </button>
        <button class="ribbon-btn" :disabled="!singlePath || isTrash" @click="fs.startRename()">
          <n-icon :size="20" :component="iconComponent('rename')" />
          <span>重命名</span>
        </button>
        <button class="ribbon-btn" :disabled="!hasSelection || isTrash" @click="fs.deleteSelected(false)">
          <n-icon :size="20" :component="iconComponent('delete')" />
          <span>删除</span>
        </button>
        <button class="ribbon-btn" :disabled="!fs.historyStatus.canUndo" @click="fs.undo()">
          <n-icon :size="20" :component="iconComponent('undo')" />
          <span>撤销</span>
        </button>
        <button class="ribbon-btn" :disabled="!fs.historyStatus.canRedo" @click="fs.redo()">
          <n-icon :size="20" :component="iconComponent('redo')" />
          <span>重做</span>
        </button>
      </div>
      <div class="ribbon-group-title">主页</div>
    </div>

    <div class="ribbon-divider"></div>

    <div class="ribbon-group">
      <div class="ribbon-group-items">
        <button class="ribbon-btn" :class="{ active: settingsStore.settings.previewVisible }" @click="settingsStore.settings.previewVisible = !settingsStore.settings.previewVisible">
          <n-icon :size="20" :component="iconComponent('panelRight')" />
          <span>预览窗格</span>
        </button>
        <button class="ribbon-btn" :class="{ active: settingsStore.settings.dualPane }" @click="toggleDualPane">
          <n-icon :size="20" :component="iconComponent('dualPane')" />
          <span>双栏模式</span>
        </button>
        <button class="ribbon-btn" :class="{ active: settingsStore.settings.showHidden }" @click="settingsStore.settings.showHidden = !settingsStore.settings.showHidden">
          <n-icon :size="20" :component="iconComponent('eye')" />
          <span>隐藏文件</span>
        </button>
        <button class="ribbon-btn" :class="{ active: settingsStore.settings.showExtensions }" @click="settingsStore.settings.showExtensions = !settingsStore.settings.showExtensions">
          <n-icon :size="20" :component="iconComponent('list')" />
          <span>扩展名</span>
        </button>
        <button class="ribbon-btn" @click="fs.refresh()">
          <n-icon :size="20" :component="iconComponent('refresh')" />
          <span>刷新</span>
        </button>
      </div>
      <div class="ribbon-group-title">查看</div>
    </div>

    <div class="ribbon-divider"></div>

    <div class="ribbon-group">
      <div class="ribbon-group-items">
        <button class="ribbon-btn" :disabled="!hasSelection || isTrash" @click="ui.openCompress(fs.selectedPaths)">
          <n-icon :size="20" :component="iconComponent('archive')" />
          <span>压缩</span>
        </button>
        <button class="ribbon-btn" :disabled="fs.selectedPaths.length < 2" @click="ui.openBatchRename(fs.selectedPaths)">
          <n-icon :size="20" :component="iconComponent('rename')" />
          <span>批量重命名</span>
        </button>
        <button class="ribbon-btn" :disabled="isTrash" @click="ui.openDuplicates(fs.activeTab?.path || fs.home)">
          <n-icon :size="20" :component="iconComponent('copy')" />
          <span>重复文件</span>
        </button>
        <button class="ribbon-btn" @click="ui.openGlobalSearch()">
          <n-icon :size="20" :component="iconComponent('search')" />
          <span>全局搜索</span>
        </button>
        <button
          class="ribbon-btn"
          :disabled="isTrash"
          @click="ui.openDiskUsage(isLocalFsPath(fs.activeTab?.path || '') && !isRootPath(fs.activeTab?.path || '') ? fs.activeTab!.path : fs.home)"
        >
          <n-icon :size="20" :component="iconComponent('volume')" />
          <span>磁盘分析</span>
        </button>
        <button class="ribbon-btn" @click="ui.openCleaner()">
          <n-icon :size="20" :component="iconComponent('trash')" />
          <span>垃圾清理</span>
        </button>
        <button class="ribbon-btn" title="文件夹对比" @click="openFolderCompare">
          <n-icon :size="20" :component="iconComponent('compare')" />
          <span>文件夹对比</span>
        </button>
        <button
          v-if="settingsStore.settings.historyEnabled"
          class="ribbon-btn"
          @click="ui.historyVisible = true"
        >
          <n-icon :size="20" :component="iconComponent('clock')" />
          <span>操作历史</span>
        </button>
      </div>
      <div class="ribbon-group-title">工具</div>
    </div>
    </div>

    <div class="ribbon-right">
      <button
        class="ribbon-right-btn"
        :class="{ active: !ui.sidebarCollapsed }"
        title="显示/隐藏侧边栏"
        @click="ui.sidebarCollapsed = !ui.sidebarCollapsed"
      >
        <n-icon :size="18" :component="iconComponent('panelLeft')" />
      </button>
      <button
        class="ribbon-right-btn"
        :class="{ active: settingsStore.settings.previewVisible }"
        title="显示/隐藏预览窗格"
        @click="settingsStore.settings.previewVisible = !settingsStore.settings.previewVisible"
      >
        <n-icon :size="18" :component="iconComponent('panelRight')" />
      </button>
      <button
        class="ribbon-right-btn"
        :class="{ active: settingsStore.settings.dualPane }"
        title="双栏模式"
        @click="toggleDualPane"
      >
        <n-icon :size="18" :component="iconComponent('dualPane')" />
      </button>
      <button
        class="ribbon-right-btn"
        title="设置"
        @click="ui.settingsVisible = true"
      >
        <n-icon :size="18" :component="iconComponent('settings')" />
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { NIcon } from 'naive-ui';
import { useActiveFs } from '../stores/pane';
import { useFsStore, useSecondaryFsStore } from '../stores/fs';
import { useSettingsStore } from '../stores/settings';
import { useUiStore } from '../stores/ui';
import { iconComponent } from '../icons';
import { isLocalFsPath, isRootPath, TRASH_PATH } from '../utils/path';

const fs = useActiveFs();
const primaryFs = useFsStore();
const secondaryFs = useSecondaryFsStore();
const settingsStore = useSettingsStore();
const ui = useUiStore();

const isTrash = computed(() => fs.activeTab?.path === TRASH_PATH);
const hasSelection = computed(() => fs.selectedPaths.length > 0);
const singlePath = computed(() => fs.selectedPaths[0] || fs.activeTab?.focused || '');

function toggleDualPane() {
  settingsStore.settings.dualPane = !settingsStore.settings.dualPane;
  if (!settingsStore.settings.dualPane) ui.activePane = 'primary';
}

function openFolderCompare() {
  // 双栏模式始终左窗格为左侧、右窗格为右侧；单栏模式取当前窗格
  const leftFs = settingsStore.settings.dualPane ? primaryFs : fs;
  const p = leftFs.activeTab?.path;
  const left = p && isLocalFsPath(p) && !isRootPath(p) ? p : leftFs.home;
  let right = '';
  if (settingsStore.settings.dualPane) {
    const sp = secondaryFs.activeTab?.path;
    if (sp && isLocalFsPath(sp) && !isRootPath(sp) && sp !== left) right = sp;
  }
  // 仅填充路径，由用户点击“开始对比”后再扫描，避免误选大目录卡顿
  ui.openCompare(left, right);
}
</script>
<template>
  <n-modal
    :show="ui.openWith.visible"
    preset="card"
    title="打开方式"
    style="width: 540px"
    @update:show="(v: boolean) => !v && ui.closeOpenWith()"
  >
    <div class="open-with-file" :title="ui.openWith.paths.join('\n')">
      <n-icon
        :size="18"
        :component="iconComponent('app')"
        class="ico-app"
      />
      <span class="open-with-file-name">{{ targetLabel }}</span>
    </div>
    <n-input
      v-model:value="filter"
      size="small"
      clearable
      placeholder="搜索应用…"
      class="open-with-search"
    >
      <template #prefix>
        <n-icon :size="15" :component="iconComponent('search')" />
      </template>
    </n-input>
    <div class="open-with-list">
      <div
        v-for="app in filteredApps"
        :key="app.path"
        class="open-with-item"
        :class="{ selected: selectedPath === app.path }"
        @click="selectedPath = app.path"
        @dblclick="choose(app.path)"
      >
        <n-icon :size="22" :component="iconComponent('app')" class="ico-app" />
        <div class="open-with-meta">
          <div class="open-with-name">{{ app.name }}</div>
          <div class="open-with-filepath" :title="app.path">{{ app.path }}</div>
        </div>
      </div>
      <div v-if="!ui.apps.length" class="open-with-empty">
        <n-spin size="small" /> <span>正在读取应用列表…</span>
      </div>
      <n-empty v-else-if="!filteredApps.length" size="small" description="没有匹配的应用" />
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button style="margin-right: auto" @click="browseApplication">浏览其他应用…</n-button>
        <n-button
          v-if="ui.openWith.paths.length === 1"
          :disabled="!selectedPath"
          @click="setDefault"
        >
          设为默认打开方式
        </n-button>
        <n-button @click="ui.closeOpenWith()">取消</n-button>
        <n-button type="primary" :disabled="!selectedPath" @click="choose(selectedPath)">打开</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { NButton, NEmpty, NIcon, NInput, NModal, NSpin } from 'naive-ui';
import { useUiStore } from '../stores/ui';
import { useActiveFs } from '../stores/pane';
import { iconComponent } from '../icons';
import { basename } from '../utils/path';
import { isWindowsPlatform } from '../utils/platform';
import { api, extractError, pickApplication } from '../services/api';
import { message } from '../services/feedback';

const ui = useUiStore();
const fs = useActiveFs();
const filter = ref('');
const selectedPath = ref('');

const targetLabel = computed(() => {
  const paths = ui.openWith.paths;
  if (paths.length === 1) return basename(paths[0]);
  return `已选择 ${paths.length} 个项目`;
});


const filteredApps = computed(() => {
  const q = filter.value.trim().toLowerCase();
  if (!q) return ui.apps;
  return ui.apps.filter(
    (a) => a.name.toLowerCase().includes(q) || a.path.toLowerCase().includes(q)
  );
});

watch(
  () => ui.openWith.visible,
  async (v) => {
    if (!v) return;
    filter.value = '';
    selectedPath.value = '';
    await ui.ensureApps();
    selectedPath.value = filteredApps.value[0]?.path || '';
  }
);

watch(filter, () => {
  if (!filteredApps.value.some((a) => a.path === selectedPath.value)) {
    selectedPath.value = filteredApps.value[0]?.path || '';
  }
});

async function browseApplication() {
  const appPath = await pickApplication();
  if (!appPath) return;
  ui.apps.push({ name: basename(appPath).replace(/\.app$/i, ''), path: appPath });
  choose(appPath);
}

async function setDefault() {
  if (!selectedPath.value || ui.openWith.paths.length !== 1) return;
  try {
    await api.setDefaultApp(ui.openWith.paths[0], selectedPath.value);
    message.success(
      isWindowsPlatform()
        ? '已打开系统“打开方式”窗口，请选择应用并勾选“始终使用此应用”'
        : '已设为默认打开方式'
    );
    ui.closeOpenWith();
  } catch (e) {
    message.error(extractError(e));
  }
}

function choose(appPath: string) {
  if (!appPath) return;
  const paths = [...ui.openWith.paths];
  fs.openWithMany(paths, appPath);
  ui.closeOpenWith();
}
</script>
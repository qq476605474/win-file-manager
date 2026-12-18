<template>
  <n-modal
    :show="ui.shortcutsVisible"
    preset="card"
    title="快捷键速查"
    style="width: 600px"
    @update:show="(v: boolean) => (ui.shortcutsVisible = v)"
  >
    <div class="shortcuts-grid">
      <template v-for="group in groups" :key="group.title">
        <div class="shortcuts-group-title">{{ group.title }}</div>
        <div v-for="item in group.items" :key="item.keys + item.desc" class="shortcuts-row">
          <span class="shortcuts-keys">{{ item.keys }}</span>
          <span class="shortcuts-desc">{{ item.desc }}</span>
        </div>
      </template>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button size="small" quaternary style="margin-right: auto" @click="ui.shortcutsVisible = false; ui.customShortcutsVisible = true">
          自定义快捷键…
        </n-button>
        <n-button type="primary" @click="ui.shortcutsVisible = false">知道了</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { NButton, NModal } from 'naive-ui';
import { useUiStore } from '../stores/ui';
import { useSettingsStore } from '../stores/settings';
import { SHORTCUT_ACTIONS, formatBinding, getBindings } from '../utils/shortcuts';

const ui = useUiStore();
const settingsStore = useSettingsStore();

const groups = computed(() => {
  const preset = settingsStore.settings.keymapPreset;
  const custom = settingsStore.settings.customShortcuts || {};
  const map = new Map<string, { keys: string; desc: string }[]>();
  for (const action of SHORTCUT_ACTIONS) {
    const bindings = getBindings(action.id, custom);
    const keys = bindings.length
      ? bindings.map((b) => formatBinding(b, preset)).join(' / ')
      : '未设置';
    const list = map.get(action.group) || [];
    list.push({ keys, desc: action.label });
    map.set(action.group, list);
  }
  const result = Array.from(map.entries()).map(([title, items]) => ({ title, items }));
  result.push({
    title: '鼠标与全局',
    items: [
      { keys: 'Cmd/Ctrl + 单击', desc: '切换选中 / 取消选中单项' },
      { keys: 'Shift + 单击', desc: '范围选择' },
      { keys: '空白区域按住拖动', desc: '框选多个项目' },
      { keys: preset === 'mac' ? 'Cmd + Shift + F' : 'Ctrl/Cmd + Shift + F', desc: '系统全局快捷键：显示 / 隐藏主窗口' },
      { keys: '方向键 / Home / End / PageUp / PageDown', desc: '移动焦点（配合 Shift 扩展选择）' },
    ],
  });
  return result;
});
</script>
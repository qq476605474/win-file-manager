<template>
  <n-modal
    :show="ui.customShortcutsVisible"
    preset="card"
    title="自定义快捷键"
    style="width: 680px"
    @update:show="(v: boolean) => !v && close()"
  >
    <div class="shortcut-settings-body">
      <div class="shortcut-settings-hint">
        点击「修改」后按下新的按键组合（Esc 取消）。快捷键需要包含 Ctrl/Cmd、Alt 或 Shift，或使用 F1–F12 等功能键；
        Mod 在 Windows 方案显示为 Ctrl，在 macOS 方案显示为 Cmd，实际两者都可用。
      </div>
      <div class="shortcut-settings-list">
        <template v-for="group in groupedActions" :key="group.title">
          <div class="shortcut-settings-group">{{ group.title }}</div>
          <div v-for="action in group.actions" :key="action.id" class="shortcut-settings-row">
            <span class="shortcut-settings-label">{{ action.label }}</span>
            <span class="shortcut-settings-keys" :class="{ recording: recordingId === action.id }">
              <template v-if="recordingId === action.id">请按下新的快捷键…</template>
              <template v-else>
                {{ displayBindings(action.id) || '（未设置）' }}
              </template>
            </span>
            <n-button
              size="tiny"
              :disabled="!!recordingId && recordingId !== action.id"
              @click="startRecord(action.id)"
            >
              修改
            </n-button>
            <n-button
              size="tiny"
              quaternary
              :disabled="!settings.customShortcuts[action.id]"
              @click="resetAction(action.id)"
            >
              重置
            </n-button>
          </div>
        </template>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button size="small" quaternary style="margin-right: auto" @click="resetAll">
          恢复全部默认
        </n-button>
        <n-button @click="close()">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { NButton, NModal } from 'naive-ui';
import { message } from '../services/feedback';
import { t, tf } from '../utils/i18n';
import { useUiStore } from '../stores/ui';
import { useSettingsStore } from '../stores/settings';
import {
  SHORTCUT_ACTIONS,
  eventToBinding,
  formatBinding,
  getBindings,
  type ShortcutActionDef,
} from '../utils/shortcuts';

const ui = useUiStore();
const settingsStore = useSettingsStore();
const settings = computed(() => settingsStore.settings);
const recordingId = ref<string | null>(null);

const groupedActions = computed(() => {
  const map = new Map<string, ShortcutActionDef[]>();
  for (const a of SHORTCUT_ACTIONS) {
    const list = map.get(a.group) || [];
    list.push(a);
    map.set(a.group, list);
  }
  return Array.from(map.entries()).map(([title, actions]) => ({ title, actions }));
});

function displayBindings(id: string): string {
  const preset = settings.value.keymapPreset;
  return getBindings(id, settings.value.customShortcuts)
    .map((b) => formatBinding(b, preset))
    .join(' / ');
}

function startRecord(id: string) {
  recordingId.value = id;
}

function resetAction(id: string) {
  const next = { ...settings.value.customShortcuts };
  delete next[id];
  settings.value.customShortcuts = next;
}

function resetAll() {
  settings.value.customShortcuts = {};
  recordingId.value = null;
  message.success('已恢复默认快捷键');
}

function close() {
  recordingId.value = null;
  ui.customShortcutsVisible = false;
}

function onKeydown(e: KeyboardEvent) {
  if (!recordingId.value) return;
  e.preventDefault();
  e.stopPropagation();
  const id = recordingId.value;
  if (e.key === 'Escape') {
    recordingId.value = null;
    return;
  }
  if (['Meta', 'Control', 'Alt', 'Shift'].includes(e.key)) return;
  const binding = eventToBinding(e);
  const parts = binding.split('+');
  const hasModifier = parts.length > 1;
  const isFunctionKey = /^F\d{1,2}$/i.test(e.key);
  const isNavKey = ['Delete', 'Backspace', 'Enter', 'Space'].includes(e.key);
  if (!hasModifier && !isFunctionKey && !isNavKey) {
    message.warning(t('快捷键需要包含 Ctrl/Cmd、Alt 或 Shift，或使用功能键'));
    return;
  }
  // 冲突检测
  for (const action of SHORTCUT_ACTIONS) {
    if (action.id === id) continue;
    const list = getBindings(action.id, settings.value.customShortcuts);
    if (list.some((b) => b.toLowerCase() === binding.toLowerCase())) {
      message.warning(tf('该快捷键已被「{label}」占用', { label: t(action.label) }));
      return;
    }
  }
  settings.value.customShortcuts = { ...settings.value.customShortcuts, [id]: binding };
  recordingId.value = null;
  message.success('快捷键已更新');
}

onMounted(() => {
  window.addEventListener('keydown', onKeydown, true);
});

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown, true);
});
</script>
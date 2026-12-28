<template>
  <n-input
    ref="inputRef"
    size="small"
    :default-value="initial"
    class="rename-input"
    @keydown.stop="onKeydown"
    @blur="onBlur"
    @click.stop
    @mousedown.stop
    @dblclick.stop
  />
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { NInput } from 'naive-ui';
import { splitNameForRename } from '../utils/path';
import { handleInputClipboard } from '../utils/inputClipboard';

const props = defineProps<{ initial: string; isDir: boolean }>();
const emit = defineEmits<{ commit: [value: string]; cancel: [] }>();

const inputRef = ref();
let finished = false;

function getInputEl(): HTMLInputElement | null {
  return (inputRef.value?.inputElRef ??
    inputRef.value?.$el?.querySelector('input')) as HTMLInputElement | null;
}

onMounted(() => {
  const el = getInputEl();
  if (el) {
    el.focus();
    const { stem } = splitNameForRename(props.initial, props.isDir);
    el.setSelectionRange(0, stem.length);
  }
  document.addEventListener('pointerdown', onOutsidePointerDown, true);
});

onBeforeUnmount(() => {
  document.removeEventListener('pointerdown', onOutsidePointerDown, true);
});

function commit() {
  if (finished) return;
  finished = true;
  const el = getInputEl();
  emit('commit', el?.value ?? props.initial);
}

function onOutsidePointerDown(e: PointerEvent) {
  if (finished) return;
  const target = e.target as Node | null;
  const root = inputRef.value?.$el as HTMLElement | null;
  const el = getInputEl();
  if (target && ((root && root.contains(target)) || (el && el.contains(target)))) return;
  // 点击界面其他位置：立即提交，不等失焦
  commit();
}

function onKeydown(e: KeyboardEvent) {
  if (e.isComposing) return;
  const el = getInputEl();
  if (el && (e.metaKey || e.ctrlKey) && !e.altKey) {
    const k = e.key.toLowerCase();
    if (k === 'a' || k === 'c' || k === 'x' || k === 'v') {
      void handleInputClipboard(e, el, {
        // 文件名不允许换行：粘贴时去掉换行符
        pasteTransform: (text) => text.replace(/[\r\n]+/g, ''),
      });
      return;
    }
  }
  if (e.key === 'Enter') {
    e.preventDefault();
    commit();
  } else if (e.key === 'Escape') {
    e.preventDefault();
    finished = true;
    emit('cancel');
  }
}

function onBlur() {
  commit();
}
</script>
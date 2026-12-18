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
import { onMounted, ref } from 'vue';
import { NInput } from 'naive-ui';
import { splitNameForRename } from '../utils/path';

const props = defineProps<{ initial: string; isDir: boolean }>();
const emit = defineEmits<{ commit: [value: string]; cancel: [] }>();

const inputRef = ref();
let finished = false;

onMounted(() => {
  const el = (inputRef.value?.inputElRef ??
    inputRef.value?.$el?.querySelector('input')) as HTMLInputElement | null;
  if (el) {
    el.focus();
    const { stem } = splitNameForRename(props.initial, props.isDir);
    el.setSelectionRange(0, stem.length);
  }
});

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Enter') {
    e.preventDefault();
    finished = true;
    emit('commit', (e.target as HTMLInputElement).value);
  } else if (e.key === 'Escape') {
    e.preventDefault();
    finished = true;
    emit('cancel');
  }
}

function onBlur(e: FocusEvent) {
  if (finished) return;
  finished = true;
  emit('commit', (e.target as HTMLInputElement).value);
}
</script>
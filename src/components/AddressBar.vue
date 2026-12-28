<template>
  <div class="address-bar">
    <div class="nav-buttons">
      <n-button
        quaternary
        size="small"
        :disabled="!fs.canGoBack"
        title="后退 (Alt+←)"
        @click="fs.back()"
      >
        <template #icon><n-icon :component="iconComponent('back')" /></template>
      </n-button>
      <n-button
        quaternary
        size="small"
        :disabled="!fs.canGoForward"
        title="前进 (Alt+→)"
        @click="fs.forward()"
      >
        <template #icon><n-icon :component="iconComponent('forward')" /></template>
      </n-button>
      <n-button
        quaternary
        size="small"
        :disabled="!fs.canGoUp"
        :data-drop-path="upDropPath"
        title="上一级 (Alt+↑)"
        @click="fs.up()"
      >
        <template #icon><n-icon :component="iconComponent('up')" /></template>
      </n-button>
      <n-button quaternary size="small" title="刷新 (F5)" @click="fs.refresh()">
        <template #icon><n-icon :component="iconComponent('refresh')" /></template>
      </n-button>
    </div>

    <div
      ref="pathBoxRef"
      class="path-box"
      :class="{ editing }"
      @click="onPathBoxClick"
      @contextmenu.prevent="onPathContext"
    >
      <template v-if="!editing">
        <div ref="crumbListRef" class="crumb-list" @wheel="onCrumbWheel">
          <template v-for="(c, i) in crumbs" :key="c.path + i">
            <button
              class="crumb"
              :class="{ current: i === crumbs.length - 1 }"
              :data-drop-path="c.path"
              :title="c.name"
              @click.stop="fs.navigate(c.path)"
            >
              <n-icon
                v-if="i === 0"
                :size="14"
                :component="iconComponent('volume')"
                class="crumb-ico"
              />
              <span class="crumb-text">{{ c.name }}</span>
            </button>
            <n-dropdown
              trigger="click"
              placement="bottom-start"
              size="small"
              :options="crumbOptions[c.path] || []"
              @select="onCrumbSelect"
              @update:show="(v: boolean) => onCrumbShow(v, c, i)"
            >
              <button class="crumb-chevron" title="选择同级/子目录" @click.stop>
                <n-icon :size="12" :component="iconComponent('chevronRight')" />
              </button>
            </n-dropdown>
          </template>
        </div>
        <button
          class="path-edit-btn"
          title="编辑完整路径 (Ctrl+L / Alt+D)"
          @click.stop="startEdit"
        >
          <n-icon :size="14" :component="iconComponent('rename')" />
        </button>
      </template>
      <div v-else class="path-edit-wrap" @keydown="onEditKeydown">
        <n-auto-complete
          ref="autoRef"
          v-model:value="editValue"
          :options="suggestions"
          size="small"
          placeholder="输入路径并回车（支持 ~ 和相对路径）"
          :get-show="() => suggestions.length > 0"
          @update:value="onEditInput"
          @select="onSelectSuggestion"
        />
      </div>
    </div>

    <div class="search-box">
      <n-input
        ref="searchRef"
        v-model:value="searchValue"
        size="small"
        clearable
        placeholder="搜索（回车递归搜索当前文件夹）"
        @update:value="onSearchValueChange"
        @keydown="onSearchKeydown"
      >
        <template #prefix>
          <n-icon :size="15" :component="iconComponent('search')" />
        </template>
      </n-input>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import {
  NAutoComplete,
  NButton,
  NDropdown,
  NIcon,
  NInput,
} from 'naive-ui';
import type { Crumb } from '../types';
import { api } from '../services/api';
import { usePaneFs, usePaneId } from '../stores/pane';
import { useUiStore } from '../stores/ui';
import { icon, iconComponent } from '../icons';
import { parentPath } from '../utils/path';
import { revealInFileManagerLabel } from '../utils/platform';
import { naturalCompare } from '../utils/sort';

const fs = usePaneFs();
const paneId = usePaneId();
const ui = useUiStore();

const pathBoxRef = ref<HTMLElement | null>(null);
const crumbListRef = ref<HTMLElement | null>(null);
const autoRef = ref();
const searchRef = ref();
const editing = ref(false);
const editValue = ref('');
const suggestions = ref<{ label: string; value: string }[]>([]);
const crumbOptions = reactive<Record<string, any[]>>({});
const searchValue = ref('');
let suggestTimer: ReturnType<typeof setTimeout> | undefined;

const crumbs = computed<Crumb[]>(() => fs.activeTab?.breadcrumb ?? []);
const upDropPath = computed(() => {
  const p = fs.activeTab?.path || '';
  if (!p || p === '/' || p.endsWith('://')) return undefined;
  return parentPath(p);
});

watch(
  crumbs,
  async () => {
    await nextTick();
    const el = crumbListRef.value;
    if (el) el.scrollLeft = el.scrollWidth;
  },
  { deep: true }
);

function onCrumbWheel(e: WheelEvent) {
  const el = crumbListRef.value;
  if (!el || el.scrollWidth <= el.clientWidth) return;
  if (Math.abs(e.deltaY) > Math.abs(e.deltaX)) {
    el.scrollLeft += e.deltaY;
    e.preventDefault();
  }
}

watch(
  () => [fs.activeTab?.filterQuery, fs.activeTab?.searchQuery, fs.activeTab?.searchActive, fs.activeTab?.id],
  () => {
    const t = fs.activeTab;
    if (!t) return;
    const v = t.searchActive ? t.searchQuery : t.filterQuery;
    if (v !== searchValue.value) searchValue.value = v;
  }
);

watch(
  () => ui.addressFocusTick,
  () => {
    if (ui.activePane !== paneId) return;
    if (fs.activeTab?.path === 'trash://') return;
    startEdit();
  }
);

watch(
  () => ui.searchFocusTick,
  () => {
    if (ui.activePane !== paneId) return;
    const el = searchRef.value?.focus;
    if (typeof el === 'function') el();
  }
);

watch(
  () => fs.activeTabId,
  () => {
    editing.value = false;
    crumbOptions && Object.keys(crumbOptions).forEach((k) => delete crumbOptions[k]);
  }
);

function startEdit() {
  if (fs.activeTab?.path === 'trash://') return;
  editValue.value = fs.activeTab?.path || '';
  editing.value = true;
  fetchSuggestions(editValue.value);
  nextTick(() => {
    const el = (autoRef.value?.$el?.querySelector('input') ??
      pathBoxRef.value?.querySelector('input')) as HTMLInputElement | null;
    el?.focus();
    el?.select?.();
  });
}

function onPathBoxClick(e: MouseEvent) {
  const target = e.target as HTMLElement;
  if (editing.value) return;
  if (target.closest('.crumb') || target.closest('.crumb-chevron')) return;
  startEdit();
}

function onPathContext(e: MouseEvent) {
  const path = fs.activeTab?.path;
  if (!path || path === 'trash://') return;
  const options = [
    { label: '复制路径', key: 'copyPath', icon: () => icon('copyPath') },
    { label: revealInFileManagerLabel(), key: 'reveal', icon: () => icon('link') },
    { label: '在终端中打开', key: 'terminal', icon: () => icon('terminal') },
  ];
  ui.openContextMenu(e, options, (key) => {
    if (key === 'copyPath') copyText(path);
    else if (key === 'reveal') fs.revealInFinder(path);
    else if (key === 'terminal') fs.openTerminal(path);
  });
}

async function copyText(text: string) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const ta = document.createElement('textarea');
    ta.value = text;
    document.body.appendChild(ta);
    ta.select();
    try {
      document.execCommand('copy');
    } catch {
      // ignore
    }
    document.body.removeChild(ta);
  }
}

function fetchSuggestions(input: string) {
  clearTimeout(suggestTimer);
  suggestTimer = setTimeout(async () => {
    if (!editing.value) return;
    try {
      const list = await api.completePath(input);
      suggestions.value = list.map((p) => ({ label: p, value: p }));
    } catch {
      suggestions.value = [];
    }
  }, 120);
}

function onEditInput(v: string) {
  editValue.value = v;
  fetchSuggestions(v);
}

function getEditInput(e?: KeyboardEvent): HTMLInputElement | null {
  const t = e?.target as HTMLInputElement | null;
  if (t && t.tagName === 'INPUT') return t;
  return ((autoRef.value?.$el?.querySelector('input') ??
    pathBoxRef.value?.querySelector('input')) as HTMLInputElement | null) ?? null;
}

function setEditInputValue(input: HTMLInputElement, value: string) {
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
  setter?.call(input, value);
  input.dispatchEvent(new Event('input', { bubbles: true }));
}

async function writeClipboardText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // fall through to backend
  }
  try {
    await api.clipboardWriteText(text);
    return true;
  } catch {
    return false;
  }
}

async function readClipboardText(): Promise<string | null> {
  try {
    return await navigator.clipboard.readText();
  } catch {
    // fall through to backend
  }
  try {
    return await api.clipboardReadText();
  } catch {
    return null;
  }
}

async function handleEditClipboard(e: KeyboardEvent, input: HTMLInputElement): Promise<boolean> {
  const mod = e.metaKey || e.ctrlKey;
  if (!mod || e.altKey) return false;
  const key = e.key.toLowerCase();
  if (key === 'a') {
    e.preventDefault();
    e.stopPropagation();
    input.focus();
    input.select();
    return true;
  }
  if (key === 'c' || key === 'x') {
    const start = input.selectionStart ?? 0;
    const end = input.selectionEnd ?? 0;
    e.preventDefault();
    e.stopPropagation();
    if (start === end) return true;
    const selected = input.value.slice(start, end);
    await writeClipboardText(selected);
    if (key === 'x') {
      const next = input.value.slice(0, start) + input.value.slice(end);
      setEditInputValue(input, next);
      input.focus();
      input.setSelectionRange(start, start);
    }
    return true;
  }
  if (key === 'v') {
    e.preventDefault();
    e.stopPropagation();
    const text = await readClipboardText();
    if (text == null) return true;
    const clean = text.replace(/[\r\n]+/g, ' ');
    const start = input.selectionStart ?? input.value.length;
    const end = input.selectionEnd ?? input.value.length;
    const next = input.value.slice(0, start) + clean + input.value.slice(end);
    setEditInputValue(input, next);
    const caret = start + clean.length;
    input.focus();
    input.setSelectionRange(caret, caret);
    return true;
  }
  return false;
}

function onEditKeydown(e: KeyboardEvent) {
  if (e.isComposing) return;
  const input = getEditInput(e);
  if (input && (e.metaKey || e.ctrlKey) && !e.altKey) {
    const k = e.key.toLowerCase();
    if (k === 'a' || k === 'c' || k === 'x' || k === 'v') {
      void handleEditClipboard(e, input);
      return;
    }
  }
  if (e.key === 'Enter') {
    e.preventDefault();
    e.stopPropagation();
    commitEdit();
  } else if (e.key === 'Escape') {
    e.preventDefault();
    e.stopPropagation();
    cancelEdit();
  }
}

function commitEdit() {
  const p = editValue.value.trim();
  editing.value = false;
  suggestions.value = [];
  if (p) fs.navigate(p);
}

function cancelEdit() {
  editing.value = false;
  suggestions.value = [];
}

function onSelectSuggestion(value: string) {
  editing.value = false;
  suggestions.value = [];
  if (value) fs.navigate(value);
}

async function onCrumbShow(show: boolean, c: Crumb, index: number) {
  if (!show) return;
  try {
    const isLast = index === crumbs.value.length - 1;
    const target = isLast ? c.path : parentPath(c.path);
    const listing = await api.listDir(target);
    const dirs = listing.entries
      .filter((e) => e.isDir && !e.isHidden)
      .sort((a, b) => naturalCompare(a.name, b.name));
    crumbOptions[c.path] = dirs.length
      ? dirs.map((d) => ({
          label: d.name,
          key: d.path,
          icon: () => icon('folder'),
        }))
      : [{ label: '（空）', key: '__none__', disabled: true }];
  } catch {
    crumbOptions[c.path] = [];
  }
}

function onCrumbSelect(key: string) {
  if (key === '__none__') return;
  fs.navigate(key);
}

function onSearchValueChange(v: string) {
  const value = v ?? '';
  searchValue.value = value;
  if (fs.activeTab?.path === 'trash://') return;
  fs.setFilterQuery(value);
}

function onSearchKeydown(e: KeyboardEvent) {
  if (e.key === 'Enter') {
    e.preventDefault();
    e.stopPropagation();
    onSearchEnter();
  } else if (e.key === 'Escape') {
    e.preventDefault();
    e.stopPropagation();
    onSearchEsc();
  }
}

function onSearchEnter() {
  if (fs.activeTab?.path === 'trash://') return;
  const q = searchValue.value.trim();
  if (q) fs.submitSearch(q);
  else fs.clearSearch();
}

function onSearchEsc() {
  if (fs.activeTab?.searchActive) {
    fs.clearSearch();
    searchValue.value = '';
  } else if (fs.activeTab?.filterQuery) {
    fs.setFilterQuery('');
    searchValue.value = '';
  } else {
    (document.activeElement as HTMLElement | null)?.blur?.();
  }
}

function onDocMouseDown(e: MouseEvent) {
  if (!editing.value) return;
  const box = pathBoxRef.value;
  const target = e.target as Node;
  if (box && !box.contains(target)) cancelEdit();
}

onMounted(() => {
  document.addEventListener('mousedown', onDocMouseDown, true);
});

onBeforeUnmount(() => {
  document.removeEventListener('mousedown', onDocMouseDown, true);
  clearTimeout(suggestTimer);
});
</script>
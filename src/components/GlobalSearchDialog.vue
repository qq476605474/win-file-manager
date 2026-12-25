<template>
  <n-modal
    :show="ui.globalSearchVisible"
    preset="card"
    title="全局文件搜索"
    style="width: 940px"
    @update:show="(v: boolean) => !v && close()"
  >
    <div class="gsearch-body">
      <div class="gsearch-input-row">
        <n-input
          ref="inputRef"
          v-model:value="query"
          size="large"
          clearable
          placeholder="输入文件名关键词，空格分隔；包含 / 时匹配路径"
          class="gsearch-input"
          @keydown.enter.prevent="submitSearch"
        >
          <template #prefix>
            <n-icon :size="18" :component="iconComponent('search')" />
          </template>
        </n-input>
      </div>

      <div class="gsearch-filters">
        <n-radio-group v-model:value="kind" size="small">
          <n-radio-button value="">全部</n-radio-button>
          <n-radio-button value="file">文件</n-radio-button>
          <n-radio-button value="dir">文件夹</n-radio-button>
        </n-radio-group>
        <n-input
          v-model:value="extension"
          size="small"
          placeholder="扩展名，如 pdf,docx"
          style="width: 170px"
        />
        <div class="gsearch-size">
          <span class="gsearch-label">大小</span>
          <n-input-number
            v-model:value="minMb"
            size="small"
            :min="0"
            :show-button="false"
            placeholder="最小 MB"
            style="width: 92px"
          />
          <span class="gsearch-tilde">~</span>
          <n-input-number
            v-model:value="maxMb"
            size="small"
            :min="0"
            :show-button="false"
            placeholder="最大 MB"
            style="width: 92px"
          />
        </div>
        <n-select
          v-model:value="modifiedRange"
          size="small"
          style="width: 108px"
          :options="modifiedOptions"
        />
        <n-select
          v-model:value="sort"
          size="small"
          style="width: 112px"
          :options="sortOptions"
        />
        <n-checkbox v-model:checked="includeHidden" size="small">包含隐藏文件</n-checkbox>
      </div>

      <div class="gsearch-actions">
        <n-button
          type="primary"
          :loading="searching"
          :disabled="searching || (!!status?.building && !status?.ready)"
          @click="submitSearch"
        >
          检索
        </n-button>
        <n-button @click="resetSearch">重置</n-button>
      </div>

      <div class="gsearch-indexbar">
        <template v-if="status && status.building">
          <n-spin size="small" />
          <span>
            正在建立索引… 已扫描 {{ status.scanned.toLocaleString() }} 项
            <template v-if="status.currentPath"> · {{ shortPath(status.currentPath) }}</template>
          </span>
          <n-button size="tiny" quaternary @click="cancelBuild">取消</n-button>
        </template>
        <template v-else-if="status && status.ready">
          <span class="gsearch-index-dot online"></span>
          <span>
            已索引 {{ status.count.toLocaleString() }} 项 · 位置：{{ rootsText }} · 更新于
            {{ status.updatedAt ? formatDate(status.updatedAt) : '-' }}
          </span>
        </template>
        <template v-else>
          <span class="gsearch-index-dot"></span>
          <span>尚未建立索引</span>
        </template>
        <span class="gsearch-spacer"></span>
        <n-button size="tiny" :disabled="!!status?.building" @click="rebuildDefault">
          重建索引
        </n-button>
        <n-button size="tiny" :disabled="!!status?.building" @click="rebuildWithFolder">
          选择目录重建…
        </n-button>
      </div>

      <div class="gsearch-summary">
        <template v-if="status?.building">索引建立期间可继续使用旧结果或稍候搜索</template>
        <template v-else-if="!activeQuery && !hasFilters">输入关键词或设置筛选条件开始搜索</template>
        <template v-else-if="searching">搜索中…</template>
        <template v-else-if="!result">按回车键或点击“检索”开始搜索</template>
        <template v-else-if="result">
          <template v-if="result.total > PAGE_SIZE">
            找到 {{ result.total.toLocaleString() }} 项 · 第 {{ page }} / {{ totalPages }} 页 · 用时
            {{ result.elapsedMs.toFixed(1) }} ms
          </template>
          <template v-else>
            找到 {{ result.total.toLocaleString() }} 项 · 用时 {{ result.elapsedMs.toFixed(1) }} ms
          </template>
        </template>
      </div>

      <div class="gsearch-results">
        <div class="gsearch-table-wrap">
          <n-data-table
            :columns="columns"
            :data="result?.entries || []"
            :row-key="entryRowKey"
            :row-props="rowProps"
            flex-height
            :virtual-scroll="(result?.entries.length || 0) > 60"
            :min-row-height="32"
            size="small"
            :bordered="false"
            :bottom-bordered="false"
            :single-line="true"
            :loading="searching && !result"
          >
            <template #empty><span /></template>
          </n-data-table>
        </div>
        <div
          v-if="!searching && result && !result.entries.length && (activeQuery || hasFilters)"
          class="gsearch-empty"
        >
          <n-empty size="small" description="没有匹配的文件" />
        </div>
        <div v-if="result && result.total > PAGE_SIZE" class="gsearch-pager">
          <n-pagination
            :page="page"
            :item-count="result.total"
            :page-size="PAGE_SIZE"
            :page-slot="7"
            show-quick-jumper
            @update:page="onPageChange"
          />
        </div>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <span class="gsearch-foot-hint">双击文件直接打开；双击文件夹在 WinFile 中进入</span>
        <n-button @click="close">关闭</n-button>
      </div>
    </template>
  </n-modal>
  <div
    v-if="hoverPreview"
    class="thumb-hover-card gsearch-thumb-card"
    :style="thumbHoverStyle"
  >
    <img
      v-if="thumbHoverUrl"
      :src="thumbHoverUrl"
      class="thumb-hover-img"
      alt=""
      draggable="false"
    />
    <div v-else class="thumb-hover-loading"><n-spin size="small" /></div>
    <div class="thumb-hover-name">{{ hoverPreview.name }}</div>
  </div>
</template>

<script setup lang="ts">
import { computed, h, nextTick, onBeforeUnmount, onMounted, ref, watch, type CSSProperties } from 'vue';
import {
  NButton,
  NCheckbox,
  NDataTable,
  NEmpty,
  NIcon,
  NInput,
  NInputNumber,
  NModal,
  NPagination,
  NRadioButton,
  NRadioGroup,
  NSelect,
  NSpin,
  NTooltip,
  type DataTableColumns,
  type InputInst,
} from 'naive-ui';
import { useUiStore } from '../stores/ui';
import { useSettingsStore } from '../stores/settings';
import { useActiveFs } from '../stores/pane';
import { api, extractError, pickDirectory } from '../services/api';
import { message } from '../services/feedback';
import { iconComponent } from '../icons';
import { formatDate, formatSize, isThumbnailable } from '../utils/format';
import { getThumbnail } from '../services/thumbnails';
import { parentPath } from '../utils/path';
import type { IndexEntry, IndexSearchResult, IndexStatus } from '../types';

const ui = useUiStore();
const settingsStore = useSettingsStore();
const fs = useActiveFs();
const unit1024 = computed(() => settingsStore.settings.unit1024);

const inputRef = ref<InputInst | null>(null);
const query = ref('');
const kind = ref('');
const extension = ref('');
const minMb = ref<number | null>(null);
const maxMb = ref<number | null>(null);
const modifiedRange = ref<'any' | 'today' | '7d' | '30d' | '1y'>('any');
const sort = ref<'relevance' | 'name' | 'size' | 'modified'>('relevance');
const includeHidden = ref(false);
const status = ref<IndexStatus | null>(null);
const result = ref<IndexSearchResult | null>(null);
const searching = ref(false);
const page = ref(1);
const PAGE_SIZE = 100;
const totalPages = computed(() =>
  Math.max(1, Math.ceil((result.value?.total || 0) / PAGE_SIZE))
);
let pollTimer: ReturnType<typeof setInterval> | undefined;
let searchToken = 0;

const modifiedOptions = [
  { label: '任意时间', value: 'any' },
  { label: '今天', value: 'today' },
  { label: '最近 7 天', value: '7d' },
  { label: '最近 30 天', value: '30d' },
  { label: '最近一年', value: '1y' },
];

const sortOptions = [
  { label: '相关度', value: 'relevance' },
  { label: '名称', value: 'name' },
  { label: '大小', value: 'size' },
  { label: '修改时间', value: 'modified' },
];

const activeQuery = computed(() => query.value.trim().length > 0);
const hasFilters = computed(
  () =>
    kind.value !== '' ||
    extension.value.trim() !== '' ||
    minMb.value != null ||
    maxMb.value != null ||
    modifiedRange.value !== 'any'
);
const rootsText = computed(() => (status.value?.roots || []).join(', ') || '默认');

function shortPath(p: string): string {
  if (p.length <= 64) return p;
  return '…' + p.slice(p.length - 63);
}

function modifiedAfterMs(): number | null {
  const now = new Date();
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  switch (modifiedRange.value) {
    case 'today':
      return startOfToday;
    case '7d':
      return Date.now() - 7 * 86400_000;
    case '30d':
      return Date.now() - 30 * 86400_000;
    case '1y':
      return Date.now() - 365 * 86400_000;
    default:
      return null;
  }
}

async function runSearch() {
  if (!status.value?.ready) return;
  if (!activeQuery.value && !hasFilters.value) {
    result.value = null;
    searching.value = false;
    return;
  }
  hideHoverPreview();
  const token = ++searchToken;
  searching.value = true;
  try {
    const res = await api.indexSearch({
      query: query.value,
      kind: kind.value,
      extension: extension.value,
      minSize: minMb.value != null ? Math.round(minMb.value * 1024 * 1024) : null,
      maxSize: maxMb.value != null ? Math.round(maxMb.value * 1024 * 1024) : null,
      modifiedAfter: modifiedAfterMs(),
      includeHidden: includeHidden.value,
      sort: sort.value,
      limit: PAGE_SIZE,
      offset: Math.max(0, (page.value - 1) * PAGE_SIZE),
    });
    if (token !== searchToken) return;
    result.value = res;
    const maxPage = Math.max(1, Math.ceil(res.total / PAGE_SIZE));
    if (page.value > maxPage) page.value = maxPage;
  } catch (e) {
    if (token !== searchToken) return;
    message.error(extractError(e));
  } finally {
    if (token === searchToken) searching.value = false;
  }
}

function submitSearch() {
  if (searching.value) return;
  page.value = 1;
  void runSearch();
}

function onPageChange(p: number) {
  if (p === page.value) return;
  page.value = p;
  void runSearch();
}

function resetSearch() {
  searchToken++;
  searching.value = false;
  query.value = '';
  kind.value = '';
  extension.value = '';
  minMb.value = null;
  maxMb.value = null;
  modifiedRange.value = 'any';
  sort.value = 'relevance';
  includeHidden.value = false;
  page.value = 1;
  result.value = null;
  hideHoverPreview();
}

async function refreshStatus() {
  try {
    status.value = await api.indexStatus();
  } catch {
    // ignore
  }
}

function startPolling() {
  if (pollTimer) clearInterval(pollTimer);
  pollTimer = setInterval(async () => {
    if (!ui.globalSearchVisible) return;
    const wasBuilding = status.value?.building;
    await refreshStatus();
    if (wasBuilding && !status.value?.building) {
      await refreshStatus();
    }
  }, 600);
}

function stopPolling() {
  if (pollTimer) {
    clearInterval(pollTimer);
    pollTimer = undefined;
  }
}

async function rebuildDefault() {
  try {
    await api.indexRebuild(null, includeHidden.value);
    await refreshStatus();
  } catch (e) {
    message.error(extractError(e));
  }
}

async function rebuildWithFolder() {
  const dir = await pickDirectory('选择要建立索引的文件夹');
  if (!dir) return;
  try {
    await api.indexRebuild(dir, includeHidden.value);
    await refreshStatus();
  } catch (e) {
    message.error(extractError(e));
  }
}

async function cancelBuild() {
  try {
    await api.indexCancel();
    await refreshStatus();
  } catch {
    // ignore
  }
}

async function locate(row: IndexEntry) {
  try {
    if (row.isDir) {
      await fs.navigate(row.path);
    } else {
      await fs.navigate(parentPath(row.path));
      fs.selectSingle(row.path);
    }
    close();
  } catch (e) {
    message.error(extractError(e));
  }
}

async function openEntry(row: IndexEntry) {
  if (row.isDir) {
    await locate(row);
    return;
  }
  try {
    await api.openPath(row.path);
  } catch (e) {
    message.error(extractError(e));
  }
}

function entryRowKey(row: IndexEntry) {
  return row.path;
}

const hoverPreview = ref<{
  path: string;
  name: string;
  left: number;
  top: number;
  bottom: number;
} | null>(null);
let hoverTimer: ReturnType<typeof setTimeout> | undefined;
const thumbHoverUrl = computed(() =>
  hoverPreview.value ? getThumbnail(hoverPreview.value.path, 512) : null
);
const thumbHoverStyle = computed<CSSProperties>(() => {
  const hp = hoverPreview.value;
  if (!hp) return {};
  const cardW = 380;
  const cardH = 310;
  const winW = typeof window !== 'undefined' ? window.innerWidth : 1200;
  const winH = typeof window !== 'undefined' ? window.innerHeight : 800;
  // 优先显示在图标上方/下方，避免盖住当前行的文件名
  let top = hp.top - cardH - 10;
  if (top < 8) top = hp.bottom + 10;
  if (top + cardH > winH - 8) top = Math.max(8, winH - cardH - 8);
  const left = Math.max(8, Math.min(hp.left, winW - cardW - 8));
  return { left: `${left}px`, top: `${top}px` };
});

function showHoverPreview(row: IndexEntry, e: MouseEvent) {
  if (!isThumbnailable({ isDir: row.isDir, extension: row.extension, name: row.name })) return;
  if (hoverTimer) clearTimeout(hoverTimer);
  const el = e.currentTarget as HTMLElement | null;
  const rect = el?.getBoundingClientRect();
  const left = rect ? rect.left : e.clientX;
  const top = rect ? rect.top : e.clientY;
  const bottom = rect ? rect.bottom : e.clientY + 20;
  hoverTimer = setTimeout(() => {
    hoverPreview.value = { path: row.path, name: row.name, left, top, bottom };
  }, 350);
}

function hideHoverPreview() {
  if (hoverTimer) clearTimeout(hoverTimer);
  hoverTimer = undefined;
  hoverPreview.value = null;
}

function rowProps(row: IndexEntry) {
  return {
    style: 'cursor: pointer',
    onDblclick: () => void openEntry(row),
  };
}

const columns: DataTableColumns<IndexEntry> = [
  {
    key: 'name',
    title: '名称',
    minWidth: 220,
    ellipsis: true,
    render: (row) =>
      h('span', { class: 'name-cell' }, [
        h(
          'span',
          {
            class: 'gsearch-icon-trigger',
            onMouseenter: (e: MouseEvent) => showHoverPreview(row, e),
            onMouseleave: () => hideHoverPreview(),
          },
          [
            h(NIcon, {
              size: 15,
              component: iconComponent(row.isDir ? 'folder' : 'file'),
              class: row.isDir ? 'ico-folder' : undefined,
            }),
          ]
        ),
        h(
          NTooltip,
          { placement: 'top-start', style: 'max-width: 620px' },
          {
            trigger: () =>
              h('span', { class: 'cell-text', title: row.name }, row.name),
            default: () =>
              h('div', { class: 'gsearch-tip' }, [
                h('div', { class: 'gsearch-tip-name' }, row.name),
                h('div', { class: 'gsearch-tip-path' }, row.path),
              ]),
          }
        ),
      ]),
  },
  {
    key: 'path',
    title: '路径',
    minWidth: 320,
    ellipsis: true,
    render: (row) =>
      h(NTooltip, { placement: 'top-start', style: 'max-width: 620px' }, {
        trigger: () =>
          h('span', { class: 'cell-text dim', title: parentPath(row.path) }, parentPath(row.path)),
        default: () => h('div', { class: 'gsearch-tip-path' }, parentPath(row.path)),
      }),
  },
  {
    key: 'size',
    title: '大小',
    width: 96,
    render: (row) => (row.isDir ? '—' : formatSize(row.size, unit1024.value)),
  },
  {
    key: 'modified',
    title: '修改时间',
    width: 145,
    render: (row) => formatDate(row.modified),
  },
  {
    key: 'actions',
    title: '操作',
    width: 128,
    render: (row) =>
      h('div', { style: 'display:flex;gap:4px' }, [
        h(
          NButton,
          { size: 'tiny', quaternary: true, onClick: () => void locate(row) },
          { default: () => '定位' }
        ),
        !row.isDir
          ? h(
              NButton,
              { size: 'tiny', quaternary: true, onClick: () => void openEntry(row) },
              { default: () => '打开' }
            )
          : null,
      ]),
  },
];

function close() {
  hideHoverPreview();
  ui.closeGlobalSearch();
}

watch(
  () => ui.globalSearchVisible,
  async (visible) => {
    if (!visible) {
      stopPolling();
      return;
    }
    await refreshStatus();
    if (status.value && !status.value.building && !status.value.ready) {
      try {
        await api.indexRebuild(null, false);
        await refreshStatus();
      } catch {
        // ignore
      }
    }
    startPolling();
    await nextTick();
    inputRef.value?.focus();
  }
);

watch(includeHidden, async (v) => {
  if (!v || !ui.globalSearchVisible) return;
  if (!status.value?.ready || status.value.building || status.value.includeHidden) return;
  message.info('正在包含隐藏文件重建索引…');
  try {
    const root = status.value.roots.length === 1 ? status.value.roots[0] : null;
    await api.indexRebuild(root, true);
    await refreshStatus();
  } catch {
    // ignore
  }
});

onMounted(() => {
  void refreshStatus();
});

onBeforeUnmount(() => {
  stopPolling();
  hideHoverPreview();
});
</script>

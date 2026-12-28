<template>
  <n-modal
    :show="ui.textCompare.visible"
    preset="card"
    title="文本对比"
    :style="{ width: 'min(1320px, 95vw)' }"
    :mask-closable="false"
    @update:show="(v: boolean) => !v && close()"
  >
    <div class="tcd-body">
      <div class="tcd-top">
        <div class="tcd-filebar">
          <div class="tcd-file">
            <span class="tcd-side-badge left">左侧</span>
            <span class="tcd-path" :title="left.path">{{ left.path || '（无路径）' }}</span>
            <span v-if="!leftExistsInitially" class="tcd-missing-tag">文件不存在</span>
            <span v-if="leftDirty" class="tcd-dirty">● 未保存</span>
            <n-button
              size="tiny"
              type="primary"
              :loading="savingSide === 'left'"
              :disabled="!leftDirty || readOnly || savingSide !== null || loading"
              @click="saveSide('left')"
            >
              保存左侧
            </n-button>
          </div>
          <div class="tcd-file">
            <span class="tcd-side-badge right">右侧</span>
            <span class="tcd-path" :title="right.path">{{ right.path || '（无路径）' }}</span>
            <span v-if="!rightExistsInitially" class="tcd-missing-tag">文件不存在</span>
            <span v-if="rightDirty" class="tcd-dirty">● 未保存</span>
            <n-button
              size="tiny"
              type="primary"
              :loading="savingSide === 'right'"
              :disabled="!rightDirty || readOnly || savingSide !== null || loading"
              @click="saveSide('right')"
            >
              保存右侧
            </n-button>
          </div>
        </div>

        <div class="tcd-toolbar">
          <div class="tcd-stats">
            <template v-if="loading">正在读取文件…</template>
            <template v-else-if="loadError">{{ loadError }}</template>
            <template v-else-if="diff.identical">
              <span class="tcd-identical">两侧内容一致</span>
            </template>
            <template v-else>
              <span class="tcd-stat-block">{{ statsBlockText }}</span>
              <span class="tcd-stat-left">{{ statsLeftText }}</span>
              <span class="tcd-stat-right">{{ statsRightText }}</span>
            </template>
          </div>
          <div class="tcd-nav">
            <n-button
              size="tiny"
              :disabled="!diff.blocks.length || loading"
              title="上一处差异"
              @click="gotoBlock(activeBlock - 1)"
            >
              上一处
            </n-button>
            <span class="tcd-nav-pos">
              {{ diff.blocks.length ? activeBlock + 1 : 0 }} / {{ diff.blocks.length }}
            </span>
            <n-button
              size="tiny"
              :disabled="!diff.blocks.length || loading"
              title="下一处差异"
              @click="gotoBlock(activeBlock + 1)"
            >
              下一处
            </n-button>
          </div>
          <n-checkbox v-model:checked="ignoreTrailingWhitespace" size="small">
            忽略行尾空白
          </n-checkbox>
          <n-checkbox v-model:checked="ignoreCase" size="small">忽略大小写</n-checkbox>
          <div class="tcd-spacer"></div>
          <n-button
            size="tiny"
            :disabled="!undoStack.length || loading"
            title="撤销上一次合并 (Cmd/Ctrl+Z)"
            @click="undoMerge"
          >
            撤销合并
          </n-button>
          <n-button
            size="tiny"
            :disabled="!canMergeAll"
            title="将右侧全部内容合并到左侧"
            @click="mergeAll('toLeft')"
          >
            ← 全部采用右侧
          </n-button>
          <n-button
            size="tiny"
            :disabled="!canMergeAll"
            title="将左侧全部内容合并到右侧"
            @click="mergeAll('toRight')"
          >
            全部采用左侧 →
          </n-button>
        </div>

        <n-alert v-if="readOnly && !loading && !loadError" type="warning" :bordered="false" class="tcd-alert">
          文件超过 5 MB，仅加载了前一部分内容，已禁用合并与保存，避免损坏原文件。
        </n-alert>
        <div v-if="onlyNewlineDiff && !loading && !loadError" class="tcd-eol-hint">
          {{ eolHintText }}
        </div>
      </div>

      <div class="tcd-diff-wrap" :style="{ height: diffAreaHeight + 'px' }">
        <div v-if="loading" class="tcd-state">
          <n-spin size="medium" />
          <span>正在读取文本内容…</span>
        </div>
        <div v-else-if="loadError" class="tcd-state error">
          <n-icon :size="20" :component="iconComponent('error')" />
          <span>{{ loadError }}</span>
        </div>
        <template v-else>
          <div v-if="!diff.rows.length" class="tcd-empty">
            <n-empty size="small" description="两侧文件均为空，没有可对比的内容" />
          </div>
          <div v-else ref="scrollerRef" class="tcd-scroll" @scroll="onScroll">
            <div class="tcd-spacer-box" :style="{ height: diff.rows.length * ROW_H + 'px' }"></div>
            <div class="tcd-rows" :style="rowsStyle">
              <div
                v-for="item in visibleRows"
                :key="item.index"
                class="tcd-row"
                :class="{
                  current: isCurrentBlockRow(item.index),
                  'is-delete': item.row.type === 'delete',
                  'is-insert': item.row.type === 'insert',
                  'is-replace': item.row.type === 'replace',
                }"
                :style="{ height: ROW_H + 'px' }"
              >
                <div class="tcd-ln left" :class="{ changed: item.row.leftChanged }">
                  {{ item.row.leftNo ?? '' }}
                </div>
                <div
                  class="tcd-code left"
                  :class="{
                    changed: item.row.leftChanged,
                    missing: item.row.leftLine === null,
                  }"
                  :title="item.row.leftLine ?? ''"
                  @wheel="onCodeWheel('left', $event)"
                >
                  <span
                    v-if="item.row.leftLine !== null"
                    class="tcd-code-content"
                    :style="leftCodeStyle"
                  >
                    <template v-if="item.leftSegs">
                      <span
                        v-for="(seg, si) in item.leftSegs"
                        :key="si"
                        :class="{ 'tcd-hl': seg.hl }"
                      >{{ seg.text }}</span>
                    </template>
                    <template v-else>{{ item.row.leftLine }}</template>
                  </span>
                </div>
                <div class="tcd-actions">
                  <template v-if="item.blockStart">
                    <button
                      class="tcd-merge-btn"
                      :disabled="readOnly || loading || savingSide !== null"
                      title="将此差异块合并到左侧（采用右侧内容）"
                      @click="applyBlock(item.blockStart.block, 'toLeft')"
                    >
                      <n-icon :size="13" :component="iconComponent('back')" />
                    </button>
                    <button
                      class="tcd-merge-btn"
                      :disabled="readOnly || loading || savingSide !== null"
                      title="将此差异块合并到右侧（采用左侧内容）"
                      @click="applyBlock(item.blockStart.block, 'toRight')"
                    >
                      <n-icon :size="13" :component="iconComponent('forward')" />
                    </button>
                  </template>
                </div>
                <div class="tcd-ln right" :class="{ changed: item.row.rightChanged }">
                  {{ item.row.rightNo ?? '' }}
                </div>
                <div
                  class="tcd-code right"
                  :class="{
                    changed: item.row.rightChanged,
                    missing: item.row.rightLine === null,
                  }"
                  :title="item.row.rightLine ?? ''"
                  @wheel="onCodeWheel('right', $event)"
                >
                  <span
                    v-if="item.row.rightLine !== null"
                    class="tcd-code-content"
                    :style="rightCodeStyle"
                  >
                    <template v-if="item.rightSegs">
                      <span
                        v-for="(seg, si) in item.rightSegs"
                        :key="si"
                        :class="{ 'tcd-hl': seg.hl }"
                      >{{ seg.text }}</span>
                    </template>
                    <template v-else>{{ item.row.rightLine }}</template>
                  </span>
                </div>
              </div>
            </div>
          </div>
          <div
            v-if="showHScroll"
            class="tcd-hscroll-row"
            :style="hScrollRowStyle"
          >
            <div></div>
            <div
              ref="leftHScrollRef"
              class="tcd-hscroll"
              @scroll="onHScroll('left', $event)"
            >
              <div
                class="tcd-hscroll-spacer"
                :style="{ width: leftContentW + 'px' }"
              ></div>
            </div>
            <div></div>
            <div></div>
            <div
              ref="rightHScrollRef"
              class="tcd-hscroll"
              @scroll="onHScroll('right', $event)"
            >
              <div
                class="tcd-hscroll-spacer"
                :style="{ width: rightContentW + 'px' }"
              ></div>
            </div>
          </div>
        </template>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer tcd-footer">
        <span class="tcd-foot-hint">
          双击文件夹对比中的文本文件可打开此视图；合并仅修改内存内容，点击“保存”才会写入磁盘。
        </span>
        <n-button @click="close">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import {
  NAlert,
  NButton,
  NCheckbox,
  NEmpty,
  NIcon,
  NModal,
  NSpin,
} from 'naive-ui';
import { useUiStore } from '../stores/ui';
import { api, extractError } from '../services/api';
import { dialog, message } from '../services/feedback';
import { iconComponent } from '../icons';
import { t, tf } from '../utils/i18n';
import { joinPath } from '../utils/path';
import {
  diffLines,
  inlineDiffSegments,
  mergeBlock,
  parseTextContent,
  serializeLines,
  type DiffBlock,
  type DiffRow,
  type InlineSegment,
  type TextMeta,
} from '../utils/textDiff';

const MAX_BYTES = 5_000_000;
const ROW_H = 22;
const LN_W = 46;
const ACTIONS_W = 48;
const CHAR_W = 7.5;
const H_SCROLL_H = 10;

interface SideState {
  path: string;
  exists: boolean;
  originalText: string;
  lines: string[];
  meta: TextMeta;
  truncated: boolean;
  saving: boolean;
}

interface UndoSnapshot {
  leftLines: string[];
  rightLines: string[];
  leftMeta: TextMeta;
  rightMeta: TextMeta;
}

interface BlockStart {
  block: DiffBlock;
  index: number;
}

interface VisibleRow {
  index: number;
  row: DiffRow;
  blockStart: BlockStart | null;
  leftSegs: InlineSegment[] | null;
  rightSegs: InlineSegment[] | null;
}

const ui = useUiStore();

function emptySide(path: string): SideState {
  return {
    path,
    exists: false,
    originalText: '',
    lines: [],
    meta: { eol: '\n', trailingNewline: false },
    truncated: false,
    saving: false,
  };
}

const left = ref<SideState>(emptySide(''));
const right = ref<SideState>(emptySide(''));
const leftExistsInitially = ref(false);
const rightExistsInitially = ref(false);
const loading = ref(false);
const loadError = ref('');
const savingSide = ref<'left' | 'right' | null>(null);
const ignoreTrailingWhitespace = ref(false);
const ignoreCase = ref(false);
const undoStack = ref<UndoSnapshot[]>([]);
const activeBlock = ref(0);

const scrollerRef = ref<HTMLElement | null>(null);
const leftHScrollRef = ref<HTMLElement | null>(null);
const rightHScrollRef = ref<HTMLElement | null>(null);
const leftScrollLeft = ref(0);
const rightScrollLeft = ref(0);
const scrollTop = ref(0);
const viewportH = ref(420);
const viewportW = ref(900);
const vScrollbarW = ref(0);
let scrollerObserver: ResizeObserver | null = null;
let observedEl: HTMLElement | null = null;
let metricsRaf = 0;
let loadToken = 0;

const target = computed(() => ui.textCompare);

function resolveSidePath(side: 'left' | 'right'): string {
  const t = target.value;
  const p = side === 'left' ? t.leftPath : t.rightPath;
  if (p) return p;
  const root = side === 'left' ? t.leftRoot : t.rightRoot;
  if (!root) return '';
  return joinPath(root, t.relativePath);
}

const diff = computed(() =>
  diffLines(left.value.lines, right.value.lines, {
    ignoreTrailingWhitespace: ignoreTrailingWhitespace.value,
    ignoreCase: ignoreCase.value,
  })
);

const readOnly = computed(() => left.value.truncated || right.value.truncated);

const leftDirty = computed(() => serializeSide(left.value) !== left.value.originalText);
const rightDirty = computed(() => serializeSide(right.value) !== right.value.originalText);

const onlyNewlineDiff = computed(
  () =>
    !loading.value &&
    !loadError.value &&
    diff.value.identical &&
    (left.value.exists || right.value.exists) &&
    serializeSide(left.value) !== serializeSide(right.value)
);

const canMergeAll = computed(
  () =>
    !readOnly.value &&
    !loading.value &&
    !loadError.value &&
    savingSide.value === null &&
    (!diff.value.identical || onlyNewlineDiff.value)
);

function isWideCodePoint(code: number): boolean {
  return (
    (code >= 0x1100 && code <= 0x115f) ||
    (code >= 0x2e80 && code <= 0xa4cf) ||
    (code >= 0xac00 && code <= 0xd7a3) ||
    (code >= 0xf900 && code <= 0xfaff) ||
    (code >= 0xfe30 && code <= 0xfe4f) ||
    (code >= 0xff00 && code <= 0xff60) ||
    (code >= 0xffe0 && code <= 0xffe6) ||
    (code >= 0x1f300 && code <= 0x1faff) ||
    (code >= 0x20000 && code <= 0x3fffd)
  );
}

function visualColumns(line: string): number {
  let w = 0;
  for (const ch of line) {
    if (ch === '\t') {
      w += 4 - (w % 4);
    } else {
      const code = ch.codePointAt(0) || 0;
      w += isWideCodePoint(code) ? 2 : 1;
    }
  }
  return w;
}

function maxVisualColumns(lines: string[]): number {
  let max = 0;
  for (const line of lines) {
    const w = visualColumns(line);
    if (w > max) max = w;
  }
  return max;
}

const maxLeftCols = computed(() => maxVisualColumns(left.value.lines));
const maxRightCols = computed(() => maxVisualColumns(right.value.lines));

// 左右两栏各自独立横向滚动，保证长行时左右两侧始终并排可见
const codeTrackW = computed(() =>
  Math.max(60, Math.floor((viewportW.value - LN_W * 2 - ACTIONS_W) / 2))
);
const leftContentW = computed(() =>
  Math.max(codeTrackW.value, Math.ceil(maxLeftCols.value * CHAR_W) + 24)
);
const rightContentW = computed(() =>
  Math.max(codeTrackW.value, Math.ceil(maxRightCols.value * CHAR_W) + 24)
);
const leftOverflow = computed(() => leftContentW.value > codeTrackW.value + 1);
const rightOverflow = computed(() => rightContentW.value > codeTrackW.value + 1);
const showHScroll = computed(() => leftOverflow.value || rightOverflow.value);

const rowsStyle = computed(() => ({
  transform: `translateY(${startRow.value * ROW_H}px)`,
}));

const leftCodeStyle = computed(() => ({
  transform: `translateX(${-leftScrollLeft.value}px)`,
}));
const rightCodeStyle = computed(() => ({
  transform: `translateX(${-rightScrollLeft.value}px)`,
}));
const hScrollRowStyle = computed(() => ({
  marginRight: `${vScrollbarW.value}px`,
}));

const diffAreaHeight = computed(() => {
  if (loading.value || loadError.value) return 190;
  const count = diff.value.rows.length;
  if (!count) return 170;
  // +2 为外层容器上下边框，避免刚好冒出 2px 的垂直滚动条
  return count * ROW_H + (showHScroll.value ? H_SCROLL_H : 0) + 2;
});

function serializeSide(s: SideState): string {
  return serializeLines(s.lines, s.meta);
}

function eolLabel(meta: TextMeta): string {
  return meta.eol === '\r\n' ? 'CRLF' : 'LF';
}

const statsBlockText = computed(() => `差异 ${diff.value.blocks.length} 处`);
const statsLeftText = computed(() => `左侧 ${diff.value.changedLeft} 行有变化`);
const statsRightText = computed(() => `右侧 ${diff.value.changedRight} 行有变化`);
const eolHintText = computed(
  () =>
    `两侧文本行内容一致，但换行符或末尾换行不同（左侧 ${eolLabel(left.value.meta)}，右侧 ${eolLabel(
      right.value.meta
    )}）。`
);

const blockStartMap = computed(() => {
  const map = new Map<number, BlockStart>();
  diff.value.blocks.forEach((block, index) => {
    map.set(block.startRow, { block, index });
  });
  return map;
});

const currentBlock = computed<DiffBlock | null>(() => {
  const blocks = diff.value.blocks;
  if (!blocks.length) return null;
  return blocks[Math.min(activeBlock.value, blocks.length - 1)] || null;
});

function isCurrentBlockRow(index: number): boolean {
  const b = currentBlock.value;
  return !!b && index >= b.startRow && index < b.endRow;
}

const startRow = computed(() => {
  if (!diff.value.rows.length) return 0;
  const first = Math.floor(scrollTop.value / ROW_H);
  return Math.max(0, Math.min(first - 8, diff.value.rows.length - 1));
});

const endRow = computed(() => {
  const rows = diff.value.rows.length;
  const last = Math.ceil((scrollTop.value + viewportH.value) / ROW_H);
  return Math.min(rows, last + 8);
});

const visibleRows = computed<VisibleRow[]>(() => {
  const rows = diff.value.rows;
  const out: VisibleRow[] = [];
  for (let i = startRow.value; i < endRow.value && i < rows.length; i++) {
    const row = rows[i];
    const blockStart = blockStartMap.value.get(i) || null;
    let leftSegs: InlineSegment[] | null = null;
    let rightSegs: InlineSegment[] | null = null;
    if (row.type === 'replace' && row.leftLine !== null && row.rightLine !== null) {
      const seg = inlineDiffSegments(row.leftLine, row.rightLine);
      leftSegs = seg.left;
      rightSegs = seg.right;
    }
    out.push({ index: i, row, blockStart, leftSegs, rightSegs });
  }
  return out;
});

function updateScrollerMetrics(el: HTMLElement) {
  viewportH.value = el.clientHeight || 420;
  viewportW.value = el.clientWidth || 900;
  vScrollbarW.value = Math.max(0, el.offsetWidth - el.clientWidth);
}

function scheduleMetricsSync() {
  if (metricsRaf) cancelAnimationFrame(metricsRaf);
  metricsRaf = requestAnimationFrame(() => {
    metricsRaf = 0;
    if (scrollerRef.value) updateScrollerMetrics(scrollerRef.value);
  });
}

function onScroll(e: Event) {
  const el = e.target as HTMLElement;
  scrollTop.value = el.scrollTop;
  updateScrollerMetrics(el);
}

function observeScroller() {
  const el = scrollerRef.value;
  if (!el) return;
  if (observedEl === el) {
    updateScrollerMetrics(el);
    scheduleMetricsSync();
    return;
  }
  scrollerObserver?.disconnect();
  observedEl = el;
  updateScrollerMetrics(el);
  scheduleMetricsSync();
  scrollerObserver = new ResizeObserver(() => {
    if (scrollerRef.value) updateScrollerMetrics(scrollerRef.value);
  });
  scrollerObserver.observe(el);
}

function sideMaxScroll(side: 'left' | 'right'): number {
  return side === 'left'
    ? Math.max(0, leftContentW.value - codeTrackW.value)
    : Math.max(0, rightContentW.value - codeTrackW.value);
}

function setHScroll(side: 'left' | 'right', value: number, syncProxy = false) {
  const next = Math.min(sideMaxScroll(side), Math.max(0, value));
  if (side === 'left') leftScrollLeft.value = next;
  else rightScrollLeft.value = next;
  if (syncProxy) {
    const el = side === 'left' ? leftHScrollRef.value : rightHScrollRef.value;
    if (el && Math.abs(el.scrollLeft - next) > 0.5) el.scrollLeft = next;
  }
}

function onHScroll(side: 'left' | 'right', e: Event) {
  const el = e.target as HTMLElement;
  if (side === 'left') leftScrollLeft.value = el.scrollLeft;
  else rightScrollLeft.value = el.scrollLeft;
}

function onCodeWheel(side: 'left' | 'right', e: WheelEvent) {
  const useX = Math.abs(e.deltaX) > Math.abs(e.deltaY);
  const delta = useX ? e.deltaX : e.shiftKey ? e.deltaY : 0;
  if (!delta) return;
  const max = sideMaxScroll(side);
  if (max <= 0) return;
  const cur = side === 'left' ? leftScrollLeft.value : rightScrollLeft.value;
  const next = Math.min(max, Math.max(0, cur + delta));
  if (next === cur) return;
  e.preventDefault();
  setHScroll(side, next, true);
}

watch([leftContentW, rightContentW, codeTrackW], async () => {
  await nextTick();
  scheduleMetricsSync();
  setHScroll('left', leftScrollLeft.value, true);
  setHScroll('right', rightScrollLeft.value, true);
});

function scrollToBlock(index: number) {
  const el = scrollerRef.value;
  const blocks = diff.value.blocks;
  if (!el || !blocks.length) return;
  const b = blocks[Math.max(0, Math.min(index, blocks.length - 1))];
  const blockHeight = (b.endRow - b.startRow) * ROW_H;
  const before = Math.round((el.clientHeight - Math.min(blockHeight, el.clientHeight)) / 2);
  const top = Math.max(0, b.startRow * ROW_H - before);
  el.scrollTop = top;
  scrollTop.value = top;
}

function gotoBlock(index: number) {
  const blocks = diff.value.blocks;
  if (!blocks.length) return;
  const next = ((index % blocks.length) + blocks.length) % blocks.length;
  activeBlock.value = next;
  nextTick(() => scrollToBlock(next));
}

function afterDiffChanged() {
  const len = diff.value.blocks.length;
  if (!len) {
    activeBlock.value = 0;
    return;
  }
  if (activeBlock.value >= len) activeBlock.value = len - 1;
  nextTick(() => scrollToBlock(activeBlock.value));
}

function pushUndo() {
  undoStack.value.push({
    leftLines: left.value.lines.slice(),
    rightLines: right.value.lines.slice(),
    leftMeta: { ...left.value.meta },
    rightMeta: { ...right.value.meta },
  });
  if (undoStack.value.length > 100) undoStack.value.shift();
}

function applyBlock(block: DiffBlock, direction: 'toRight' | 'toLeft') {
  if (readOnly.value || savingSide.value !== null) return;
  pushUndo();
  if (direction === 'toRight') {
    if (right.value.originalText === '' && left.value.lines.length > 0) {
      right.value.meta = { ...left.value.meta };
    }
  } else if (left.value.originalText === '' && right.value.lines.length > 0) {
    left.value.meta = { ...right.value.meta };
  }
  const merged = mergeBlock(left.value.lines, right.value.lines, block, direction);
  left.value.lines = merged.left;
  right.value.lines = merged.right;
  afterDiffChanged();
}

function undoMerge() {
  const snap = undoStack.value.pop();
  if (!snap) return;
  left.value.lines = snap.leftLines.slice();
  right.value.lines = snap.rightLines.slice();
  left.value.meta = { ...snap.leftMeta };
  right.value.meta = { ...snap.rightMeta };
  afterDiffChanged();
}

function mergeAll(direction: 'toRight' | 'toLeft') {
  if (!canMergeAll.value) return;
  const targetName = direction === 'toRight' ? '右侧' : '左侧';
  const sourceName = direction === 'toRight' ? '左侧' : '右侧';
  dialog.warning({
    title: tf('全部采用{side}', { side: t(sourceName) }),
    content: tf(
      '确定将{source}的全部内容合并到{target}吗？合并结果需要点击“保存{target}”后才会写入磁盘。',
      { source: t(sourceName), target: t(targetName) }
    ),
    positiveText: t('合并'),
    negativeText: t('取消'),
    onPositiveClick: () => {
      pushUndo();
      if (direction === 'toRight') {
        right.value.lines = left.value.lines.slice();
        right.value.meta = { ...left.value.meta };
      } else {
        left.value.lines = right.value.lines.slice();
        left.value.meta = { ...right.value.meta };
      }
      activeBlock.value = 0;
      nextTick(() => {
        if (scrollerRef.value) scrollerRef.value.scrollTop = 0;
        scrollTop.value = 0;
      });
      message.success(
        tf('已将{source}内容合并到{target}，请记得保存', {
          source: t(sourceName),
          target: t(targetName),
        })
      );
    },
  });
}

async function saveSide(side: 'left' | 'right') {
  const s = side === 'left' ? left.value : right.value;
  if (!s.path) {
    message.error(t('没有可保存的文件路径'));
    return;
  }
  if (readOnly.value) {
    message.warning(t('文件过大已被截断，无法保存'));
    return;
  }
  if (savingSide.value !== null) return;
  const text = serializeSide(s);
  savingSide.value = side;
  try {
    await api.writeTextFile(s.path, text);
    s.originalText = text;
    s.exists = true;
    s.truncated = false;
    if (side === 'left') leftExistsInitially.value = true;
    else rightExistsInitially.value = true;
    message.success(tf('已保存{side}文件', { side: t(side === 'left' ? '左侧' : '右侧') }));
    window.dispatchEvent(new CustomEvent('winfile-compare-refresh'));
  } catch (e) {
    message.error(extractError(e));
  } finally {
    savingSide.value = null;
  }
}

async function loadContent() {
  const token = ++loadToken;
  const t = ui.textCompare;
  if (!t.visible) return;
  loading.value = true;
  loadError.value = '';
  undoStack.value = [];
  activeBlock.value = 0;
  scrollTop.value = 0;
  leftScrollLeft.value = 0;
  rightScrollLeft.value = 0;
  if (leftHScrollRef.value) leftHScrollRef.value.scrollLeft = 0;
  if (rightHScrollRef.value) rightHScrollRef.value.scrollLeft = 0;
  ignoreTrailingWhitespace.value = false;
  ignoreCase.value = false;

  const lp = resolveSidePath('left');
  const rp = resolveSidePath('right');
  left.value = emptySide(lp);
  right.value = emptySide(rp);
  leftExistsInitially.value = false;
  rightExistsInitially.value = false;

  try {
    const [lres, rres] = await Promise.all([
      t.leftPath ? api.readTextPreview(t.leftPath, MAX_BYTES) : Promise.resolve(null),
      t.rightPath ? api.readTextPreview(t.rightPath, MAX_BYTES) : Promise.resolve(null),
    ]);
    if (token !== loadToken) return;
    if (lres?.binary || rres?.binary) {
      loadError.value = '该文件不是文本文件，无法进行文本对比';
      return;
    }
    if (lres) {
      const parsed = parseTextContent(lres.content);
      left.value = {
        path: lp,
        exists: true,
        originalText: lres.content,
        lines: parsed.lines,
        meta: parsed.meta,
        truncated: lres.truncated,
        saving: false,
      };
      leftExistsInitially.value = true;
    } else if (rres) {
      // 左侧缺失时沿用右侧换行格式，首次保存更自然
      const parsed = parseTextContent(rres.content);
      left.value.meta = { ...parsed.meta };
    }
    if (rres) {
      const parsed = parseTextContent(rres.content);
      right.value = {
        path: rp,
        exists: true,
        originalText: rres.content,
        lines: parsed.lines,
        meta: parsed.meta,
        truncated: rres.truncated,
        saving: false,
      };
      rightExistsInitially.value = true;
    } else if (lres) {
      const parsed = parseTextContent(lres.content);
      right.value.meta = { ...parsed.meta };
    }
    await nextTick();
    observeScroller();
    if (diff.value.blocks.length) {
      activeBlock.value = 0;
      nextTick(() => scrollToBlock(0));
    }
  } catch (e) {
    if (token !== loadToken) return;
    loadError.value = extractError(e);
  } finally {
    if (token === loadToken) loading.value = false;
  }
}

function forceClose() {
  loadToken++;
  loading.value = false;
  ui.closeTextCompare();
}

function close() {
  if (leftDirty.value || rightDirty.value) {
    dialog.warning({
      title: t('有未保存的更改'),
      content: t('左侧或右侧文件有未保存的更改，确定关闭并放弃这些更改吗？'),
      positiveText: t('放弃并关闭'),
      negativeText: t('继续编辑'),
      onPositiveClick: () => {
        forceClose();
      },
    });
    return;
  }
  forceClose();
}

watch(
  () => [ui.textCompare.visible, ui.textCompare.leftPath, ui.textCompare.rightPath, ui.textCompare.relativePath] as const,
  ([visible]) => {
    if (visible) void loadContent();
    else loadToken++;
  },
  { immediate: true }
);

watch(
  () => diff.value.rows.length,
  async () => {
    await nextTick();
    observeScroller();
    scheduleMetricsSync();
  }
);

function onWindowKeydown(e: KeyboardEvent) {
  if (!ui.textCompare.visible || e.isComposing) return;
  if (!(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey) return;
  if (e.key.toLowerCase() !== 'z') return;
  const t = e.target as HTMLElement | null;
  if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
  // 确认对话框打开时不撤销合并
  if (document.querySelector('.n-dialog')) return;
  if (!undoStack.value.length) return;
  e.preventDefault();
  e.stopPropagation();
  undoMerge();
}

onMounted(() => {
  window.addEventListener('keydown', onWindowKeydown, true);
});

onBeforeUnmount(() => {
  loadToken++;
  if (metricsRaf) cancelAnimationFrame(metricsRaf);
  window.removeEventListener('keydown', onWindowKeydown, true);
  scrollerObserver?.disconnect();
  scrollerObserver = null;
});
</script>

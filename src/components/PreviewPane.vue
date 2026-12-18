<template>
  <div class="preview-pane" :style="{ width: width + 'px' }">
    <div class="preview-resizer" title="拖动调整宽度" @mousedown.prevent="startResize"></div>
    <div class="preview-header">
      <span class="preview-title">预览</span>
      <button class="preview-close" title="关闭预览" @click="settingsStore.settings.previewVisible = false">
        <n-icon :size="14" :component="iconComponent('dismiss')" />
      </button>
    </div>
    <div class="preview-body">
      <div v-if="!row" class="preview-empty">
        <n-empty size="small" description="选择单个文件以预览" />
      </div>
      <template v-else>
        <div class="preview-name" :title="row.path">{{ row.name }}</div>
        <div class="preview-meta">
          {{ typeLabel(row) }}
          <template v-if="!row.isDir"> · {{ formatSize(row.size, settingsStore.settings.unit1024) }}</template>
          <template v-if="row.modified"> · {{ formatDate(row.modified) }}</template>
        </div>

        <div class="preview-content">
          <template v-if="row.isDir">
            <div class="preview-generic">
              <n-icon :size="64" :component="iconComponent('folder')" class="ico-folder" />
              <div class="preview-generic-name">{{ row.name }}</div>
              <div class="preview-generic-meta">文件夹</div>
            </div>
          </template>

          <template v-else-if="kind === 'image' && assetUrl">
            <div class="preview-media-wrap">
              <img
                :src="assetUrl"
                class="preview-image"
                :style="imageStyle"
                :alt="row.name"
                draggable="false"
              />
            </div>
            <div class="preview-image-tools">
              <n-button size="tiny" @click="zoomOut">－</n-button>
              <span class="preview-zoom">{{ Math.round(zoom * 100) }}%</span>
              <n-button size="tiny" @click="zoomIn">＋</n-button>
              <n-button size="tiny" @click="zoom = 1">适应</n-button>
              <n-button size="tiny" @click="rotate = (rotate + 90) % 360">旋转</n-button>
            </div>
          </template>

          <template v-else-if="kind === 'video' && assetUrl">
            <video :src="assetUrl" controls class="preview-video" />
          </template>

          <template v-else-if="kind === 'audio' && assetUrl">
            <div class="preview-generic">
              <n-icon :size="64" :component="iconComponent('audio')" class="ico-audio" />
              <audio :src="assetUrl" controls class="preview-audio" />
            </div>
          </template>

          <template v-else-if="kind === 'pdf' && assetUrl">
            <iframe :src="assetUrl" class="preview-pdf" title="PDF 预览" />
          </template>

          <template v-else-if="kind === 'markdown'">
            <div v-if="textLoading" class="preview-status"><n-spin size="small" /> 加载中…</div>
            <div v-else-if="textError" class="preview-status">{{ textError }}</div>
            <div v-else class="preview-markdown" v-html="renderedMarkdown"></div>
            <div v-if="textTruncated" class="preview-note">文件较大，仅显示前一部分内容</div>
          </template>

          <template v-else-if="kind === 'text'">
            <div v-if="textLoading" class="preview-status"><n-spin size="small" /> 加载中…</div>
            <div v-else-if="textError" class="preview-status">{{ textError }}</div>
            <pre v-else class="preview-text">{{ textContent }}</pre>
            <div v-if="textTruncated" class="preview-note">文件较大，仅显示前一部分内容</div>
          </template>

          <template v-else>
            <div class="preview-generic">
              <n-icon
                :size="64"
                :component="iconComponent(iconKey(row))"
                :class="'ico-' + iconKey(row)"
              />
              <div class="preview-generic-name">{{ row.name }}</div>
              <div class="preview-generic-meta">{{ typeLabel(row) }}</div>
              <n-button size="small" @click="fs.quickLook(row.path)">快速预览 (空格)</n-button>
            </div>
          </template>
        </div>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch, type CSSProperties } from 'vue';
import { NButton, NEmpty, NIcon, NSpin } from 'naive-ui';
import { marked } from 'marked';
import DOMPurify from 'dompurify';
import { api, extractError, fileAssetUrl } from '../services/api';
import { useActiveFs } from '../stores/pane';
import { useSettingsStore } from '../stores/settings';
import { iconComponent } from '../icons';
import { formatDate, formatSize, iconKey, typeLabel } from '../utils/format';
import { TRASH_PATH } from '../utils/path';

const fs = useActiveFs();
const settingsStore = useSettingsStore();
const width = computed(() => settingsStore.settings.previewWidth);

const IMAGE_EXTS = new Set([
  'png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'svg', 'ico', 'heic', 'heif', 'avif', 'tif', 'tiff',
]);
const VIDEO_EXTS = new Set(['mp4', 'mov', 'm4v', 'avi', 'mkv', 'webm']);
const AUDIO_EXTS = new Set(['mp3', 'wav', 'flac', 'm4a', 'aac', 'ogg']);
const TEXT_EXTS = new Set([
  'txt', 'log', 'json', 'js', 'mjs', 'cjs', 'ts', 'tsx', 'jsx', 'vue', 'css', 'scss', 'less',
  'html', 'htm', 'xml', 'yml', 'yaml', 'toml', 'ini', 'conf', 'cfg', 'sh', 'zsh', 'bash', 'py',
  'rs', 'go', 'java', 'c', 'h', 'cpp', 'hpp', 'cs', 'php', 'rb', 'sql', 'csv', 'tsv', 'lock',
  'gitignore', 'env', 'dockerfile', 'makefile',
]);
const MARKDOWN_EXTS = new Set(['md', 'markdown', 'mdown']);

const row = computed(() => {
  const t = fs.activeTab;
  if (!t || t.path === TRASH_PATH) return null;
  if (t.selected.length !== 1) return null;
  const path = t.selected[0];
  return fs.displayRows.find((r) => r.path === path) || null;
});

function extOf(name: string): string {
  const idx = name.lastIndexOf('.');
  return idx > 0 ? name.slice(idx + 1).toLowerCase() : name.toLowerCase();
}

const kind = computed(() => {
  const r = row.value;
  if (!r) return 'none';
  if (r.isDir) return 'dir';
  const ext = r.extension || extOf(r.name);
  if (IMAGE_EXTS.has(ext)) return 'image';
  if (VIDEO_EXTS.has(ext)) return 'video';
  if (AUDIO_EXTS.has(ext)) return 'audio';
  if (ext === 'pdf') return 'pdf';
  if (MARKDOWN_EXTS.has(ext)) return 'markdown';
  if (TEXT_EXTS.has(ext)) return 'text';
  return 'other';
});

const assetUrl = computed(() => {
  if (!row.value) return '';
  try {
    return fileAssetUrl(row.value.path);
  } catch {
    return '';
  }
});

// 图片缩放/旋转
const zoom = ref(1);
const rotate = ref(0);
const imageStyle = computed<CSSProperties>(() => ({
  transform: `scale(${zoom.value}) rotate(${rotate.value}deg)`,
  transformOrigin: 'center center',
}));
function zoomIn() {
  zoom.value = Math.min(5, Math.round((zoom.value + 0.25) * 100) / 100);
}
function zoomOut() {
  zoom.value = Math.max(0.25, Math.round((zoom.value - 0.25) * 100) / 100);
}

// 文本 / Markdown 预览
const textContent = ref('');
const textLoading = ref(false);
const textError = ref('');
const textTruncated = ref(false);
let textToken = 0;

const renderedMarkdown = computed(() => {
  try {
    const html = marked.parse(textContent.value || '', { async: false }) as string;
    return DOMPurify.sanitize(html);
  } catch {
    return '';
  }
});

async function loadText(path: string) {
  const token = ++textToken;
  textLoading.value = true;
  textError.value = '';
  textContent.value = '';
  textTruncated.value = false;
  try {
    const res = await api.readTextPreview(path, 300_000);
    if (token !== textToken) return;
    if (res.binary) {
      textError.value = '该文件看起来不是文本文件，无法预览';
      return;
    }
    textContent.value = res.content;
    textTruncated.value = res.truncated;
  } catch (e) {
    if (token !== textToken) return;
    textError.value = extractError(e);
  } finally {
    if (token === textToken) textLoading.value = false;
  }
}

watch(
  () => [row.value?.path || '', kind.value] as const,
  ([, k]) => {
    zoom.value = 1;
    rotate.value = 0;
    textToken++;
    textLoading.value = false;
    textError.value = '';
    textContent.value = '';
    textTruncated.value = false;
    if (row.value && (k === 'text' || k === 'markdown')) {
      loadText(row.value.path);
    }
  }
);

function startResize(e: MouseEvent) {
  const startX = e.clientX;
  const startW = settingsStore.settings.previewWidth;
  const onMove = (ev: MouseEvent) => {
    settingsStore.settings.previewWidth = Math.min(
      640,
      Math.max(220, startW - (ev.clientX - startX))
    );
  };
  const onUp = () => {
    window.removeEventListener('mousemove', onMove);
    window.removeEventListener('mouseup', onUp);
  };
  window.addEventListener('mousemove', onMove);
  window.addEventListener('mouseup', onUp);
}
</script>
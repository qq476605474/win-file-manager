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
          <template v-if="fetchLoading">
            <div class="preview-status"><n-spin size="small" /> 正在读取远程文件…</div>
          </template>
          <template v-else-if="fetchError">
            <div class="preview-status">{{ fetchError }}</div>
          </template>
          <template v-else>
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

          <template v-else-if="kind === 'office'">
            <div v-if="officeLoading" class="preview-status"><n-spin size="small" /> 正在读取文档…</div>
            <div v-else-if="officeError" class="preview-status">{{ officeError }}</div>
            <pre v-else class="preview-text preview-office">{{ officeContent }}</pre>
            <div v-if="officeTruncated" class="preview-note">文档较大，仅显示前一部分内容</div>
          </template>

          <template v-else-if="kind === 'font'">
            <div v-if="fontLoading" class="preview-status"><n-spin size="small" /> 正在加载字体…</div>
            <div v-else class="preview-font-wrap">
              <div class="preview-font-sample" :style="{ fontFamily: fontFamily }">
                Aa Bb Cc
              </div>
              <div class="preview-font-sample" :style="{ fontFamily: fontFamily }">
                WinFile 文件管理器 0123456789
              </div>
              <div class="preview-font-sample small" :style="{ fontFamily: fontFamily }">
                The quick brown fox jumps over the lazy dog.
              </div>
              <div class="preview-font-name">{{ row.name }}</div>
            </div>
          </template>

          <template v-else-if="kind === 'hex'">
            <div v-if="hexLoading" class="preview-status"><n-spin size="small" /> 加载中…</div>
            <div v-else-if="hexError" class="preview-status">{{ hexError }}</div>
            <pre v-else class="preview-text preview-hex">{{ hexContent }}</pre>
            <div v-if="hexTruncated" class="preview-note">
              仅显示前 32 KB 的十六进制内容
            </div>
            <div class="preview-hex-action">
              <n-button size="small" @click="fs.quickLook(row.path)">快速预览 (空格)</n-button>
            </div>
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
          </template>
        </div>

        <div v-if="metaItems.length" class="preview-meta-section">
          <div class="preview-meta-title">媒体信息</div>
          <div v-for="(m, i) in metaItems" :key="i" class="preview-meta-row">
            <span class="preview-meta-label">{{ m.label }}</span>
            <span class="preview-meta-value" :title="m.value">{{ m.value }}</span>
          </div>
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
import { isRemotePath, parseRemotePath } from '../utils/remote';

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
const OFFICE_EXTS = new Set(['docx', 'xlsx', 'pptx']);
const FONT_EXTS = new Set(['ttf', 'otf', 'ttc', 'woff', 'woff2']);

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
  if (OFFICE_EXTS.has(ext)) return 'office';
  if (FONT_EXTS.has(ext)) return 'font';
  return 'hex';
});

// 远程文件先下载到缓存，再按本地文件预览
const localFetched = ref('');
const fetchLoading = ref(false);
const fetchError = ref('');
let fetchToken = 0;

const effectivePath = computed(() => {
  const r = row.value;
  if (!r) return '';
  return isRemotePath(r.path) ? localFetched.value : r.path;
});

const assetUrl = computed(() => {
  if (!effectivePath.value) return '';
  try {
    return fileAssetUrl(effectivePath.value);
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
  async ([path, k]) => {
    zoom.value = 1;
    rotate.value = 0;
    textToken++;
    textLoading.value = false;
    textError.value = '';
    textContent.value = '';
    textTruncated.value = false;
    officeLoading.value = false;
    officeError.value = '';
    officeContent.value = '';
    officeTruncated.value = false;
    hexLoading.value = false;
    hexError.value = '';
    hexContent.value = '';
    hexTruncated.value = false;
    metaItems.value = [];
    localFetched.value = '';
    fetchLoading.value = false;
    fetchError.value = '';
    if (!row.value || !path) return;
    if (row.value.isDir) return;
    const token = ++fetchToken;
    let target = path;
    if (isRemotePath(path)) {
      const rp = parseRemotePath(path);
      if (!rp) {
        fetchError.value = '无效的远程路径';
        return;
      }
      fetchLoading.value = true;
      try {
        target = await api.remoteFetchTemp(rp.connectionId, rp.path);
        if (token !== fetchToken) return;
        localFetched.value = target;
      } catch (e) {
        if (token !== fetchToken) return;
        fetchError.value = extractError(e);
        fetchLoading.value = false;
        return;
      }
      if (token !== fetchToken) return;
      fetchLoading.value = false;
    }
    if (k === 'text' || k === 'markdown') loadText(target);
    else if (k === 'office') loadOffice(target);
    else if (k === 'hex') loadHex(target);
    else if (k === 'font') loadFont(fileAssetUrl(target));
    loadMeta(target, k);
  }
);

// Office 文档预览
const officeContent = ref('');
const officeLoading = ref(false);
const officeError = ref('');
const officeTruncated = ref(false);

async function loadOffice(path: string) {
  officeLoading.value = true;
  officeError.value = '';
  officeContent.value = '';
  officeTruncated.value = false;
  try {
    const res = await api.readOfficePreview(path);
    officeContent.value = res.content || '（文档内容为空）';
    officeTruncated.value = res.truncated;
  } catch (e) {
    officeError.value = extractError(e);
  } finally {
    officeLoading.value = false;
  }
}

// 十六进制预览
const hexContent = ref('');
const hexLoading = ref(false);
const hexError = ref('');
const hexTruncated = ref(false);

async function loadHex(path: string) {
  hexLoading.value = true;
  hexError.value = '';
  hexContent.value = '';
  hexTruncated.value = false;
  try {
    const res = await api.readHexPreview(path, 32 * 1024);
    hexContent.value = res.content || '（文件为空）';
    hexTruncated.value = res.truncated;
  } catch (e) {
    hexError.value = extractError(e);
  } finally {
    hexLoading.value = false;
  }
}

// 字体预览
const fontFamily = 'FMPreviewFont';
const fontLoading = ref(false);

async function loadFont(url: string) {
  fontLoading.value = true;
  try {
    const face = new FontFace(fontFamily, `url("${url}")`);
    const loaded = await face.load();
    document.fonts.add(loaded);
  } catch {
    // 字体加载失败时仍展示默认字体的示例文本
  } finally {
    fontLoading.value = false;
  }
}

// 媒体元数据
const metaItems = ref<{ label: string; value: string }[]>([]);

async function loadMeta(path: string, k: string) {
  metaItems.value = [];
  if (!['image', 'video', 'audio', 'pdf'].includes(k)) return;
  try {
    metaItems.value = await api.mediaMetadata(path);
  } catch {
    metaItems.value = [];
  }
}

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
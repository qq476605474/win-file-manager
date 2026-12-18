import type { Entry } from '../types';

export function formatSize(bytes: number, base1024 = true): string {
  if (!Number.isFinite(bytes) || bytes < 0) return '-';
  if (bytes < (base1024 ? 1024 : 1000)) return `${bytes} B`;
  const base = base1024 ? 1024 : 1000;
  const units = ['KB', 'MB', 'GB', 'TB', 'PB'];
  let value = bytes / base;
  let idx = 0;
  while (value >= base && idx < units.length - 1) {
    value /= base;
    idx++;
  }
  let text: string;
  if (value >= 100) text = value.toFixed(0);
  else if (value >= 10) text = value.toFixed(1);
  else text = value.toFixed(2);
  return `${text} ${units[idx]}`;
}

export function formatSpeed(bytesPerSec: number, base1024 = true): string {
  if (!Number.isFinite(bytesPerSec) || bytesPerSec <= 0) return '0 B/s';
  return `${formatSize(bytesPerSec, base1024)}/s`;
}

function pad(n: number): string {
  return n < 10 ? `0${n}` : `${n}`;
}

export function formatDate(ms: number): string {
  if (!ms) return '';
  const d = new Date(ms);
  if (Number.isNaN(d.getTime())) return '';
  return `${d.getFullYear()}/${pad(d.getMonth() + 1)}/${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

const TYPE_MAP: Record<string, string> = {
  txt: '文本文档',
  md: 'Markdown 文档',
  pdf: 'PDF 文档',
  png: 'PNG 图像',
  jpg: 'JPEG 图像',
  jpeg: 'JPEG 图像',
  gif: 'GIF 图像',
  webp: 'WebP 图像',
  svg: 'SVG 图像',
  heic: 'HEIC 图像',
  bmp: 'BMP 图像',
  mp3: 'MP3 音频',
  wav: 'WAV 音频',
  flac: 'FLAC 音频',
  m4a: 'M4A 音频',
  mp4: 'MP4 视频',
  mov: 'MOV 视频',
  avi: 'AVI 视频',
  mkv: 'MKV 视频',
  zip: 'ZIP 压缩文件',
  rar: 'RAR 压缩文件',
  '7z': '7Z 压缩文件',
  tar: 'TAR 归档',
  gz: 'GZ 压缩文件',
  dmg: '磁盘映像',
  app: '应用程序',
  doc: 'Word 文档',
  docx: 'Word 文档',
  xls: 'Excel 表格',
  xlsx: 'Excel 表格',
  ppt: 'PowerPoint 演示文稿',
  pptx: 'PowerPoint 演示文稿',
  js: 'JavaScript 文件',
  ts: 'TypeScript 文件',
  vue: 'Vue 文件',
  json: 'JSON 文件',
  html: 'HTML 文件',
  css: 'CSS 文件',
  rs: 'Rust 源文件',
  py: 'Python 源文件',
  java: 'Java 源文件',
  sh: 'Shell 脚本',
};

export function typeLabel(entry: Pick<Entry, 'isDir' | 'extension' | 'name'>): string {
  if (entry.isDir) {
    if (entry.name.toLowerCase().endsWith('.app')) return '应用程序';
    return '文件夹';
  }
  const ext = entry.extension.toLowerCase();
  if (TYPE_MAP[ext]) return TYPE_MAP[ext];
  return ext ? `${ext.toUpperCase()} 文件` : '文件';
}

export function iconKey(entry: Pick<Entry, 'isDir' | 'extension' | 'name'>): string {
  if (entry.isDir) {
    return entry.name.toLowerCase().endsWith('.app') ? 'app' : 'folder';
  }
  const ext = entry.extension.toLowerCase();
  if (['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'heic', 'bmp', 'ico', 'tiff'].includes(ext))
    return 'image';
  if (['mp4', 'mov', 'avi', 'mkv', 'webm', 'm4v', 'flv'].includes(ext)) return 'video';
  if (['mp3', 'wav', 'flac', 'm4a', 'aac', 'ogg'].includes(ext)) return 'audio';
  if (['zip', 'rar', '7z', 'tar', 'gz', 'bz2', 'xz'].includes(ext)) return 'archive';
  if (
    [
      'js', 'ts', 'tsx', 'jsx', 'vue', 'json', 'html', 'css', 'rs', 'py', 'java', 'go', 'c', 'cpp',
      'h', 'sh', 'yml', 'yaml', 'toml', 'xml', 'sql',
    ].includes(ext)
  )
    return 'code';
  if (['txt', 'md', 'log', 'rtf'].includes(ext)) return 'text';
  if (['pdf'].includes(ext)) return 'pdf';
  if (['doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx'].includes(ext)) return 'office';
  if (['app', 'exe', 'dmg', 'pkg'].includes(ext)) return 'app';
  return 'file';
}
const THUMB_EXTS = new Set([
  'png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'tif', 'tiff', 'heic', 'heif', 'avif', 'svg',
  'dng', 'cr2', 'nef', 'arw', 'raf', 'ico',
  'mp4', 'mov', 'm4v', 'avi', 'mkv', 'webm', 'mpg', 'mpeg', '3gp', 'flv', 'wmv',
  'pdf',
]);

export function isThumbnailable(entry: Pick<Entry, 'isDir' | 'extension' | 'name'>): boolean {
  if (entry.isDir) return false;
  const ext = entry.extension.toLowerCase();
  if (THUMB_EXTS.has(ext)) return true;
  if (!ext) {
    const idx = entry.name.lastIndexOf('.');
    if (idx > 0) return THUMB_EXTS.has(entry.name.slice(idx + 1).toLowerCase());
  }
  return false;
}

export function isArchiveName(name: string): boolean {
  const n = name.toLowerCase();
  return (
    n.endsWith('.zip') ||
    n.endsWith('.zipx') ||
    n.endsWith('.tar') ||
    n.endsWith('.tar.gz') ||
    n.endsWith('.tgz') ||
    n.endsWith('.gz') ||
    n.endsWith('.7z') ||
    n.endsWith('.rar') ||
    n.endsWith('.001')
  );
}

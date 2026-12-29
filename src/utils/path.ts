import { isWindowsPlatform } from './platform';

export const TRASH_PATH = 'trash://';
export const SHARED_PATH = 'shared://';

/** 是否像 Windows 本地路径（盘符或 UNC） */
export function isWindowsPath(path: string): boolean {
  if (!path) return false;
  return /^[A-Za-z]:/.test(path) || path.startsWith('\\\\');
}

export function isDriveRoot(path: string): boolean {
  return /^[A-Za-z]:[\\/]?$/.test(path || '');
}

export function isRootPath(path: string): boolean {
  if (!path) return false;
  return path === '/' || isDriveRoot(path) || path === '\\';
}

/** 本地文件系统路径（排除 remote:// / trash:// 等虚拟路径） */
export function isLocalFsPath(path: string): boolean {
  if (!path || path.includes('://')) return false;
  return path.startsWith('/') || path.startsWith('\\') || isWindowsPath(path);
}

function sepFor(path: string): string {
  if (isWindowsPath(path)) return '\\';
  if (path.includes('://')) return '/';
  return isWindowsPlatform() ? '\\' : '/';
}

export function basename(path: string): string {
  if (!path) return isWindowsPlatform() ? '\\' : '/';
  if (path === '/') return '/';
  if (isDriveRoot(path)) return path.slice(0, 2);
  const p = path.replace(/[\\/]+$/, '');
  const idx = Math.max(p.lastIndexOf('/'), p.lastIndexOf('\\'));
  return idx >= 0 ? p.slice(idx + 1) : p;
}

export function parentPath(path: string): string {
  if (!path || path === '/') return '/';
  if (isDriveRoot(path)) return path.slice(0, 2) + '\\';
  const win = isWindowsPath(path);
  const p = path.replace(/[\\/]+$/, '');
  const idx = Math.max(p.lastIndexOf('/'), p.lastIndexOf('\\'));
  if (idx < 0) return win ? p : '/';
  if (idx === 0) return win ? '\\' : '/';
  if (win && idx === 2 && /^[A-Za-z]:/.test(p)) return p.slice(0, 2) + '\\';
  return p.slice(0, idx);
}

export function joinPath(dir: string, name: string): string {
  if (!dir) return name;
  if (dir === '/') return `/${name}`;
  const win = isWindowsPath(dir) || (isWindowsPlatform() && !dir.includes('://'));
  const sep = win ? '\\' : '/';
  if (isDriveRoot(dir)) {
    const drive = dir.slice(0, 2);
    return win ? `${drive}\\${name.replace(/\//g, '\\')}` : `/${name}`;
  }
  const cleanName = win ? name.replace(/\//g, '\\') : name;
  return `${dir.replace(/[\\/]+$/, '')}${sep}${cleanName}`;
}

/** path 是否等于 root 或位于 root 之下（Windows 下忽略大小写与斜杠方向） */
export function isPathWithin(path: string, root: string): boolean {
  if (!path || !root) return false;
  const norm = (s: string) =>
    isWindowsPath(s) ? s.replace(/\//g, '\\').toLowerCase() : s;
  const p = norm(path);
  if (root === '/') return path.startsWith('/');
  if (isDriveRoot(root)) {
    const drive = norm(root.slice(0, 2));
    return p === drive || p === `${drive}\\` || p.startsWith(`${drive}\\`);
  }
  const sep = isWindowsPath(root) ? '\\' : '/';
  const r = norm(root.replace(/[\\/]+$/, ''));
  return p === r || p.startsWith(r + sep);
}

/** 返回 p 相对于 base 的路径；若不在 base 下则原样返回 */
export function relativeTo(base: string, p: string): string {
  if (!base) return p;
  if (!isPathWithin(p, base)) return p;
  const baseTrim = base.replace(/[\\/]+$/, '');
  return p.slice(baseTrim.length).replace(/^[\\/]+/, '');
}

export function pathToFileUrl(path: string): string {
  const norm = path.replace(/\\/g, '/');
  return encodeURI(/^[A-Za-z]:/.test(norm) ? `file:///${norm}` : `file://${norm}`);
}

export function displayName(name: string, isDir: boolean, showExtensions: boolean): string {
  if (showExtensions || isDir) return name;
  if (name.startsWith('.') && name.lastIndexOf('.') === 0) return name;
  const idx = name.lastIndexOf('.');
  if (idx > 0) return name.slice(0, idx);
  return name;
}

export function rootDisplayName(): string {
  const ua = typeof navigator !== 'undefined' ? navigator.userAgent || '' : '';
  if (/mac/i.test(ua)) return 'Macintosh HD';
  return '/';
}

export function pathTitle(path: string): string {
  if (path === TRASH_PATH) return '回收站';
  if (path === SHARED_PATH) return '共享';
  if (isDriveRoot(path)) return path.slice(0, 2);
  const b = basename(path);
  if (b && b !== '/' && b !== '\\') return b;
  return rootDisplayName();
}

export function splitNameForRename(name: string, isDir: boolean): { stem: string; ext: string } {
  if (isDir) return { stem: name, ext: '' };
  if (name.startsWith('.') && name.lastIndexOf('.') === 0) return { stem: name, ext: '' };
  const idx = name.lastIndexOf('.');
  if (idx > 0) return { stem: name.slice(0, idx), ext: name.slice(idx) };
  return { stem: name, ext: '' };
}

export { sepFor };

export const TRASH_PATH = 'trash://';
export const SHARED_PATH = 'shared://';

export function basename(path: string): string {
  if (!path || path === '/') return '/';
  const p = path.replace(/\/+$/, '');
  const idx = p.lastIndexOf('/');
  return idx >= 0 ? p.slice(idx + 1) : p;
}

export function parentPath(path: string): string {
  if (!path || path === '/') return '/';
  const p = path.replace(/\/+$/, '');
  const idx = p.lastIndexOf('/');
  if (idx <= 0) return '/';
  return p.slice(0, idx);
}

export function joinPath(dir: string, name: string): string {
  if (!dir || dir === '/') return `/${name}`;
  return `${dir.replace(/\/+$/, '')}/${name}`;
}

export function displayName(name: string, isDir: boolean, showExtensions: boolean): string {
  if (showExtensions || isDir) return name;
  if (name.startsWith('.') && name.lastIndexOf('.') === 0) return name;
  const idx = name.lastIndexOf('.');
  if (idx > 0) return name.slice(0, idx);
  return name;
}

export function rootDisplayName(): string {
  if (typeof navigator !== 'undefined' && /mac/i.test(navigator.userAgent || '')) {
    return 'Macintosh HD';
  }
  return '/';
}

export function pathTitle(path: string): string {
  if (path === TRASH_PATH) return '回收站';
  if (path === SHARED_PATH) return '共享';
  const b = basename(path);
  if (b && b !== '/') return b;
  return rootDisplayName();
}

export function splitNameForRename(name: string, isDir: boolean): { stem: string; ext: string } {
  if (isDir) return { stem: name, ext: '' };
  if (name.startsWith('.') && name.lastIndexOf('.') === 0) return { stem: name, ext: '' };
  const idx = name.lastIndexOf('.');
  if (idx > 0) return { stem: name.slice(0, idx), ext: name.slice(idx) };
  return { stem: name, ext: '' };
}
import type { Entry, SearchHit, SortKey, SortOrder } from '../types';

export function naturalCompare(a: string, b: string): number {
  return a.localeCompare(b, 'zh-CN', { numeric: true, sensitivity: 'base' });
}

export function compareEntries(
  a: Entry,
  b: Entry,
  key: SortKey,
  foldersFirst = true
): number {
  if (foldersFirst && a.isDir !== b.isDir) return a.isDir ? -1 : 1;
  switch (key) {
    case 'modified':
      return a.modified - b.modified;
    case 'created':
      return a.created - b.created;
    case 'size':
      return a.size - b.size;
    case 'type': {
      const ta = a.isDir ? '' : a.extension.toLowerCase();
      const tb = b.isDir ? '' : b.extension.toLowerCase();
      const c = naturalCompare(ta, tb);
      return c !== 0 ? c : naturalCompare(a.name, b.name);
    }
    case 'name':
    default:
      return naturalCompare(a.name, b.name);
  }
}

export function sortEntries(
  entries: Entry[],
  key: SortKey,
  order: SortOrder,
  foldersFirst = true
): Entry[] {
  const dir = order === 'asc' ? 1 : -1;
  return [...entries].sort((a, b) => {
    if (foldersFirst && a.isDir !== b.isDir) return a.isDir ? -1 : 1;
    return compareEntries(a, b, key, false) * dir;
  });
}

export function filterEntries(
  entries: Entry[],
  query: string,
  showHidden: boolean
): Entry[] {
  const q = query.trim().toLowerCase();
  return entries.filter((e) => {
    if (!showHidden && e.isHidden) return false;
    if (q && !e.name.toLowerCase().includes(q)) return false;
    return true;
  });
}

export function searchHitsToEntries(hits: SearchHit[]): Entry[] {
  return hits.map((h) => ({
    name: h.name,
    path: h.path,
    isDir: h.isDir,
    isSymlink: false,
    size: h.size,
    modified: h.modified,
    created: 0,
    isHidden: false,
    readonly: false,
    extension: h.isDir ? '' : h.name.includes('.') ? h.name.split('.').pop()!.toLowerCase() : '',
  }));
}

export function sortSearchHits(
  hits: SearchHit[],
  key: SortKey,
  order: SortOrder,
  foldersFirst = true
): SearchHit[] {
  const dir = order === 'asc' ? 1 : -1;
  const get = (h: SearchHit, k: SortKey): string | number => {
    switch (k) {
      case 'modified':
        return h.modified;
      case 'size':
        return h.size;
      case 'type':
        return h.isDir ? '' : (h.name.split('.').pop() || '').toLowerCase();
      default:
        return h.name;
    }
  };
  return [...hits].sort((a, b) => {
    if (foldersFirst && a.isDir !== b.isDir) return a.isDir ? -1 : 1;
    const va = get(a, key);
    const vb = get(b, key);
    if (typeof va === 'number' && typeof vb === 'number') return (va - vb) * dir;
    return naturalCompare(String(va), String(vb)) * dir;
  });
}
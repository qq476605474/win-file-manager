import type {
  AttrFilter,
  AttrFilterKind,
  DateAttrFilter,
  Entry,
} from '../types';
import { iconKey } from './format';

export function defaultDateFilter(): DateAttrFilter {
  return { mode: 'any', year: null, month: null, start: null, end: null };
}

export function defaultAttrFilter(): AttrFilter {
  return {
    kinds: [],
    nameRegex: '',
    extensions: '',
    modified: defaultDateFilter(),
    created: defaultDateFilter(),
    minSizeMb: null,
    maxSizeMb: null,
  };
}

export function hasActiveDateFilter(d: DateAttrFilter | null | undefined): boolean {
  if (!d) return false;
  if (d.mode === 'any') return false;
  if (d.mode === 'month') return d.year != null && d.month != null;
  if (d.mode === 'range') return d.start != null || d.end != null;
  return true;
}

export function hasActiveAttrFilter(f: AttrFilter | null | undefined): boolean {
  if (!f) return false;
  return (
    f.kinds.length > 0 ||
    f.nameRegex.trim() !== '' ||
    f.extensions.trim() !== '' ||
    hasActiveDateFilter(f.modified) ||
    hasActiveDateFilter(f.created) ||
    (typeof f.minSizeMb === 'number' && !Number.isNaN(f.minSizeMb)) ||
    (typeof f.maxSizeMb === 'number' && !Number.isNaN(f.maxSizeMb))
  );
}

export function isValidRegex(pattern: string): boolean {
  if (!pattern.trim()) return true;
  try {
    new RegExp(pattern, 'i');
    return true;
  } catch {
    return false;
  }
}

function categoryOf(entry: Entry): AttrFilterKind {
  const k = iconKey(entry);
  if (k === 'app') return 'app';
  if (k === 'folder') return 'folder';
  if (k === 'image') return 'image';
  if (k === 'video') return 'video';
  if (k === 'audio') return 'audio';
  if (k === 'archive') return 'archive';
  if (k === 'code') return 'code';
  if (k === 'text' || k === 'pdf' || k === 'office') return 'document';
  if (entry.isDir) return 'folder';
  return 'other';
}

function dateCutoff(mode: DateAttrFilter['mode']): number {
  if (mode === 'today') {
    const d = new Date();
    d.setHours(0, 0, 0, 0);
    return d.getTime();
  }
  if (mode === '7d') return Date.now() - 7 * 86_400_000;
  if (mode === '30d') return Date.now() - 30 * 86_400_000;
  if (mode === 'year') return Date.now() - 365 * 86_400_000;
  return 0;
}

function matchDate(value: number, filter: DateAttrFilter): boolean {
  if (filter.mode === 'any') return true;
  if (filter.mode === 'month') {
    if (filter.year == null || filter.month == null) return true;
    const start = new Date(filter.year, filter.month - 1, 1, 0, 0, 0, 0).getTime();
    const end = new Date(filter.year, filter.month, 1, 0, 0, 0, 0).getTime();
    return value >= start && value < end;
  }
  if (filter.mode === 'range') {
    if (filter.start == null && filter.end == null) return true;
    if (value <= 0) return false;
    if (filter.start != null && value < filter.start) return false;
    if (filter.end != null) {
      // date picker range end is at local midnight; include the whole end day
      const endExclusive = filter.end + 86_400_000;
      if (value >= endExclusive) return false;
    }
    return true;
  }
  if (value <= 0) return false;
  return value >= dateCutoff(filter.mode);
}

export function applyAttrFilter(entries: Entry[], filter: AttrFilter | undefined): Entry[] {
  if (!hasActiveAttrFilter(filter)) return entries;
  const f = filter as AttrFilter;
  const regexText = f.nameRegex.trim();
  let regex: RegExp | null = null;
  if (regexText) {
    try {
      regex = new RegExp(regexText, 'i');
    } catch {
      return [];
    }
  }
  const extTokens = new Set(
    f.extensions
      .split(/[,，\s]+/)
      .map((s) => s.trim().toLowerCase().replace(/^\./, ''))
      .filter(Boolean)
  );
  const minBytes =
    typeof f.minSizeMb === 'number' && !Number.isNaN(f.minSizeMb)
      ? f.minSizeMb * 1024 * 1024
      : null;
  const maxBytes =
    typeof f.maxSizeMb === 'number' && !Number.isNaN(f.maxSizeMb)
      ? f.maxSizeMb * 1024 * 1024
      : null;
  const sizeActive = minBytes !== null || maxBytes !== null;
  const modifiedActive = hasActiveDateFilter(f.modified);
  const createdActive = hasActiveDateFilter(f.created);
  return entries.filter((e) => {
    if (f.kinds.length > 0 && !f.kinds.includes(categoryOf(e))) return false;
    if (regex && !regex.test(e.name)) return false;
    if (extTokens.size > 0) {
      if (e.isDir) return false;
      if (!extTokens.has(e.extension.toLowerCase())) return false;
    }
    if (modifiedActive && !matchDate(e.modified, f.modified)) return false;
    if (createdActive && !matchDate(e.created, f.created)) return false;
    if (sizeActive) {
      if (e.isDir) return false;
      if (minBytes !== null && e.size < minBytes) return false;
      if (maxBytes !== null && e.size > maxBytes) return false;
    }
    return true;
  });
}
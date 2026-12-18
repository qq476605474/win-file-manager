import { splitNameForRename } from './path';

export interface BatchRenameOptions {
  find: string;
  replace: string;
  useRegex: boolean;
  caseInsensitive: boolean;
  prefix: string;
  suffix: string;
  numbering: boolean;
  start: number;
  step: number;
  digits: number;
  template: string;
  newExt: string;
}

export interface RenamePreviewItem {
  from: string;
  oldName: string;
  newName: string;
  error?: string;
  unchanged?: boolean;
}

export function defaultBatchRenameOptions(): BatchRenameOptions {
  return {
    find: '',
    replace: '',
    useRegex: false,
    caseInsensitive: false,
    prefix: '',
    suffix: '',
    numbering: false,
    start: 1,
    step: 1,
    digits: 2,
    template: '',
    newExt: '',
  };
}

function escapeRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function padNumber(n: number, digits: number): string {
  const s = String(n);
  const width = Math.max(1, Math.min(10, Math.floor(digits || 1)));
  return s.length >= width ? s : '0'.repeat(width - s.length) + s;
}

export function validateBatchOptions(opts: BatchRenameOptions): string | null {
  if (opts.useRegex && opts.find !== '' && opts.template.trim() === '') {
    try {
      new RegExp(opts.find, opts.caseInsensitive ? 'gi' : 'g');
    } catch (e) {
      return `正则表达式无效：${(e as Error).message}`;
    }
  }
  return null;
}

export function computeNewName(
  oldName: string,
  isDir: boolean,
  index: number,
  opts: BatchRenameOptions
): string {
  const { stem, ext } = splitNameForRename(oldName, isDir);
  const oldExtText = ext.startsWith('.') ? ext.slice(1) : ext;
  const cleanNewExt = opts.newExt.trim().replace(/^\.+/, '');
  const extText = isDir ? '' : cleanNewExt || oldExtText;
  const seq = padNumber(opts.start + index * opts.step, opts.digits);

  const template = opts.template.trim();
  if (template) {
    let out = template
      .replace(/\{name\}/g, stem)
      .replace(/\{ext\}/g, extText)
      .replace(/\{n\}/g, seq);
    const hasExtPlaceholder = template.includes('{ext}');
    if (!isDir && !hasExtPlaceholder && extText && !out.toLowerCase().endsWith(`.${extText.toLowerCase()}`)) {
      out = `${out}.${extText}`;
    }
    return out;
  }

  let base = stem;
  if (opts.find !== '') {
    if (opts.useRegex) {
      const re = new RegExp(opts.find, opts.caseInsensitive ? 'gi' : 'g');
      base = base.replace(re, opts.replace);
    } else if (opts.caseInsensitive) {
      const re = new RegExp(escapeRegExp(opts.find), 'gi');
      base = base.replace(re, opts.replace);
    } else {
      base = base.split(opts.find).join(opts.replace);
    }
  }
  let name = `${opts.prefix}${base}${opts.suffix}`;
  if (opts.numbering) {
    name += `_${seq}`;
  }
  if (!isDir && extText) {
    name += `.${extText}`;
  }
  return name;
}

export function computeRenamePreview(
  items: { path: string; name: string; isDir: boolean }[],
  opts: BatchRenameOptions
): RenamePreviewItem[] {
  const regError = validateBatchOptions(opts);
  const out = items.map((item, index) => {
    let newName = item.name;
    let error: string | undefined;
    if (regError) {
      error = regError;
    } else {
      try {
        newName = computeNewName(item.name, item.isDir, index, opts);
        if (!newName.trim() || newName.includes('/') || newName === '.' || newName === '..') {
          error = '无效名称';
        }
      } catch (e) {
        error = (e as Error).message;
      }
    }
    return {
      from: item.path,
      oldName: item.name,
      newName,
      error,
      unchanged: newName === item.name,
    };
  });

  const counts = new Map<string, number>();
  for (const it of out) {
    if (it.error) continue;
    const key = `${it.from.slice(0, it.from.lastIndexOf('/'))}|${it.newName.toLowerCase()}`;
    counts.set(key, (counts.get(key) || 0) + 1);
  }
  for (const it of out) {
    if (it.error) continue;
    const key = `${it.from.slice(0, it.from.lastIndexOf('/'))}|${it.newName.toLowerCase()}`;
    if ((counts.get(key) || 0) > 1) {
      it.error = '目标名称重复';
    }
  }
  return out;
}
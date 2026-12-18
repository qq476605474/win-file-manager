import { describe, expect, it } from 'vitest';
import type { Entry, SearchHit } from '../src/types';
import {
  filterEntries,
  naturalCompare,
  sortEntries,
  sortSearchHits,
} from '../src/utils/sort';
import { formatDate, formatSize, iconKey, typeLabel } from '../src/utils/format';
import { basename, displayName, parentPath, splitNameForRename } from '../src/utils/path';
import {
  computeSelection,
  moveFocus,
  selectRangeBetween,
} from '../src/utils/selection';
import { fitColumnWidths } from '../src/utils/columns';

function entry(partial: Partial<Entry> & { name: string }): Entry {
  return {
    path: '/tmp/' + partial.name,
    isDir: false,
    isSymlink: false,
    size: 0,
    modified: 0,
    created: 0,
    isHidden: false,
    readonly: false,
    extension: partial.name.includes('.') ? partial.name.split('.').pop()!.toLowerCase() : '',
    ...partial,
  };
}

describe('sortEntries', () => {
  it('自然排序数字', () => {
    expect(naturalCompare('file2.txt', 'file10.txt')).toBeLessThan(0);
    expect(naturalCompare('A', 'a')).toBe(0);
  });

  it('文件夹优先 + 名称排序', () => {
    const list = [
      entry({ name: 'b.txt' }),
      entry({ name: 'folder', isDir: true }),
      entry({ name: 'a10.txt' }),
      entry({ name: 'a2.txt' }),
    ];
    const sorted = sortEntries(list, 'name', 'asc', true);
    expect(sorted.map((e) => e.name)).toEqual([
      'folder',
      'a2.txt',
      'a10.txt',
      'b.txt',
    ]);
  });

  it('降序不改变文件夹优先顺序', () => {
    const list = [
      entry({ name: 'a.txt', size: 10 }),
      entry({ name: 'dir', isDir: true }),
      entry({ name: 'b.txt', size: 20 }),
    ];
    const sorted = sortEntries(list, 'size', 'desc', true);
    expect(sorted[0].name).toBe('dir');
    expect(sorted[1].name).toBe('b.txt');
    expect(sorted[2].name).toBe('a.txt');
  });

  it('过滤隐藏文件和关键词', () => {
    const list = [
      entry({ name: 'a.txt' }),
      entry({ name: 'hidden.txt', isHidden: true }),
      entry({ name: 'b.md' }),
    ];
    expect(filterEntries(list, '', false).map((e) => e.name)).toEqual(['a.txt', 'b.md']);
    expect(filterEntries(list, '', true)).toHaveLength(3);
    expect(filterEntries(list, 'TXT', false).map((e) => e.name)).toEqual(['a.txt']);
  });

  it('搜索结果排序文件夹优先', () => {
    const hits: SearchHit[] = [
      { name: 'b.ts', path: '/b.ts', parent: '/', isDir: false, size: 1, modified: 0 },
      { name: 'a', path: '/a', parent: '/', isDir: true, size: 0, modified: 0 },
      { name: 'a.ts', path: '/a.ts', parent: '/', isDir: false, size: 1, modified: 0 },
    ];
    expect(sortSearchHits(hits, 'name', 'asc').map((h) => h.name)).toEqual(['a', 'a.ts', 'b.ts']);
  });
});

describe('format', () => {
  it('大小格式化', () => {
    expect(formatSize(0)).toBe('0 B');
    expect(formatSize(1023)).toBe('1023 B');
    expect(formatSize(1024)).toBe('1.00 KB');
    expect(formatSize(1024 * 1024 * 5, true)).toBe('5.00 MB');
    expect(formatSize(1000 * 1000 * 5, false)).toBe('5.00 MB');
  });

  it('类型和图标', () => {
    expect(typeLabel(entry({ name: 'dir', isDir: true }))).toBe('文件夹');
    expect(typeLabel(entry({ name: 'a.png' }))).toBe('PNG 图像');
    expect(iconKey(entry({ name: 'a.png' }))).toBe('image');
    expect(iconKey(entry({ name: 'a.rs' }))).toBe('code');
    expect(iconKey(entry({ name: 'App.app', isDir: true }))).toBe('app');
  });

  it('日期格式化', () => {
    const d = new Date(2026, 11, 18, 9, 5);
    expect(formatDate(d.getTime())).toBe('2026/12/18 09:05');
    expect(formatDate(0)).toBe('');
  });
});

describe('path utils', () => {
  it('basename / parentPath', () => {
    expect(basename('/Users/a/Documents')).toBe('Documents');
    expect(basename('/')).toBe('/');
    expect(parentPath('/Users/a/Documents')).toBe('/Users/a');
    expect(parentPath('/Users')).toBe('/');
    expect(parentPath('/')).toBe('/');
  });

  it('隐藏扩展名', () => {
    expect(displayName('report.pdf', false, false)).toBe('report');
    expect(displayName('report.pdf', false, true)).toBe('report.pdf');
    expect(displayName('.gitignore', false, false)).toBe('.gitignore');
    expect(displayName('folder.txt', true, false)).toBe('folder.txt');
  });

  it('重命名拆分', () => {
    expect(splitNameForRename('a.b.txt', false)).toEqual({ stem: 'a.b', ext: '.txt' });
    expect(splitNameForRename('folder', true)).toEqual({ stem: 'folder', ext: '' });
  });
});

describe('selection', () => {
  const ids = ['a', 'b', 'c', 'd', 'e'];
  it('单选与切换', () => {
    expect(
      computeSelection({ selected: ['a'], anchor: 'a', targetId: 'c', orderedIds: ids, mode: 'single' })
    ).toEqual({ selected: ['c'], anchor: 'c' });
    expect(
      computeSelection({ selected: ['a', 'c'], anchor: 'a', targetId: 'a', orderedIds: ids, mode: 'toggle' })
    ).toEqual({ selected: ['c'], anchor: 'a' });
  });

  it('范围选择', () => {
    expect(
      computeSelection({ selected: ['b'], anchor: 'b', targetId: 'd', orderedIds: ids, mode: 'range' })
    ).toEqual({ selected: ['b', 'c', 'd'], anchor: 'b' });
    expect(selectRangeBetween(ids, 'd', 'b')).toEqual(['b', 'c', 'd']);
  });

  it('焦点移动', () => {
    expect(moveFocus(ids, null, 1)).toBe('a');
    expect(moveFocus(ids, 'c', 1)).toBe('d');
    expect(moveFocus(ids, 'e', 1)).toBe('e');
    expect(moveFocus(ids, 'a', -1)).toBe('a');
    expect(moveFocus([], null, 1)).toBeNull();
  });
});
describe('fitColumnWidths', () => {
  it('总和恰好贴合可用宽度', () => {
    const w = fitColumnWidths({ name: 340, modified: 170, type: 140, size: 110 }, 1059);
    expect(w.name + w.modified + w.type + w.size).toBe(1059);
    expect(w.name).toBeGreaterThan(w.modified);
    expect(w.size).toBeGreaterThanOrEqual(80);
  });

  it('窄容器下仍满足最小宽度并贴合', () => {
    const w = fitColumnWidths({ name: 340, modified: 170, type: 140, size: 110 }, 680);
    expect(w.name + w.modified + w.type + w.size).toBe(680);
    expect(w.name).toBeGreaterThanOrEqual(160);
    expect(w.modified).toBeGreaterThanOrEqual(110);
    expect(w.type).toBeGreaterThanOrEqual(90);
    expect(w.size).toBeGreaterThanOrEqual(80);
  });

  it('容器过窄时按最小宽度总和兜底', () => {
    const w = fitColumnWidths({ name: 340, size: 110 }, 100);
    expect(w.name).toBe(160);
    expect(w.size).toBe(80);
  });
});

import {
  computeNewName,
  computeRenamePreview,
  defaultBatchRenameOptions,
} from '../src/utils/batchRename';

describe('batchRename', () => {
  it('查找替换与前后缀', () => {
    const opts = {
      ...defaultBatchRenameOptions(),
      find: 'IMG',
      replace: '照片',
      prefix: '2026_',
      suffix: '_最终',
    };
    expect(computeNewName('IMG_001.png', false, 0, opts)).toBe('2026_照片_001_最终.png');
  });

  it('序号与正则', () => {
    const opts = {
      ...defaultBatchRenameOptions(),
      find: '\\d+',
      replace: '#',
      useRegex: true,
      numbering: true,
      start: 5,
      step: 2,
      digits: 3,
    };
    expect(computeNewName('file12.txt', false, 0, opts)).toBe('file#_005.txt');
    expect(computeNewName('file12.txt', false, 1, opts)).toBe('file#_007.txt');
  });

  it('模板与修改扩展名', () => {
    const opts = {
      ...defaultBatchRenameOptions(),
      template: '{n} - {name}',
      start: 1,
      digits: 2,
      newExt: '.md',
    };
    expect(computeNewName('note.txt', false, 0, opts)).toBe('01 - note.md');
    expect(computeNewName('dir', true, 1, opts)).toBe('02 - dir');
  });

  it('预览检测重复与无效正则', () => {
    const opts = { ...defaultBatchRenameOptions(), template: 'same' };
    const items = [
      { path: '/a/x.txt', name: 'x.txt', isDir: false },
      { path: '/a/y.txt', name: 'y.txt', isDir: false },
    ];
    const preview = computeRenamePreview(items, opts);
    expect(preview.every((p) => p.error === '目标名称重复')).toBe(true);
    const bad = computeRenamePreview(items, {
      ...defaultBatchRenameOptions(),
      find: '(',
      useRegex: true,
    });
    expect(bad[0].error).toContain('正则');
  });
});

import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  fileCommentLabel,
  fileCommentPlaceholder,
  fileTagsLabel,
  revealInFileManagerLabel,
  tagsMetaTitle,
} from '../src/utils/platform';

describe('platform labels', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('uses Finder wording on macOS', () => {
    vi.stubGlobal('navigator', { platform: 'MacIntel', userAgent: 'Macintosh' });
    expect(revealInFileManagerLabel()).toBe('在 Finder 中显示');
    expect(tagsMetaTitle()).toBe('标签与备注（访达）');
    expect(fileTagsLabel()).toBe('Finder 标签');
    expect(fileCommentLabel()).toBe('Finder 备注');
    expect(fileCommentPlaceholder()).toBe('备注会显示在访达的“显示简介”中');
  });

  it('uses Explorer wording on Windows', () => {
    vi.stubGlobal('navigator', { platform: 'Win32', userAgent: 'Windows NT 10.0; Win64; x64' });
    expect(revealInFileManagerLabel()).toBe('在文件资源管理器中显示');
    expect(tagsMetaTitle()).toBe('标签与备注');
    expect(fileTagsLabel()).toBe('文件标签');
    expect(fileCommentLabel()).toBe('文件备注');
    expect(fileCommentPlaceholder()).toBe('备注保存在文件元数据中（仅本应用可见）');
  });

  it('uses generic wording on Linux', () => {
    vi.stubGlobal('navigator', { platform: 'Linux x86_64', userAgent: 'X11; Linux x86_64' });
    expect(revealInFileManagerLabel()).toBe('在文件管理器中显示');
    expect(tagsMetaTitle()).toBe('标签与备注');
    expect(fileTagsLabel()).toBe('文件标签');
    expect(fileCommentLabel()).toBe('文件备注');
    expect(fileCommentPlaceholder()).toBe('备注保存在文件扩展属性中（仅本应用可见）');
  });
});

import { describe, expect, it } from 'vitest';
import {
  basename,
  isLocalFsPath,
  isPathWithin,
  isRootPath,
  joinPath,
  parentPath,
  relativeTo,
} from '../src/utils/path';

describe('path helpers on Windows paths', () => {
  it('handles drive roots and separators', () => {
    expect(basename('C:\\Users\\demo\\file.txt')).toBe('file.txt');
    expect(basename('C:\\')).toBe('C:');
    expect(parentPath('C:\\Users\\demo\\file.txt')).toBe('C:\\Users\\demo');
    expect(parentPath('C:\\Users')).toBe('C:\\');
    expect(parentPath('C:\\')).toBe('C:\\');
    expect(joinPath('C:\\Users', 'demo')).toBe('C:\\Users\\demo');
    expect(joinPath('C:\\', 'demo')).toBe('C:\\demo');
    expect(isRootPath('C:\\')).toBe(true);
    expect(isRootPath('C:\\Users')).toBe(false);
    expect(isRootPath('/')).toBe(true);
  });

  it('matches containment and relative paths', () => {
    expect(isPathWithin('C:\\Users\\demo', 'C:\\')).toBe(true);
    expect(isPathWithin('C:\\Users\\demo', 'c:\\users')).toBe(true);
    expect(isPathWithin('D:\\Users', 'C:\\')).toBe(false);
    expect(isLocalFsPath('C:\\Users')).toBe(true);
    expect(isLocalFsPath('remote://abc/root')).toBe(false);
    expect(relativeTo('C:\\Users', 'C:\\Users\\demo\\a.txt')).toBe('demo\\a.txt');
  });
});

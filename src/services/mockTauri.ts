// 仅用于开发模式下在普通浏览器中预览 UI（vite dev 且不存在 Tauri 运行时）。
// 不会被打包进生产版本。
/* eslint-disable @typescript-eslint/no-explicit-any */

let mockCleanerWhitelist: string[] = [];

const HOME = '/Users/demo';
const MOCK_VOLUMES = [
  { name: 'Macintosh HD', path: '/', total: 1024 ** 4, available: 420 * 1024 ** 3, removable: false, ejectable: false },
  { name: 'Viscosity 1.10.1(1586) By ZhiNin', path: '/Volumes/Viscosity', total: 86 * 1024 ** 2, available: 25400 * 1024, removable: false, ejectable: true },
  { name: '外置磁盘', path: '/Volumes/外置磁盘', total: 2 * 1024 ** 4, available: 1.2 * 1024 ** 4, removable: true, ejectable: true },
];
const now = Date.now();

interface MockEntryDef {
  name: string;
  isDir: boolean;
  size?: number;
  modified?: number;
}

const DIRS: Record<string, MockEntryDef[]> = {
  '/': [
    { name: 'Applications', isDir: true },
    { name: 'Users', isDir: true },
    { name: 'Library', isDir: true },
    { name: 'System', isDir: true },
    { name: 'Volumes', isDir: true },
  ],
  '/Users': [{ name: 'demo', isDir: true }],
  [HOME]: [
    { name: 'Desktop', isDir: true },
    { name: 'Documents', isDir: true },
    { name: 'Downloads', isDir: true },
    { name: 'Pictures', isDir: true },
    { name: 'Music', isDir: true },
    { name: '笔记.md', isDir: false, size: 2048 },
    { name: '项目计划.txt', isDir: false, size: 18300 },
    { name: '预算表.xlsx', isDir: false, size: 98234 },
    { name: '示例压缩包.zip', isDir: false, size: 45200 },
    { name: '加密示例.zip', isDir: false, size: 46200 },
    { name: '资料.7z', isDir: false, size: 88200 },
    { name: '截图.png', isDir: false, size: 1830000 },
    { name: '演示视频.mp4', isDir: false, size: 238000000 },
    { name: '会议录音.mp3', isDir: false, size: 14200000 },
    { name: '.config', isDir: true },
    { name: '终端.app', isDir: true },
  ],
  [`${HOME}/Desktop`]: [
    { name: '待办.txt', isDir: false, size: 512 },
    { name: 'README.md', isDir: false, size: 1400 },
    { name: '图片1.png', isDir: false, size: 920000 },
  ],
  [`${HOME}/Documents`]: [
    { name: '工作', isDir: true },
    { name: '个人', isDir: true },
    { name: '报告.docx', isDir: false, size: 45200 },
    { name: 'README.md', isDir: false, size: 1200 },
    { name: '数据.csv', isDir: false, size: 7600 },
  ],
  [`${HOME}/Documents/工作`]: [
    { name: '周报-第1周.md', isDir: false, size: 3200 },
    { name: '周报-第2周.md', isDir: false, size: 4100 },
    { name: '方案.pdf', isDir: false, size: 1200000 },
  ],
  [`${HOME}/Documents/个人`]: [],
  [`${HOME}/Downloads`]: [
    { name: '安装包.dmg', isDir: false, size: 88000000 },
    { name: '发票.pdf', isDir: false, size: 320000 },
    { name: '示例数据.zip', isDir: false, size: 2200000 },
  ],
  [`${HOME}/Pictures`]: [
    { name: '壁纸.jpg', isDir: false, size: 4200000 },
    { name: '相机照片.png', isDir: false, size: 8600000 },
    { name: '截图2.png', isDir: false, size: 1200000 },
  ],
  [`${HOME}/Music`]: [
    { name: '歌曲A.mp3', isDir: false, size: 5600000 },
    { name: '纯音乐.flac', isDir: false, size: 32000000 },
  ],
  [`${HOME}/Movies`]: [
    { name: '旅行记录.mp4', isDir: false, size: 520000000 },
  ],
  '/Applications': [
    { name: '终端.app', isDir: true },
    { name: '访达.app', isDir: true },
    { name: '浏览器.app', isDir: true },
    { name: '备忘录.app', isDir: true },
  ],
  '/Volumes': [{ name: '外置磁盘', isDir: true }],
  [`${HOME}/Library/Mobile Documents/com~apple~CloudDocs`]: [
    { name: 'iCloud笔记.md', isDir: false, size: 1800 },
    { name: 'iCloud文档.pdf', isDir: false, size: 240000 },
  ],
  '/Volumes/外置磁盘': [{ name: '备份', isDir: true }],
  '/Volumes/外置磁盘/备份': [],
  '/Library': [],
  '/System': [],
};

function mockExt(name: string) {
  const i = name.lastIndexOf('.');
  return i > 0 ? name.slice(i + 1).toLowerCase() : '';
}

function mockBaseName(path: string) {
  const p = path.replace(/\/+$/, '');
  return p.split('/').pop() || p;
}


function mockFolderSize(root: string) {
  let size = 0;
  let files = 0;
  let dirs = 0;
  const stack = [root];
  while (stack.length) {
    const dir = stack.pop()!;
    for (const e of DIRS[dir] || []) {
      if (e.isDir) {
        dirs += 1;
        stack.push(join(dir, e.name));
      } else {
        files += 1;
        size += e.size || 0;
      }
    }
  }
  return { size, files, dirs };
}

function mockDiskScan(root: string, topLimit = 100) {
  const large: any[] = [];
  const dirs: any[] = [];
  const emptyDirs: string[] = [];
  const children: any[] = [];
  let scanned = 0;
  let totalFiles = 0;
  let totalDirs = 0;
  const started = Date.now();
  const walk = (path: string, isRoot: boolean): { size: number; files: number; dirs: number } => {
    const list = DIRS[path] || [];
    let size = 0;
    let files = 0;
    let dirsCount = 0;
    scanned += list.length;
    for (const e of list) {
      const p = join(path, e.name);
      if (e.isDir) {
        const sub = walk(p, false);
        size += sub.size;
        files += sub.files;
        dirsCount += 1 + sub.dirs;
        if (isRoot) {
          children.push({ path: p, name: e.name, size: sub.size, fileCount: sub.files, isDir: true });
        }
      } else {
        const sz = e.size || 0;
        size += sz;
        files += 1;
        totalFiles += 1;
        large.push({
          path: p,
          name: e.name,
          size: sz,
          modified: e.modified || now,
          extension: mockExt(e.name),
        });
      }
    }
    if (!isRoot) {
      totalDirs += 1;
      dirs.push({ path, name: mockBaseName(path), size, fileCount: files });
      if (list.length === 0) emptyDirs.push(path);
    }
    return { size, files, dirs: dirsCount };
  };
  const rootRes = walk(root, true);
  large.sort((a, b) => b.size - a.size);
  dirs.sort((a, b) => b.size - a.size);
  children.sort((a, b) => b.size - a.size);
  emptyDirs.sort();
  return {
    root,
    name: mockBaseName(root),
    totalSize: rootRes.size,
    totalFiles,
    totalDirs,
    scanned,
    children,
    dirs: dirs.slice(0, 400),
    largeFiles: large.slice(0, topLimit),
    emptyDirs,
    errors: [],
    cancelled: false,
    durationMs: Math.max(1, Date.now() - started),
    topLimit,
  };
}

const MOCK_BINARY_EXTS = new Set([
  'png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'svg', 'ico', 'heic', 'heif', 'avif',
  'mp4', 'mov', 'm4v', 'avi', 'mkv', 'webm', 'mp3', 'wav', 'flac', 'm4a', 'aac', 'ogg',
  'pdf', 'zip', 'gz', 'tgz', '7z', 'rar', 'tar', 'dmg', 'app', 'xlsx', 'docx', 'pptx',
  'ttf', 'otf', 'ttc', 'woff', 'woff2', 'xls', 'doc', 'ppt',
]);
const mockTextOverrides = new Map<string, string>();
const mockCompareSynced = new Set<string>();

function isMockTextFile(name: string): boolean {
  const ext = mockExt(name);
  if (!ext) return true;
  return !MOCK_BINARY_EXTS.has(ext);
}

function mockTextContent(path: string): string | null {
  const name = mockBaseName(path);
  if (!isMockTextFile(name)) return null;
  const override = mockTextOverrides.get(path);
  if (override !== undefined) return override;
  const ext = mockExt(name);
  if (ext === 'md' || ext === 'markdown') {
    const side = path.includes('/Desktop/') ? '桌面端' : path.includes('/Documents/') ? '文稿端' : '当前目录';
    return [
      `# ${name}`,
      '',
      `路径：${path}`,
      `来源：${side}`,
      '',
      '## 功能清单',
      '',
      '- 文件夹对比',
      '- 文本对比与合并',
      '- 差异高亮',
      side === '桌面端' ? '- 桌面端专属条目' : '- 文稿端专属条目',
      '',
      '> WinFile 文本对比示例',
      '',
    ].join('\n');
  }
  const side = path.includes('/Desktop/') ? '桌面端' : path.includes('/Documents/') ? '文稿端' : '当前目录';
  return [
    `文件：${name}`,
    `路径：${path}`,
    `来源：${side}`,
    '',
    '这是第一行公共内容。',
    '这是第二行公共内容。',
    side === '桌面端' ? '这是桌面端的修改行。' : '这是文稿端的修改行。',
    '这是最后一行公共内容。',
    '',
  ].join('\n');
}

function mockBuildCompareTree(root: string, includeHidden: boolean, recursive: boolean) {
  const map = new Map<string, { isDir: boolean; size: number; modified: number; path: string }>();
  const walk = (dir: string, prefix: string) => {
    for (const e of DIRS[dir] || []) {
      if (!includeHidden && e.name.startsWith('.')) continue;
      const rel = prefix ? `${prefix}/${e.name}` : e.name;
      const path = join(dir, e.name);
      map.set(rel, {
        isDir: e.isDir,
        size: e.isDir ? 0 : e.size || 0,
        modified: e.modified || now,
        path,
      });
      if (e.isDir && recursive) walk(path, rel);
    }
  };
  walk(root, '');
  return map;
}

function mockIsSyncedPath(destRoot: string, rel: string): boolean {
  let cur = rel;
  while (cur) {
    if (mockCompareSynced.has(`${destRoot}\u0000${cur}`)) return true;
    const idx = cur.lastIndexOf('/');
    if (idx < 0) break;
    cur = cur.slice(0, idx);
  }
  return false;
}

function mockCompareFolders(args: any) {
  const started = performance.now();
  const left = String(args.left || '').replace(/\/+$/, '') || '/';
  const right = String(args.right || '').replace(/\/+$/, '') || '/';
  const includeHidden = !!args.includeHidden;
  const recursive = args.recursive !== false;
  const lmap = mockBuildCompareTree(left, includeHidden, recursive);
  const rmap = mockBuildCompareTree(right, includeHidden, recursive);
  const keys = Array.from(new Set([...lmap.keys(), ...rmap.keys()])).sort();
  const entries: any[] = [];
  for (const rel of keys) {
    const lm = lmap.get(rel);
    const rm = rmap.get(rel);
    let status: string;
    if (lm && rm) {
      if (lm.isDir && rm.isDir) {
        status = 'same';
      } else if (lm.isDir !== rm.isDir) {
        status = 'typeDiff';
      } else if (left === right || mockIsSyncedPath(right, rel) || mockIsSyncedPath(left, rel)) {
        status = 'same';
      } else {
        const lc = mockTextContent(lm.path);
        const rc = mockTextContent(rm.path);
        status = lc !== null && rc !== null ? (lc === rc ? 'same' : 'different') : 'different';
      }
    } else if (lm) {
      status = mockIsSyncedPath(right, rel) ? 'same' : 'leftOnly';
    } else {
      status = mockIsSyncedPath(left, rel) ? 'same' : 'rightOnly';
    }
    entries.push({
      relativePath: rel,
      name: rel.split('/').pop() || rel,
      status,
      isDir: !!(lm?.isDir || rm?.isDir),
      leftIsDir: !!lm?.isDir,
      rightIsDir: !!rm?.isDir,
      leftExists: !!lm,
      rightExists: !!rm,
      leftPath: lm ? join(left, rel) : null,
      rightPath: rm ? join(right, rel) : null,
      leftSize: lm?.size || 0,
      rightSize: rm?.size || 0,
      leftModified: lm?.modified || 0,
      rightModified: rm?.modified || 0,
    });
  }
  const diffAncestors = new Set<string>();
  for (const e of entries) {
    if (e.status !== 'same') {
      const parts = e.relativePath.split('/');
      for (let i = 1; i < parts.length; i++) diffAncestors.add(parts.slice(0, i).join('/'));
    }
  }
  for (const e of entries) {
    if (e.status === 'same' && e.leftIsDir && e.rightIsDir && diffAncestors.has(e.relativePath)) {
      e.status = 'different';
    }
  }
  const count = (st: string) => entries.filter((e) => e.status === st).length;
  return {
    leftRoot: left,
    rightRoot: right,
    entries,
    leftOnly: count('leftOnly'),
    rightOnly: count('rightOnly'),
    different: count('different'),
    typeDiff: count('typeDiff'),
    same: count('same'),
    durationMs: Math.max(1, Math.round(performance.now() - started)),
    errors: [],
    truncated: false,
  };
}

function mockEnsureDir(path: string): boolean {
  if (path === '/' || path in DIRS) return true;
  const parent = parentOf(path);
  if (!(parent in DIRS)) {
    if (!mockEnsureDir(parent)) return false;
  }
  const name = mockBaseName(path);
  const list = (DIRS[parent] ||= []);
  if (!list.some((d) => d.name === name)) {
    list.push({ name, isDir: true, modified: Date.now() });
  }
  DIRS[path] ||= [];
  return true;
}

function mockRemoveDirTree(path: string) {
  for (const e of DIRS[path] || []) {
    if (e.isDir) mockRemoveDirTree(join(path, e.name));
  }
  delete DIRS[path];
}

function mockCopyPath(srcRoot: string, dstRoot: string, rel: string) {
  const src = join(srcRoot, rel);
  const dst = join(dstRoot, rel);
  const srcParent = parentOf(src);
  const srcName = mockBaseName(src);
  const srcDef = (DIRS[srcParent] || []).find((d) => d.name === srcName);
  if (!srcDef) return;
  const dstParent = parentOf(dst);
  const dstName = mockBaseName(dst);
  const dstList = (DIRS[dstParent] ||= []);
  const existingIdx = dstList.findIndex((d) => d.name === dstName);
  if (srcDef.isDir) {
    if (existingIdx >= 0) {
      if (!dstList[existingIdx].isDir) {
        dstList.splice(existingIdx, 1, { name: dstName, isDir: true });
        delete DIRS[dst];
      }
    } else {
      dstList.push({ name: dstName, isDir: true, modified: Date.now() });
    }
    DIRS[dst] ||= [];
    for (const child of DIRS[src] || []) {
      mockCopyPath(src, dst, `${rel}/${child.name}`);
    }
  } else {
    if (existingIdx >= 0) {
      if (dstList[existingIdx].isDir) mockRemoveDirTree(dst);
      dstList.splice(existingIdx, 1, { ...srcDef, name: dstName, modified: Date.now() });
    } else {
      dstList.push({ ...srcDef, name: dstName, modified: Date.now() });
    }
    const content = mockTextContent(src);
    if (content !== null) mockTextOverrides.set(dst, content);
    mockCompareSynced.add(`${dstRoot}\u0000${rel}`);
  }
}

let mockIndexEntriesCache: any[] | null = null;
function mockBuildIndexEntries() {
  const map = new Map<string, any>();
  for (const [dir, list] of Object.entries(DIRS)) {
    if (dir !== '/') {
      map.set(dir, {
        path: dir,
        name: mockBaseName(dir),
        isDir: true,
        size: 0,
        modified: now,
        extension: '',
        hidden: mockBaseName(dir).startsWith('.'),
      });
    }
    for (const e of list) {
      const p = join(dir, e.name);
      map.set(p, {
        path: p,
        name: e.name,
        isDir: e.isDir,
        size: e.isDir ? 0 : e.size || 0,
        modified: e.modified || now,
        extension: e.isDir ? '' : mockExt(e.name),
        hidden: e.name.startsWith('.'),
      });
    }
  }
  return [...map.values()];
}
let mockIndexState = {
  built: false,
  building: false,
  roots: ['/Users/demo', '/Applications'],
  includeHidden: false,
  updatedAt: 0,
  entries: [] as any[],
};

let trashJournal: any[] = [
  {
    id: 't1',
    name: '旧文件.txt',
    trashedPath: `${HOME}/.Trash/旧文件.txt`,
    originalPath: `${HOME}/Documents/旧文件.txt`,
    size: 1024,
    isDir: false,
    deletedAt: now - 3600_000,
  },
  {
    id: 't2',
    name: '旧目录',
    trashedPath: `${HOME}/.Trash/旧目录`,
    originalPath: `${HOME}/Desktop/旧目录`,
    size: 51200,
    isDir: true,
    deletedAt: now - 86400_000,
  },
];

let clipboardState: { paths: string[]; cut: boolean } = { paths: [], cut: false };
let mockClipboardText = '';
let settingsCache: any = null;
  let mockRemoteConnections: any[] = [];
const callbacks = new Map<number, (data: any) => void>();
const listenersByEvent = new Map<string, Set<number>>();
let cbSeq = 1;

function emitEvent(event: string, payload: any) {
  const ids = listenersByEvent.get(event);
  if (!ids) return;
  for (const id of ids) {
    const cb = callbacks.get(id);
    if (cb) cb({ event, id, payload });
  }
}

function join(dir: string, name: string) {
  return dir === '/' ? `/${name}` : `${dir.replace(/\/+$/, '')}/${name}`;
}

function parentOf(path: string) {
  const p = path.replace(/\/+$/, '');
  const i = p.lastIndexOf('/');
  return i <= 0 ? '/' : p.slice(0, i);
}

function extOf(name: string) {
  const i = name.lastIndexOf('.');
  return i > 0 ? name.slice(i + 1).toLowerCase() : '';
}

function entryFromDef(dir: string, def: MockEntryDef, idx: number) {
  const path = join(dir, def.name);
  return {
    name: def.name,
    path,
    isDir: def.isDir,
    isSymlink: false,
    size: def.isDir ? 0 : def.size || 1024,
    modified: def.modified ?? now - idx * 3600_000 * 7,
    created: def.modified ? def.modified - 86400_000 : now - idx * 86400_000 * 20,
    isHidden: def.name.startsWith('.'),
    readonly: false,
    extension: def.isDir ? '' : extOf(def.name),
  };
}

function listDir(path: string) {
  const p = path === '~' ? HOME : path.startsWith('~/') ? join(HOME, path.slice(2)) : path;
  if (p === 'trash://') throw { code: 'NOT_A_DIRECTORY', message: '不是文件夹' };
  const entries = (DIRS[p] || []).map((d, i) => entryFromDef(p, d, i));
  const crumbs: { name: string; path: string }[] = [];
  const parts = p.split('/').filter(Boolean);
  let cur = '';
  crumbs.push({ name: 'Macintosh HD', path: '/' });
  for (const part of parts) {
    cur += '/' + part;
    crumbs.push({ name: part, path: cur });
  }
  return { path: p, breadcrumb: crumbs, entries };
}

function findEntry(path: string): { dir: string; def: MockEntryDef; index: number } | null {
  const dir = parentOf(path);
  const name = path.slice(path.lastIndexOf('/') + 1);
  const arr = DIRS[dir];
  if (!arr) return null;
  const index = arr.findIndex((d) => d.name === name);
  if (index < 0) return null;
  return { dir, def: arr[index], index };
}

function uniqueName(dir: string, name: string): string {
  const list = DIRS[dir] || [];
  const has = (n: string) => list.some((d) => d.name.toLowerCase() === n.toLowerCase());
  if (!has(name)) return name;
  const idx = name.lastIndexOf('.');
  const stem = idx > 0 ? name.slice(0, idx) : name;
  const ext = idx > 0 ? name.slice(idx) : '';
  for (let i = 1; i < 1000; i++) {
    const cand = `${stem} (${i})${ext}`;
    if (!has(cand)) return cand;
  }
  return name + ' (copy)';
}

let taskSeq = 1;

async function invoke(cmd: string, args: any = {}): Promise<any> {
  switch (cmd) {
    case 'get_home':
      return HOME;
    case 'take_open_paths':
      return [];
    case 'list_dir':
      return listDir(args.path);
    case 'list_shared':
      return [
        {
          name: '1、Linux零基础快速入门到精通',
          path: `${HOME}/Documents/Linux入门`,
          isDir: true, isSymlink: false, size: 0,
          modified: now, created: now, isHidden: false, readonly: false, extension: '',
        },
        {
          name: '“demo”的公共文件夹',
          path: `${HOME}/Public`,
          isDir: true, isSymlink: false, size: 0,
          modified: now, created: now, isHidden: false, readonly: false, extension: '',
        },
      ];
    case 'get_sidebar':
      return {
        places: [
          { name: '主目录', path: HOME, icon: 'home' },
          { name: '桌面', path: `${HOME}/Desktop`, icon: 'desktop' },
          { name: '文稿', path: `${HOME}/Documents`, icon: 'documents' },
          { name: '下载', path: `${HOME}/Downloads`, icon: 'downloads' },
          { name: '图片', path: `${HOME}/Pictures`, icon: 'image' },
          { name: '视频', path: `${HOME}/Movies`, icon: 'video' },
          { name: '音乐', path: `${HOME}/Music`, icon: 'audio' },
          { name: '应用程序', path: '/Applications', icon: 'applications' },
          { name: 'iCloud 云盘', path: `${HOME}/Library/Mobile Documents/com~apple~CloudDocs`, icon: 'cloud' },
          { name: '网络位置', path: '/Volumes', icon: 'network' },
          { name: '共享', path: 'shared://', icon: 'share' },
          { name: '回收站', path: 'trash://', icon: 'trash' },
        ],
        volumes: MOCK_VOLUMES,
      };
    case 'complete_path': {
      const raw = String(args.input || '');
      const base = raw.includes('/') ? raw.slice(0, raw.lastIndexOf('/') + 1) : '';
      const listing = DIRS[raw.slice(0, raw.lastIndexOf('/')) || '/'] || [];
      return listing
        .filter((d) => d.isDir && !d.name.startsWith('.'))
        .map((d) => `${base}${d.name}/`)
        .slice(0, 10);
    }
    case 'get_properties': {
      const p = String(args.path);
      const found = findEntry(p);
      const name = p.slice(p.lastIndexOf('/') + 1) || '/';
      const isDir = found?.def.isDir ?? true;
      return {
        name,
        path: p,
        isDir,
        isSymlink: false,
        symlinkTarget: null,
        size: found?.def.size || 0,
        diskUsage: found?.def.size || 0,
        entries: isDir ? (DIRS[p]?.length || 0) : 0,
        created: now - 86400_000 * 30,
        modified: now - 3600_000 * 5,
        accessed: now - 3600_000,
        hidden: name.startsWith('.'),
        readonly: false,
        mode: isDir ? '755' : '644',
        extension: isDir ? '' : extOf(name),
        tags: [],
        comment: '',
      };
    }
    case 'create_folder': {
      const arr = (DIRS[args.parent] ||= []);
      if (arr.some((d) => d.name === args.name)) throw { code: 'ALREADY_EXISTS', message: `“${args.name}”已存在` };
      arr.push({ name: args.name, isDir: true, modified: Date.now() });
      DIRS[join(args.parent, args.name)] = [];
      return join(args.parent, args.name);
    }
    case 'create_file': {
      const arr = (DIRS[args.parent] ||= []);
      if (arr.some((d) => d.name === args.name)) throw { code: 'ALREADY_EXISTS', message: `“${args.name}”已存在` };
      arr.push({ name: args.name, isDir: false, size: 0, modified: Date.now() });
      return join(args.parent, args.name);
    }
    case 'create_symlink': {
      const arr = (DIRS[args.dir] ||= []);
      const base = String(args.target).slice(String(args.target).lastIndexOf('/') + 1);
      const nm = uniqueName(args.dir, `${base} - 快捷方式`);
      arr.push({ name: nm, isDir: false, size: 0, modified: Date.now() });
      return join(args.dir, nm);
    }
    case 'plugin:dialog|open':
      if (args && args.options && args.options.filters) {
        return '/Applications/文本编辑.app';
      }
      if (args && args.options && args.options.directory === false) {
        return ['/Users/demo/Desktop/待办.txt'];
      }
      return '/Users/demo/Desktop';
    case 'rename_path': {
      const found = findEntry(args.path);
      if (!found) throw { code: 'NOT_FOUND', message: '文件不存在' };
      const arr = DIRS[found.dir];
      if (arr.some((d, i) => i !== found.index && d.name === args.newName)) {
        throw { code: 'ALREADY_EXISTS', message: `“${args.newName}”已存在` };
      }
      const def = arr[found.index];
      const oldPath = join(found.dir, def.name);
      const newPath = join(found.dir, args.newName);
      def.name = args.newName;
      if (def.isDir && DIRS[oldPath]) {
        DIRS[newPath] = DIRS[oldPath];
        delete DIRS[oldPath];
      }
      return newPath;
    }
    case 'plan_transfer': {
      const conflicts: any[] = [];
      const dest = String(args.dest);
      for (const s of args.sources as string[]) {
        const name = s.slice(s.lastIndexOf('/') + 1);
        const target = join(dest, name);
        const same = s === target;
        if (same && args.op === 'move') continue;
        const exists = !!findEntry(target) || (DIRS[target] !== undefined && target !== '/');
        if (exists || same) {
          conflicts.push({ source: s, target, name, isDir: !!findEntry(s)?.def.isDir, same });
        }
      }
      return conflicts;
    }
    case 'start_transfer': {
      const req = args.req;
      const taskId = `t${taskSeq++}`;
      const totalBytes = req.sources.length * 1024 * 1024;
      setTimeout(() => {
        emitEvent('transfer-progress', {
          taskId,
          status: 'running',
          op: req.op,
          currentName: req.sources[0].slice(req.sources[0].lastIndexOf('/') + 1),
          index: 0,
          total: req.sources.length,
          bytesDone: Math.floor(totalBytes * 0.45),
          bytesTotal: totalBytes,
          speed: 42 * 1024 * 1024,
          error: null,
          dest: req.dest,
          doneItems: 0,
          failedItems: 0,
        });
      }, 150);
      setTimeout(() => {
        for (const s of req.sources as string[]) {
          const found = findEntry(s);
          const name = s.slice(s.lastIndexOf('/') + 1);
          if (!found) continue;
          const arr = (DIRS[req.dest] ||= []);
          const policy = req.decisions?.[s] || 'keepBoth';
          if (arr.some((d) => d.name === name)) {
            if (policy === 'skip') continue;
            if (policy === 'keepBoth') {
              const nn = uniqueName(req.dest, name);
              arr.push({ ...found.def, name: nn, modified: Date.now() });
            } else {
              const idx = arr.findIndex((d) => d.name === name);
              arr[idx] = { ...found.def, modified: Date.now() };
            }
          } else {
            arr.push({ ...found.def, modified: Date.now() });
          }
          if (req.op === 'move') {
            const srcArr = DIRS[found.dir];
            if (srcArr) srcArr.splice(found.index, 1);
          }
        }
        emitEvent('transfer-progress', {
          taskId,
          status: 'done',
          op: req.op,
          currentName: '',
          index: req.sources.length,
          total: req.sources.length,
          bytesDone: totalBytes,
          bytesTotal: totalBytes,
          speed: 42 * 1024 * 1024,
          error: null,
          dest: req.dest,
          doneItems: req.sources.length,
          failedItems: 0,
        });
      }, 1200);
      return taskId;
    }
    case 'pause_task':
    case 'cancel_task':
      return null;
    case 'trash_delete': {
      const out: any[] = [];
      for (const p of args.paths as string[]) {
        const found = findEntry(p);
        if (!found) continue;
        const name = p.slice(p.lastIndexOf('/') + 1);
        DIRS[found.dir].splice(found.index, 1);
        const entry = {
          id: `t${Date.now()}-${Math.random()}`,
          name,
          trashedPath: `${HOME}/.Trash/${name}`,
          originalPath: p,
          size: found.def.size || 0,
          isDir: found.def.isDir,
          deletedAt: Date.now(),
        };
        trashJournal.push(entry);
        out.push(entry);
      }
      return out;
    }
    case 'trash_list':
      return [...trashJournal];
    case 'trash_restore': {
      const ids = new Set(args.ids as string[]);
      const restored: string[] = [];
      const remain: any[] = [];
      for (const e of trashJournal) {
        if (ids.has(e.id)) {
          const parent = parentOf(e.originalPath);
          const arr = (DIRS[parent] ||= []);
          const nm = uniqueName(parent, e.name);
          arr.push({ name: nm, isDir: e.isDir, size: e.size, modified: Date.now() });
          if (e.isDir) DIRS[join(parent, nm)] = [];
          restored.push(join(parent, nm));
        } else remain.push(e);
      }
      trashJournal = remain;
      return restored;
    }
    case 'trash_purge':
    case 'trash_purge_old':
      return 0;
    case 'trash_empty': {
      if (cmd === 'trash_empty') trashJournal = [];
      else {
        const ids = new Set(args.ids as string[]);
        trashJournal = trashJournal.filter((e) => !ids.has(e.id));
      }
      return null;
    }
    case 'permanent_delete': {
      for (const p of args.paths as string[]) {
        const found = findEntry(p);
        if (found) DIRS[found.dir].splice(found.index, 1);
      }
      return null;
    }
    case 'undo':
    case 'redo':
      return { message: cmd === 'undo' ? '已撤销' : '已重做', status: { canUndo: false, canRedo: false } };
    case 'history_status':
      return { canUndo: true, canRedo: false };
    case 'search_start': {
      const searchId = 's1';
      const q = String(args.query).toLowerCase();
      const root = String(args.root);
      const hits: any[] = [];
      for (const [dir, arr] of Object.entries(DIRS)) {
        if (dir !== root && !dir.startsWith(root === '/' ? '/' : root + '/')) continue;
        arr.forEach((d, i) => {
          if (d.name.toLowerCase().includes(q)) {
            const en = entryFromDef(dir, d, i);
            hits.push({ name: en.name, path: en.path, parent: dir, isDir: en.isDir, size: en.size, modified: en.modified });
          }
        });
      }
      setTimeout(() => {
        if (hits.length) emitEvent('search-result', { searchId, entries: hits });
      }, 200);
      setTimeout(() => emitEvent('search-done', { searchId, total: hits.length, cancelled: false }), 350);
      return searchId;
    }
    case 'search_cancel':
      return null;
    case 'watch_dir':
      return null;
    case 'clipboard_set_files':
      clipboardState = { paths: [...args.paths], cut: !!args.cut };
      return null;
    case 'clipboard_get_files':
      return { ...clipboardState };
    case 'clipboard_write_text':
      mockClipboardText = String(args.text || '');
      return null;
    case 'clipboard_read_text':
      return mockClipboardText;
    case 'clipboard_mark_cut_done':
      clipboardState = { paths: [], cut: false };
      return null;
    case 'open_path':
    case 'open_with':
    case 'open_paths':
    case 'open_with_many':
    case 'reveal_in_finder':
    case 'open_terminal':
    case 'open_full_disk_access_settings':
      return null;
    case 'quick_look_toggle':
      return true;
    case 'close_quick_look':
      return null;
    case 'list_apps':
      return [
        { name: '文本编辑', path: '/System/Applications/TextEdit.app' },
        { name: '终端', path: '/System/Applications/Utilities/Terminal.app' },
        { name: '预览', path: '/System/Applications/Preview.app' },
        { name: '浏览器', path: '/Applications/Safari.app' },
      ];
    case 'has_full_disk_access':
      return true;
    case 'load_settings':
      return settingsCache;
    case 'save_settings':
      settingsCache = args.settings;
      return null;
    case 'load_window_states':
      return {};
    case 'save_window_state':
    case 'remove_window_state':
      return null;
    case 'plugin:event|listen': {
      const set = listenersByEvent.get(args.event) || new Set<number>();
      set.add(args.handler);
      listenersByEvent.set(args.event, set);
      return args.handler;
    }
    case 'plugin:event|unlisten': {
      const set = listenersByEvent.get(args.event);
      if (set) set.delete(args.eventId);
      return null;
    }
    case 'plugin:event|emit':
      emitEvent(args.event, args.payload);
      return null;
    case 'rename_many': {
      const out: string[] = [];
      for (const it of args.items as { from: string; toName: string }[]) {
        const found = findEntry(it.from);
        if (found) {
          const oldPath = join(found.dir, found.def.name);
          found.def.name = it.toName;
          const newPath = join(found.dir, it.toName);
          if (found.def.isDir && DIRS[oldPath]) {
            DIRS[newPath] = DIRS[oldPath];
            delete DIRS[oldPath];
          }
          out.push(newPath);
        }
      }
      return out;
    }
    case 'archive_list': {
      const isEnc = String(args.path || '').includes('加密');
      return [
        { name: 'docs/', size: 0, compressedSize: 0, modified: now, isDir: true, encrypted: false },
        { name: 'docs/readme.txt', size: 1200, compressedSize: 640, modified: now, isDir: false, encrypted: isEnc },
        { name: '图片.png', size: 1830000, compressedSize: 1700000, modified: now, isDir: false, encrypted: isEnc },
        { name: '发布说明.md', size: 4200, compressedSize: 1800, modified: now, isDir: false, encrypted: isEnc },
      ];
    }
    case 'archive_extract': {
      if (String(args.path || '').includes('加密') && args.password !== '123456') {
        throw { code: 'PASSWORD_REQUIRED', message: '密码错误或需要密码' };
      }
      const id = `a${now_millis_mock()}`;
      setTimeout(() => {
        emitEvent('archive-progress', { taskId: id, status: 'running', currentName: 'docs/readme.txt', done: 1, total: 3 });
      }, 100);
      setTimeout(() => {
        emitEvent('archive-progress', { taskId: id, status: 'done', currentName: '', done: 3, total: 3 });
      }, 500);
      await new Promise((r) => setTimeout(r, 650));
      return 3;
    }
    case 'archive_verify_password': {
      if (String(args.path || '').includes('加密') && args.password !== '123456') {
        throw { code: 'PASSWORD_REQUIRED', message: '密码错误或需要密码' };
      }
      return true;
    }
    case 'client_log':
    case 'set_app_language':
    case 'begin_file_drag':
      return null;
    case 'archive_compress':
    case 'archive_compress_advanced': {
      const arr = (DIRS[args.destDir] ||= []);
      const fmt = args.options?.format === '7z' ? '7z' : args.options?.format === 'tar.gz' ? 'tar.gz' : 'zip';
      const nm = uniqueName(args.destDir, args.options?.name ? `${args.options.name}.${fmt}` : `压缩文件.${fmt}`);
      arr.push({ name: nm, isDir: false, size: 1024, modified: Date.now() });
      return join(args.destDir, nm);
    }
    case 'archive_add_files':
    case 'archive_remove_entries':
      return null;
    case 'history_list':
      return {
        entries: [
          { id: 3, time: now - 60000, description: '复制 2 项', kind: 'op' },
          { id: 2, time: now - 120000, description: '重命名 README.md → 说明.md', kind: 'op' },
          { id: 1, time: now - 180000, description: '新建文件夹 新建文件夹', kind: 'op' },
        ],
        status: { canUndo: true, canRedo: false },
      };
    case 'set_history_recording':
      return null;
    case 'open_url':
      return null;
    case 'set_file_tags':
    case 'set_file_comment':
    case 'set_file_time':
      return null;
    case 'dup_start': {
      const id = String(args.root || 'd1');
      setTimeout(() => {
        emitEvent('dup-progress', { id, phase: 'scan', scanned: 120, total: 0, current: '/Users/demo/Downloads/发票.pdf', hashed: 0 });
      }, 150);
      setTimeout(() => {
        emitEvent('dup-progress', { id, phase: 'hash', scanned: 120, total: 6, current: '/Users/demo/Downloads/发票.pdf', hashed: 4 });
      }, 400);
      setTimeout(() => {
        emitEvent('dup-done', {
          id,
          groups: [
            { hash: 'abc123', size: 1830000, files: ['/Users/demo/Pictures/壁纸.jpg', '/Users/demo/Downloads/壁纸副本.jpg'] },
            { hash: 'def456', size: 1200, files: ['/Users/demo/Documents/README.md', '/Users/demo/Desktop/README.md'] },
          ],
          totalWasted: 1831200,
          cancelled: false,
        });
      }, 700);
      return id;
    }
    case 'dup_cancel':
      return null;
    case 'eject_volume': {
      const idx = MOCK_VOLUMES.findIndex((v) => v.path === args.path);
      if (idx >= 0) MOCK_VOLUMES.splice(idx, 1);
      return null;
    }
    case 'compute_file_hash':
      return 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855';
    case 'set_file_attr':
      return null;
    case 'read_text_preview': {
      const p = String(args.path);
      const content = mockTextContent(p);
      if (content === null) {
        return { content: '', truncated: false, size: 256, binary: true };
      }
      return { content, truncated: false, size: content.length, binary: false };
    }
    case 'plugin:window|scale_factor':
      return 1;
    case 'plugin:window|outer_position':
      return { x: 0, y: 0 };
    case 'plugin:window|outer_size':
      return { width: 1280, height: 820 };
    case 'plugin:window|is_maximized':
      return false;
    case 'plugin:window|set_size':
    case 'plugin:window|set_position':
    case 'plugin:window|maximize':
    case 'plugin:window|unmaximize':
    case 'plugin:window|set_focus':
    case 'plugin:window|set_title':
    case 'plugin:webview|create_webview_window':
      return null;
    case 'plugin:updater|check':
      return null;
    case 'get_thumbnail': {
      const name = String(args.path).split('/').pop() || 'file';
      const ext = name.split('.').pop()?.toLowerCase() || '';
      const video = ['mp4', 'mov', 'avi', 'mkv', 'webm', 'm4v'].includes(ext);
      const pdf = ext === 'pdf';
      const color = video ? '#7950f2' : pdf ? '#e03131' : '#2b8a3e';
      const label = video ? '▶' : pdf ? 'PDF' : 'IMG';
      const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${color}"/><stop offset="1" stop-color="#ffd43b"/></linearGradient></defs><rect width="128" height="128" fill="url(#g)"/><text x="64" y="76" font-size="28" text-anchor="middle" fill="white" font-family="sans-serif">${label}</text></svg>`;
      return 'data:image/svg+xml;utf8,' + encodeURIComponent(svg);
    }
    case 'paths_same_volume':
      return true;
    case 'read_hex_preview':
      return {
        size: 256,
        content: '00000000  48 65 6C 6C 6F 2C 20 57  69 6E 46 69 6C 65 21 0A  |Hello, WinFile!|\n00000010  00 01 02 03 04 05 06 07  08 09 0A 0B 0C 0D 0E 0F  |................|',
        truncated: false,
      };
    case 'read_office_preview':
      return {
        kind: 'docx',
        content: 'WinFile 文档预览示例\n\n这是 Office 文档的文本内容预览。',
        truncated: false,
      };
    case 'media_metadata':
      return [
        { label: '尺寸', value: '1920 × 1080' },
        { label: '相机品牌', value: 'Apple' },
        { label: '相机型号', value: 'iPhone 15 Pro' },
        { label: '光圈', value: '1.78' },
        { label: 'ISO', value: '64' },
      ];
    case 'write_text_file': {
      const p = String(args.path);
      const content = String(args.content ?? '');
      mockTextOverrides.set(p, content);
      if (mockEnsureDir(parentOf(p))) {
        const parent = parentOf(p);
        const name = mockBaseName(p);
        const list = (DIRS[parent] ||= []);
        const idx = list.findIndex((d) => d.name === name);
        const def = { name, isDir: false, size: content.length, modified: Date.now() };
        if (idx >= 0) list.splice(idx, 1, def);
        else list.push(def);
      }
      return null;
    }
    case 'archive_preview_entry': {
      const name = String(args.entry || '');
      if (/\.(png|jpe?g|gif|webp|bmp|svg)$/i.test(name)) {
        return {
          kind: 'image',
          content: null,
          dataUrl:
            'data:image/svg+xml;utf8,' +
            encodeURIComponent(
              '<svg xmlns="http://www.w3.org/2000/svg" width="240" height="160"><rect width="240" height="160" fill="#4dabf7"/><text x="120" y="90" font-size="22" text-anchor="middle" fill="white" font-family="sans-serif">Preview</text></svg>'
            ),
        };
      }
      if (/\.(txt|md|json|csv|log|xml)$/i.test(name)) {
        return { kind: 'text', content: `压缩包内文本预览：${name}\n\n示例内容。`, dataUrl: null };
      }
      return { kind: 'binary', content: '该条目暂不支持直接预览', dataUrl: null };
    }
    case 'list_share_services':
      return ['隔空投送', '邮件', '信息'];
    case 'share_with_service':
    case 'set_default_app':
    case 'set_recent_files':
      return null;
    case 'take_service_paths':
      return [];
    case 'remote_list_connections':
      return mockRemoteConnections;
    case 'remote_save_connection': {
      const input = args.input || {};
      const exists = mockRemoteConnections.find(
        (c) => (input.id && c.id === input.id) || (!input.id && c.name === input.name)
      );
      const saved = {
        id: exists?.id || `rc-${Date.now()}`,
        name: String(input.name || ''),
        protocol: String(input.protocol || 'sftp'),
        host: String(input.host || ''),
        port: Number(input.port || 0),
        username: String(input.username || ''),
        hasPassword: !!(input.password || exists?.hasPassword),
        share: String(input.share || ''),
        root: String(input.root || ''),
        timeoutSeconds: Number(input.timeoutSeconds || 15),
        proxyType: String(input.proxyType || 'none'),
        proxyHost: String(input.proxyHost || ''),
        proxyPort: Number(input.proxyPort || 0),
        proxyUsername: String(input.proxyUsername || ''),
        hasProxyPassword: !!(input.proxyPassword || exists?.hasProxyPassword),
      };
      if (exists) Object.assign(exists, saved);
      else mockRemoteConnections.push(saved);
      return saved;
    }
    case 'remote_delete_connection':
      mockRemoteConnections = mockRemoteConnections.filter((c) => c.id !== args.id);
      return null;
    case 'remote_duplicate_connection': {
      const src = mockRemoteConnections.find((c) => c.id === args.id);
      if (!src) throw { code: 'NOT_FOUND', message: '远程连接不存在' };
      const copy = {
        ...src,
        id: `rc-${Date.now()}`,
        name: `${src.name} 副本`,
      };
      mockRemoteConnections.push(copy);
      return copy;
    }
    case 'remote_test_connection':
      return '2 个条目';
    case 'remote_list_dir': {
      const rel = String(args.path || '/');
      const connId = String(args.id || '');
      const base = `remote://${connId}${rel === '/' ? '' : rel}`;
      if (rel === '/') {
        return [
          { name: 'docs', isDir: true, isSymlink: false, size: 0, modified: Date.now() - 3600_000, extension: '', readonly: false },
          { name: 'hello.txt', isDir: false, isSymlink: false, size: 31, modified: Date.now() - 7200_000, extension: 'txt', readonly: false },
        ];
      }
      if (rel === '/docs') {
        return [
          { name: 'note.md', isDir: false, isSymlink: false, size: 120, modified: Date.now() - 86400_000, extension: 'md', readonly: false },
        ];
      }
      void base;
      return [];
    }
    case 'remote_create_dir':
    case 'remote_rename':
    case 'remote_delete':
    case 'remote_upload':
    case 'remote_download':
      return null;
    case 'remote_fetch_temp':
      return `/tmp/remote-mock-${String(args.path || '').split('/').pop()}`;
    case 'remote_start_transfer': {
      const req = args.req || {};
      const paths: string[] = Array.isArray(req.paths) ? req.paths : [];
      const taskId = `r-mock-${Date.now()}`;
      const total = Math.max(1, paths.length);
      const names = paths.map((p) => String(p).split('/').pop() || String(p));
      const base = {
        taskId,
        kind: 'remote',
        op: req.op || 'upload',
        connectionId: req.id || '',
        connectionName: '远程连接',
        protocol: 'sftp',
        currentName: names[0] || '',
        index: 0,
        total: paths.length,
        bytesDone: 0,
        bytesTotal: 0,
        speed: 0,
        error: null,
        dest: req.dest || '/',
        doneItems: 0,
        failedItems: 0,
        failed: [],
      };
      emitEvent('remote-transfer-progress', { ...base, status: 'running' });
      setTimeout(() => {
        emitEvent('remote-transfer-progress', {
          ...base,
          status: 'done',
          index: paths.length - 1,
          doneItems: paths.length,
          bytesDone: 1024 * 1024,
          bytesTotal: 1024 * 1024,
          speed: 1024 * 1024,
        });
      }, 700 + total * 120);
      return taskId;
    }
    case 'remote_ping_connection':
      return 18;
    case 'cleaner_scan': {
      const now = Date.now();
      const categories = [
        {
          id: 'temp',
          name: '临时文件',
          description: '超过 24 小时的临时文件，清理后不影响正常使用',
          totalSize: 4194304,
          fileCount: 12,
          items: [
            {
              path: '/tmp/demo-setup.tmp',
              name: 'demo-setup.tmp',
              ruleId: 'temp',
              ruleLabel: '用户临时文件',
              size: 3145728,
              fileCount: 1,
              isDir: false,
              files: [
                {
                  path: '/tmp/demo-setup.tmp',
                  name: 'demo-setup.tmp',
                  size: 3145728,
                  modified: now - 2 * 86400000,
                },
              ],
            },
            {
              path: '/tmp/old-logs',
              name: 'old-logs',
              ruleId: 'temp',
              ruleLabel: '用户临时文件',
              size: 1048576,
              fileCount: 11,
              isDir: true,
              files: [
                {
                  path: '/tmp/old-logs/app.log',
                  name: 'app.log',
                  size: 786432,
                  modified: now - 3 * 86400000,
                },
                {
                  path: '/tmp/old-logs/old.log',
                  name: 'old.log',
                  size: 262144,
                  modified: now - 5 * 86400000,
                },
              ],
            },
          ],
        },
        {
          id: 'cache',
          name: '应用缓存',
          description: '应用与浏览器缓存，清理后会自动重建',
          totalSize: 157286400,
          fileCount: 320,
          items: [
            {
              path: '/Users/demo/Library/Caches/com.example.app',
              name: 'com.example.app',
              ruleId: 'cache',
              ruleLabel: '用户应用缓存',
              size: 157286400,
              fileCount: 320,
              isDir: true,
              files: [
                {
                  path: '/Users/demo/Library/Caches/com.example.app/data.bin',
                  name: 'data.bin',
                  size: 104857600,
                  modified: now - 86400000,
                },
                {
                  path: '/Users/demo/Library/Caches/com.example.app/index.db',
                  name: 'index.db',
                  size: 52428800,
                  modified: now - 2 * 86400000,
                },
              ],
            },
          ],
        },
        {
          id: 'logs',
          name: '日志与崩溃报告',
          description: '应用日志、崩溃转储与诊断报告',
          totalSize: 2097152,
          fileCount: 6,
          items: [
            {
              path: '/Users/demo/Library/Logs/DiagnosticReports',
              name: 'DiagnosticReports',
              ruleId: 'logs',
              ruleLabel: '用户日志与诊断报告',
              size: 2097152,
              fileCount: 6,
              isDir: true,
              files: [
                {
                  path: '/Users/demo/Library/Logs/DiagnosticReports/crash.ips',
                  name: 'crash.ips',
                  size: 2097152,
                  modified: now - 4 * 86400000,
                },
              ],
            },
          ],
        },
      ];
      const enabledCats = Array.isArray(args.categories)
        ? (args.categories as string[])
        : ['temp', 'cache', 'logs'];
      const visibleCategories = categories.filter((c) => enabledCats.includes(c.id));
      if (args.includePersonal && enabledCats.includes('personal')) {
        visibleCategories.push({
          id: 'personal',
          name: '个人文档',
          description: '桌面、文档、下载中超过 24 小时的临时/备份文件与系统残留文件',
          totalSize: 3145728,
          fileCount: 3,
          items: [
            {
              path: '/Users/demo/Downloads/setup.exe.tmp',
              name: 'setup.exe.tmp',
              ruleId: 'personal',
              ruleLabel: 'Downloads · 个人文档',
              size: 2097152,
              fileCount: 1,
              isDir: false,
              files: [
                {
                  path: '/Users/demo/Downloads/setup.exe.tmp',
                  name: 'setup.exe.tmp',
                  size: 2097152,
                  modified: now - 2 * 86400000,
                },
              ],
            },
            {
              path: '/Users/demo/Documents/report.docx.bak',
              name: 'report.docx.bak',
              ruleId: 'personal',
              ruleLabel: 'Documents · 个人文档',
              size: 1048576,
              fileCount: 1,
              isDir: false,
              files: [
                {
                  path: '/Users/demo/Documents/report.docx.bak',
                  name: 'report.docx.bak',
                  size: 1048576,
                  modified: now - 4 * 86400000,
                },
              ],
            },
          ],
        });
      }
      return {
        categories: visibleCategories,
        totalSize: visibleCategories.reduce((sum, c) => sum + c.totalSize, 0),
        totalFiles: visibleCategories.reduce((sum, c) => sum + c.fileCount, 0),
        scanned: args.includePersonal ? 5120 : 3862,
        cancelled: false,
        durationMs: 1234,
        errors: [],
      };
    }
    case 'cleaner_list_children': {
      const p = String(args.path || '');
      if (p === '/tmp/old-logs') {
        return [
          { path: '/tmp/old-logs/nested', name: 'nested', isDir: true, size: 1048576, fileCount: 11, modified: Date.now() - 3 * 86400000 },
          { path: '/tmp/old-logs/app.log', name: 'app.log', isDir: false, size: 786432, fileCount: 1, modified: Date.now() - 3 * 86400000 },
          { path: '/tmp/old-logs/old.log', name: 'old.log', isDir: false, size: 262144, fileCount: 1, modified: Date.now() - 5 * 86400000 },
        ];
      }
      if (p === '/tmp/old-logs/nested') {
        return [
          { path: '/tmp/old-logs/nested/a.txt', name: 'a.txt', isDir: false, size: 524288, fileCount: 1, modified: Date.now() - 4 * 86400000 },
          { path: '/tmp/old-logs/nested/b.txt', name: 'b.txt', isDir: false, size: 524288, fileCount: 1, modified: Date.now() - 4 * 86400000 },
        ];
      }
      if (p === '/Users/demo/Library/Caches/com.example.app') {
        return [
          { path: '/Users/demo/Library/Caches/com.example.app/Cache_Data', name: 'Cache_Data', isDir: true, size: 104857600, fileCount: 300, modified: Date.now() - 86400000 },
          { path: '/Users/demo/Library/Caches/com.example.app/index.db', name: 'index.db', isDir: false, size: 52428800, fileCount: 1, modified: Date.now() - 2 * 86400000 },
        ];
      }
      if (p === '/Users/demo/Library/Caches/com.example.app/Cache_Data') {
        return [
          { path: '/Users/demo/Library/Caches/com.example.app/Cache_Data/data.bin', name: 'data.bin', isDir: false, size: 104857600, fileCount: 1, modified: Date.now() - 86400000 },
        ];
      }
      if (p === '/Users/demo/Library/Logs/DiagnosticReports') {
        return [
          { path: '/Users/demo/Library/Logs/DiagnosticReports/crash.ips', name: 'crash.ips', isDir: false, size: 2097152, fileCount: 1, modified: Date.now() - 4 * 86400000 },
        ];
      }
      return [];
    }
    case 'cleaner_cancel':
      return null;
    case 'cleaner_clean': {
      const count = Array.isArray(args.paths) ? args.paths.length : 0;
      return {
        freedSize: count * 1048576,
        deletedFiles: count,
        cleanedItems: count,
        trashedItems: args.useTrash ? count : 0,
        failed: [],
      };
    }
    case 'cleaner_get_whitelist':
      return [...mockCleanerWhitelist];
    case 'cleaner_add_whitelist': {
      const wp = String(args.path || '');
      if (wp && !mockCleanerWhitelist.includes(wp)) mockCleanerWhitelist.push(wp);
      return [...mockCleanerWhitelist];
    }
    case 'cleaner_remove_whitelist': {
      const wp = String(args.path || '');
      mockCleanerWhitelist = mockCleanerWhitelist.filter((x) => x !== wp);
      return [...mockCleanerWhitelist];
    }
    case 'disk_usage_scan':
      return mockDiskScan(String(args.root || HOME), Number(args.topLimit || 100));
    case 'disk_usage_cancel':
      return null;
    case 'disk_usage_children': {
      const root = String(args.path || HOME);
      const report = mockDiskScan(root, 1);
      return report.children || [];
    }
    case 'disk_usage_children_cancel':
      return null;
    case 'index_status':
      if (!mockIndexState.built && mockIndexState.entries.length === 0) {
        mockIndexState.entries = mockBuildIndexEntries();
        mockIndexState.built = true;
        mockIndexState.updatedAt = Date.now();
      }
      return {
        ready: mockIndexState.entries.length > 0,
        building: false,
        cancelled: false,
        roots: mockIndexState.roots,
        count: mockIndexState.entries.length,
        scanned: mockIndexState.entries.length,
        currentPath: '',
        updatedAt: mockIndexState.updatedAt,
        includeHidden: mockIndexState.includeHidden,
        error: null,
      };
    case 'index_rebuild': {
      mockIndexState.entries = mockBuildIndexEntries();
      mockIndexState.built = true;
      mockIndexState.roots = args.root ? [String(args.root)] : ['/Users/demo', '/Applications'];
      mockIndexState.includeHidden = !!args.includeHidden;
      mockIndexState.updatedAt = Date.now();
      return null;
    }
    case 'index_cancel':
      return null;
    case 'folder_size':
      return mockFolderSize(String(args.path || HOME));
    case 'folder_size_cancel':
      return null;
    case 'compare_folders':
      return mockCompareFolders(args);
    case 'compare_cancel':
      return null;
    case 'compare_sync': {
      const left = String(args.left || '').replace(/\/+$/, '') || '/';
      const right = String(args.right || '').replace(/\/+$/, '') || '/';
      const rels: string[] = Array.isArray(args.relativePaths) ? args.relativePaths : [];
      const dir = args.direction === 'toLeft' ? 'toLeft' : 'toRight';
      const srcRoot = dir === 'toRight' ? left : right;
      const dstRoot = dir === 'toRight' ? right : left;
      for (const rel of rels) mockCopyPath(srcRoot, dstRoot, rel);
      return { copied: rels.length, errors: [] };
    }
    case 'index_search': {
      if (mockIndexState.entries.length === 0) {
        mockIndexState.entries = mockBuildIndexEntries();
        mockIndexState.built = true;
        mockIndexState.updatedAt = Date.now();
      }
      const q = args.query || {};
      const raw = String(q.query || '').trim().toLowerCase();
      const tokens = raw.split(/\s+/).filter(Boolean);
      const nameTokens = tokens.filter((t) => !t.includes('/'));
      const pathTokens = tokens.filter((t) => t.includes('/'));
      const exts = String(q.extension || '')
        .split(/[,;\s]+/)
        .map((x) => x.replace(/^\./, '').toLowerCase())
        .filter(Boolean);
      const kind = String(q.kind || '').toLowerCase();
      const includeHidden = !!q.includeHidden;
      const started = performance.now();
      let matched = mockIndexState.entries.filter((e) => {
        if (e.hidden && !includeHidden) return false;
        if (kind === 'file' && e.isDir) return false;
        if (kind === 'dir' && !e.isDir) return false;
        if (exts.length && (e.isDir || !exts.includes(e.extension))) return false;
        if (q.minSize != null && (e.isDir || e.size < Number(q.minSize))) return false;
        if (q.maxSize != null && (e.isDir || e.size > Number(q.maxSize))) return false;
        if (q.modifiedAfter != null && e.modified < Number(q.modifiedAfter)) return false;
        const lower = e.name.toLowerCase();
        if (!nameTokens.every((t) => lower.includes(t))) return false;
        if (pathTokens.length) {
          const pl = e.path.toLowerCase();
          if (!pathTokens.every((t) => pl.includes(t))) return false;
        }
        return true;
      });
      const score = (e: any) => {
        if (!nameTokens.length) return 3;
        const lower = e.name.toLowerCase();
        if (lower === raw) return 0;
        if (lower.startsWith(nameTokens[0])) return 1;
        return 2;
      };
      const sort = q.sort || 'relevance';
      matched = matched.slice().sort((a, b) => {
        if (sort === 'name') return a.name.localeCompare(b.name) || a.path.localeCompare(b.path);
        if (sort === 'size') return b.size - a.size || a.name.localeCompare(b.name);
        if (sort === 'modified') return b.modified - a.modified || a.name.localeCompare(b.name);
        return (
          score(a) - score(b) ||
          a.name.length - b.name.length ||
          a.path.localeCompare(b.path)
        );
      });
      const total = matched.length;
      const offset = Math.min(Number(q.offset || 0), total);
      const limit = Math.min(2000, Math.max(1, Number(q.limit || 500)));
      return {
        total,
        entries: matched.slice(offset, offset + limit),
        elapsedMs: performance.now() - started,
      };
    }
    case 'plugin:app|version':
      return '0.4.0';
    default:
      console.warn('[mock tauri] unhandled command:', cmd, args);
      return null;
  }
}

function now_millis_mock() {
  return Date.now();
}

function mockAssetUrl(p: string): string {
  const ext = p.split('.').pop()?.toLowerCase() || '';
  const imgExts = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp', 'svg', 'heic'];
  if (imgExts.includes(ext)) {
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="600" height="400"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#2b8a3e"/><stop offset="1" stop-color="#ffd43b"/></linearGradient></defs><rect width="600" height="400" fill="url(#g)"/><text x="300" y="210" font-size="42" text-anchor="middle" fill="white" font-family="sans-serif">${p.split('/').pop()}</text></svg>`;
    return 'data:image/svg+xml;utf8,' + encodeURIComponent(svg);
  }
  if (ext === 'pdf') {
    return 'data:text/html;charset=utf-8,' + encodeURIComponent('<html><body style="font-family:sans-serif;padding:24px"><h2>PDF 预览（Mock）</h2><p>真实环境中使用系统 PDF 渲染。</p></body></html>');
  }
  return '';
}

const internals = {
  invoke,
  transformCallback(cb: (data: any) => void, _once = false) {
    const id = cbSeq++;
    callbacks.set(id, cb);
    return id;
  },
  unregisterCallback(id: number) {
    callbacks.delete(id);
  },
  convertFileSrc: (p: string) => mockAssetUrl(p),
  metadata: {
    currentWindow: { label: 'main' },
    currentWebview: { label: 'main' },
  },
};

(window as any).__TAURI_INTERNALS__ = internals;
(window as any).__TAURI_EVENT_PLUGIN_INTERNALS__ = {
  unregisterListener(_event: string, id: number) {
    callbacks.delete(id);
  },
};
console.info('[mock tauri] active (browser preview mode)');
export {};

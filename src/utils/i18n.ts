import zhTWData from './locales/zh-TW.json';
import frData from './locales/fr.json';
import deData from './locales/de.json';
import itData from './locales/it.json';
import esData from './locales/es.json';
import jaData from './locales/ja.json';
import koData from './locales/ko.json';

export type Locale =
  | 'zh-CN'
  | 'zh-TW'
  | 'en-US'
  | 'fr'
  | 'de'
  | 'it'
  | 'es'
  | 'ja'
  | 'ko';
export type LanguageSetting = 'system' | Locale;

export const LOCALE_OPTIONS: { label: string; value: LanguageSetting }[] = [
  { label: '跟随系统', value: 'system' },
  { label: '简体中文', value: 'zh-CN' },
  { label: '繁體中文', value: 'zh-TW' },
  { label: 'English', value: 'en-US' },
  { label: 'Français', value: 'fr' },
  { label: 'Deutsch', value: 'de' },
  { label: 'Italiano', value: 'it' },
  { label: 'Español', value: 'es' },
  { label: '日本語', value: 'ja' },
  { label: '한국어', value: 'ko' },
];

interface LocaleBundle {
  dict: Record<string, string>;
  patterns: Record<string, string>;
}

const BUNDLES: Partial<Record<Locale, LocaleBundle>> = {
  'zh-TW': zhTWData as unknown as LocaleBundle,
  fr: frData as unknown as LocaleBundle,
  de: deData as unknown as LocaleBundle,
  it: itData as unknown as LocaleBundle,
  es: esData as unknown as LocaleBundle,
  ja: jaData as unknown as LocaleBundle,
  ko: koData as unknown as LocaleBundle,
};

const VALID_LOCALES: Locale[] = [
  'zh-CN',
  'zh-TW',
  'en-US',
  'fr',
  'de',
  'it',
  'es',
  'ja',
  'ko',
];

export function detectSystemLocale(): Locale {
  if (typeof navigator === 'undefined') return 'zh-CN';
  const list =
    navigator.languages && navigator.languages.length > 0
      ? navigator.languages
      : [navigator.language || 'zh-CN'];
  const first = String(list[0] || '').replace('_', '-').toLowerCase();
  if (first.startsWith('zh')) {
    if (
      first.includes('hant') ||
      first.startsWith('zh-tw') ||
      first.startsWith('zh-hk') ||
      first.startsWith('zh-mo')
    ) {
      return 'zh-TW';
    }
    return 'zh-CN';
  }
  const base = first.split('-')[0];
  if (base === 'fr' || base === 'de' || base === 'it' || base === 'es' || base === 'ja' || base === 'ko') {
    return base;
  }
  return 'en-US';
}

export function isLocaleValue(v: unknown): v is Locale {
  return typeof v === 'string' && (VALID_LOCALES as string[]).includes(v);
}

export function resolveLocale(setting: string | undefined): Locale {
  if (setting && (VALID_LOCALES as string[]).includes(setting)) return setting as Locale;
  return detectSystemLocale();
}

const EN: Record<string, string> = {
  '文件': 'File',
  '文件夹': 'Folder',
  '项目': 'Items',
  '位置': 'Location',
  '名称': 'Name',
  '类型': 'Type',
  '大小': 'Size',
  '权限': 'Permissions',
  '只读': 'Read-only',
  '隐藏': 'Hidden',
  '标签': 'Tags',
  '备注': 'Comment',
  '计算': 'Calculate',
  '复制': 'Copy',
  '关闭': 'Close',
  '红色': 'Red',
  '橙色': 'Orange',
  '黄色': 'Yellow',
  '绿色': 'Green',
  '蓝色': 'Blue',
  '紫色': 'Purple',
  '灰色': 'Gray',
  '属性': 'Properties',
  '出错': 'Error',
  '暂停': 'Pause',
  '继续': 'Resume',
  '取消': 'Cancel',
  '完成': 'Done',
  '失败': 'Failed',
  '查找': 'Find',
  '正则': 'Regex',
  '前缀': 'Prefix',
  '后缀': 'Suffix',
  '序号': 'Number',
  '步长': 'Step',
  '位数': 'Digits',
  '移动': 'Move',
  '替换': 'Replace',
  '跳过': 'Skip',
  '重做': 'Redo',
  '刷新': 'Refresh',
  '操作': 'Operation',
  '撤销': 'Undo',
  '时间': 'Time',
  '内容': 'Content',
  '打开': 'Open',
  '修改': 'Modify',
  '重置': 'Reset',
  '压缩': 'Compress',
  '密码': 'Password',
  '显示': 'Show',
  '重试': 'Retry',
  '剪切': 'Cut',
  '链接': 'Link',
  '桌面': 'Desktop',
  '下载': 'Downloads',
  '文稿': 'Documents',
  '删除': 'Delete',
  '图标': 'Icons',
  '查看': 'View',
  '新建': 'New',
  '粘贴': 'Paste',
  '分卷': 'Split',
  '确定': 'OK',
  '单击': 'Click',
  '说明': 'Notes',
  '作者': 'Author',
  '清除': 'Clear',
  '磁盘': 'Disks',
  '推出': 'Eject',
  '主页': 'Home',
  '工具': 'Tools',
  '设置': 'Settings',
  '排序': 'Sort',
  '还原': 'Restore',
  '外观': 'Appearance',
  '主题': 'Theme',
  '浅色': 'Light',
  '深色': 'Dark',
  '标准': 'Normal',
  '紧凑': 'Compact',
  '更新': 'Update',
  '分钟': 'min',
  '总大小': 'Total size',
  '可读写': 'Read & Write',
  '已保存': 'Saved',
  '已完成': 'Done',
  '已取消': 'Cancelled',
  '进行中': 'In progress',
  '已暂停': 'Paused',
  '替换为': 'Replace with',
  '原名称': 'Original name',
  '新名称': 'New name',
  '文件名': 'File name',
  '不分卷': 'No split',
  '共发现': 'Found',
  '复制为': 'Copy as',
  '发送到': 'Send to',
  '回收站': 'Trash',
  '重命名': 'Rename',
  '小图标': 'Small icons',
  '中图标': 'Medium icons',
  '大图标': 'Large icons',
  '超大图标': 'Extra large icons',
  '压缩后': 'Compressed',
  '知道了': 'Got it',
  '未设置': 'Not set',
  '站主页': 'Bilibili',
  '目录树': 'Folder tree',
  '扩展名': 'Extensions',
  '类型列': 'Type column',
  '大小列': 'Size column',
  '列显示': 'Columns',
  '原位置': 'Original location',
  '主题色': 'Accent color',
  '功能区': 'Ribbon',
  '快捷键': 'Shortcuts',
  '稍后再说': 'Later',
  '关闭预览': 'Close preview',
  '加载中…': 'Loading…',
  '个文件夹': 'folders',
  '包含项目': 'Contains',
  '磁盘占用': 'Disk usage',
  '创建时间': 'Created',
  '修改时间': 'Modified',
  '访问时间': 'Accessed',
  '完整路径': 'Full path',
  '文件哈希': 'File hashes',
  '正在复制': 'Copying',
  '正在移动': 'Moving',
  '新扩展名': 'New extension',
  '追加序号': 'Append number',
  '命名模板': 'Naming template',
  '项有错误': 'item(s) failed',
  '全部替换': 'Replace all',
  '全部跳过': 'Skip all',
  '与源相同': 'Same as source',
  '操作历史': 'Operation history',
  '打开方式': 'Open with',
  '复制路径': 'Copy path',
  '冲突检测': 'Conflict check',
  '压缩格式': 'Archive format',
  '分卷大小': 'Split size',
  '开始压缩': 'Start compress',
  '压缩文件': 'Archive',
  '取消扫描': 'Cancel scan',
  '重新扫描': 'Rescan',
  '搜索中…': 'Searching…',
  '修改日期': 'Date modified',
  '所在位置': 'Location',
  '创建日期': 'Date created',
  '复制到…': 'Copy to…',
  '移动到…': 'Move to…',
  '取消隐藏': 'Unhide',
  '取消只读': 'Make writable',
  '设为只读': 'Make read-only',
  '永久删除': 'Delete permanently',
  '快速预览': 'Quick Look',
  '详细信息': 'Details',
  '图标大小': 'Icon size',
  '排序方式': 'Sort by',
  '文本文档': 'Text document',
  '解压到…': 'Extract to…',
  '删除所选': 'Delete selected',
  '输入密码': 'Enter password',
  '范围选择': 'Range select',
  '搜索结果': 'Search results',
  '关于软件': 'About',
  '主要功能': 'Key features',
  '快速访问': 'Quick access',
  '清空列表': 'Clear list',
  '预览窗格': 'Preview pane',
  '双栏模式': 'Dual panes',
  '隐藏文件': 'Hidden files',
  '重复文件': 'Duplicate files',
  '删除时间': 'Deleted',
  '彻底删除': 'Delete permanently',
  '跟随系统': 'System',
  '界面密度': 'Density',
  '界面字体': 'UI font',
  '字体大小': 'Font size',
  '默认视图': 'Default view',
  '大小单位': 'Size unit',
  '最近访问': 'Recent items',
  '键位方案': 'Keymap',
  '显示隐藏文件': 'Show hidden files',
  '显示文件扩展名': 'Show file extensions',
  '删除前确认': 'Confirm before delete',
  '自动关闭进度面板': 'Auto-close transfer panel',
  '自动关闭延时': 'Auto-close delay',
  '文件与显示': 'Files & display',
  '传输与通知': 'Transfer & notifications',
  '记录与隐私': 'History & privacy',
  '文件访问权限': 'File access permission',
  '软件更新': 'Software update',
  '当前版本': 'Current version',
  '自动检查': 'Auto check',
  '快捷键速查': 'Shortcut reference',
  '自定义快捷键': 'Custom shortcuts',
  '自定义快捷键…': 'Custom shortcuts…',
  '批量重命名': 'Batch rename',
  '批量重命名…': 'Batch rename…',
  '查找重复文件': 'Find duplicates',
  '查找重复文件…': 'Find duplicates…',
  '压缩为': 'Compress to',
  '压缩为 ZIP': 'Compress to ZIP',
  '压缩为…（7Z / 加密 / 分卷）': 'Compress to… (7Z / encrypted / split)',
  '关于作者': 'About',
  '新建标签页': 'New tab',
  '新建窗口': 'New window',
  '新建文件夹': 'New folder',
  '新建文本文档': 'New text document',
  '关闭标签页': 'Close tab',
  '关闭其他标签页': 'Close other tabs',
  '关闭右侧标签页': 'Close tabs to the right',
  '复制标签页': 'Duplicate tab',
  '移到回收站': 'Move to Trash',
  '移动到回收站': 'Move to Trash',
  '正在加载…': 'Loading…',
  '回收站为空': 'Trash is empty',
  '返回文件夹': 'Back to folder',
  '清空回收站': 'Empty Trash',
  '请输入密码': 'Please enter password',
  '应用重命名': 'Apply rename',
  '文件管理器': 'File Manager',
  '哈希已复制': 'Hash copied',
  '粘贴到此处': 'Paste here',
  '撤销上一步': 'Undo last step',
  '鼠标与全局': 'Mouse & global',
  '无磁盘信息': 'No disk information',
  '最近访问位置': 'Recent locations',
  '此文件夹为空': 'This folder is empty',
  '应用修改时间': 'Apply modified time',
  '快捷键已更新': 'Shortcut updated',
  '打开系统设置': 'Open System Settings',
  '最近访问文件': 'Recent files',
  '暂无操作记录': 'No history yet',
  '已是最新版本': 'You are up to date',
  '从列表中移除': 'Remove from list',
  '框选多个项目': 'Drag to select items',
  '创建符号链接': 'Create symlink',
  '在终端中打开': 'Open in Terminal',
  '忽略当前版本': 'Ignore this version',
  '全部保留两者': 'Keep both for all',
  '恢复全部默认': 'Reset all to defaults',
  '符号链接目标': 'Symlink target',
  '输入解压密码': 'Enter archive password',
  '要查找的文本': 'Find text',
  '前缀 / 后缀': 'Prefix / suffix',
  '刷新 (F5)': 'Refresh (F5)',
  '没有匹配的应用': 'No matching apps',
  '正在检查更新…': 'Checking for updates…',
  '图片缩放/旋转': 'Image zoom / rotate',
  '框选矩形': 'Selection rectangle',
  '没有匹配的项目': 'No matching items',
  '固定到快速访问': 'Pin to Quick access',
  '正在安装更新…': 'Installing update…',
  '拖拽幽灵': 'Drag ghost',
  '正在下载更新…': 'Downloading update…',
  '保存标签与备注': 'Save tags & comment',
  '修改时间已更新': 'Modified time updated',
  '已恢复默认快捷键': 'Default shortcuts restored',
  '在新标签页中打开': 'Open in new tab',
  '选择同级/子目录': 'Choose sibling / subfolder',
  '没有发现重复文件': 'No duplicate files found',
  '请输入压缩包密码': 'Please enter archive password',
  '重命名 (F2)': 'Rename (F2)',
  '需要文件访问权限': 'File access permission required',
  '已保存标签与备注': 'Tags & comment saved',
  '正在读取压缩包…': 'Reading archive…',
  '留空保持原扩展名': 'Leave empty to keep extension',
  '目录树（懒加载）': 'Folder tree (lazy)',
  '显示/隐藏侧边栏': 'Show/hide sidebar',
  '取消固定快速访问': 'Unpin from Quick access',
  '选择要添加的文件': 'Choose files to add',
  '选择复制到的文件夹': 'Choose destination folder',
  '选择解压目标文件夹': 'Choose extraction folder',
  '显示/隐藏预览窗格': 'Show/hide preview pane',
  '选择单个文件以预览': 'Select a single file to preview',
  '标签与备注（访达）': 'Tags & comment (Finder)',
  '选择移动到的文件夹': 'Choose destination folder',
  '检查或下载更新失败': 'Update check or download failed',
  '请按下新的快捷键…': 'Press a new shortcut…',
  '没有匹配的搜索结果': 'No search results',
  '正在读取应用列表…': 'Loading applications…',
  '右键菜单': 'Context menu',
  '已授权完全磁盘访问': 'Full Disk Access granted',
  '正在解压，请稍候…': 'Extracting, please wait…',
  '快速预览 (空格)': 'Quick Look (Space)',
  '这些项目将被删除': 'These items will be deleted',
  '目标位置存在同名项目': 'A file with the same name exists at the destination',
  '更新已安装，等待重启': 'Update installed, restart required',
  '前进 (Alt+→)': 'Forward (Alt+→)',
  '可选，留空表示不加密': 'Optional, leave empty for no encryption',
  '组重复文件，可释放约': 'duplicate groups, can free about',
  '后退 (Alt+←)': 'Back (Alt+←)',
  '请先勾选要解压的条目': 'Select items to extract first',
  '拖动调整左右窗格宽度': 'Drag to resize panes',
  '保留两者（自动重命名）': 'Keep both (auto rename)',
  '复制 (Ctrl+C)': 'Copy (Ctrl+C)',
  '剪切 (Ctrl+X)': 'Cut (Ctrl+X)',
  '删除 (Delete)': 'Delete (Delete)',
  '粘贴 (Ctrl+V)': 'Paste (Ctrl+V)',
  '重做 (Ctrl+Y)': 'Redo (Ctrl+Y)',
  '上一级 (Alt+↑)': 'Up (Alt+↑)',
  '撤销 (Ctrl+Z)': 'Undo (Ctrl+Z)',
  '下载期间请不要关闭应用。': 'Please do not close the app while downloading.',
  '在 Finder 中显示': 'Reveal in Finder',
  '压缩率更高，需 7zz）': 'Better compression, requires 7zz)',
  '未检测到完全磁盘访问权限': 'Full Disk Access not detected',
  '切换选中 / 取消选中单项': 'Toggle selection of an item',
  '新建窗口 (Ctrl+N)': 'New window (Ctrl+N)',
  '新建标签页 (Ctrl+T)': 'New tab (Ctrl+T)',
  '是': 'Yes',
  '否': 'No',
  '共': 'Total',
  '共 {{ entries.length }} 个条目': 'items',
  '主目录': 'Home',
  '应用程序': 'Applications',
  '图片': 'Pictures',
  '视频': 'Videos',
  '音乐': 'Music',
  'iCloud 云盘': 'iCloud Drive',
  '网络位置': 'Network Locations',
  '修改日期列': 'Date modified column',
  '后退': 'Back',
  '前进': 'Forward',
  '上一级': 'Up',
  '搜索（回车递归搜索当前文件夹）': 'Search (Enter to search recursively)',
  '输入路径并回车（支持 ~ 和相对路径）': 'Enter path and press Enter (supports ~ and relative paths)',
  '编辑完整路径 (Ctrl+L / Alt+D)': 'Edit full path (Ctrl+L / Alt+D)',
  '打开压缩包': 'Open archive',
  'file:// URI': 'file:// URI',
  'Markdown 链接': 'Markdown link',
  '工具栏样式': 'Toolbar style',
  '现代命令栏': 'Modern command bar',
  'Win10 Ribbon 功能区': 'Win10 Ribbon',
  '详细信息列': 'Details columns',
  '1024 进制（KB）': 'Base 1024 (KB)',
  '1000 进制': 'Base 1000',
  'Windows 风格（Ctrl）': 'Windows style (Ctrl)',
  'macOS 风格（Cmd）': 'macOS style (Cmd)',
  '检查更新': 'Check for updates',
  '界面语言': 'Language',
  '系统默认': 'System default',
  '苹方（PingFang SC）': 'PingFang SC',
  '黑体（Heiti SC）': 'Heiti SC',
  '宋体（Songti SC）': 'Songti SC',
  '楷体（Kaiti SC）': 'Kaiti SC',
  '微软雅黑（Microsoft YaHei）': 'Microsoft YaHei',
  '等宽（SF Mono / Menlo）': 'Monospace (SF Mono / Menlo)',
  '小（90%）': 'Small (90%)',
  '标准（100%）': 'Normal (100%)',
  '大（115%）': 'Large (115%)',
  '特大（130%）': 'Extra large (130%)',
  '添加文件…': 'Add files…',
  '压缩包密码': 'Archive password',
  '解锁': 'Unlock',
  '验证': 'Verify',
  '解锁 / 验证': 'Unlock / Verify',
  '请输入解压密码': 'Enter extraction password',
  'ZIP（兼容性好）': 'ZIP (compatible)',
  '7Z（压缩率更高，需 7zz）': '7Z (better compression, requires 7zz)',
  '10 MB': '10 MB',
  '50 MB': '50 MB',
  '100 MB': '100 MB',
  '500 MB': '500 MB',
  '1024 MB': '1024 MB',
  '作者 GitHub': 'Author GitHub',
  'B 站主页': 'Bilibili',
  '本应用为本地工具，不收集任何个人数据。': 'This is a local tool and does not collect any personal data.',
  '已选中': 'Selected',
  '剪切板中': 'Clipboard',
  '个文件': 'files',
  '发现新版本': 'New version available',
  '下载并安装': 'Download & install',
  '立即重启': 'Restart now',
  '更新已安装': 'Update installed',
};

Object.assign(EN, {
  '记录并在侧边栏显示最近访问的位置和文件': 'Record and show recent locations and files in the sidebar',
  '记录并显示操作历史（关闭后隐藏入口且不记录日志，撤销/重做仍可用）': 'Record and show operation history (when off, hides the entry and stops logging; undo/redo still works)',
  '启动时自动检查更新，发现新版本时提示（可在提示框中忽略该版本）。': 'Check for updates on launch and prompt when a new version is available (you can ignore a version).',
  '在 Finder 中显示': 'Reveal in Finder',
  '正在读取压缩包…': 'Reading archive…',
  '共 {{ entries.length }} 个条目': 'items',
  '标签页与窗口': 'Tabs & Windows',
  '文件操作': 'File Operations',
  '选择与导航': 'Selection & Navigation',
  '视图': 'View',
  '鼠标与全局': 'Mouse & Global',
  '新建标签页': 'New Tab',
  '关闭当前标签页': 'Close Current Tab',
  '下一个标签页': 'Next Tab',
  '上一个标签页': 'Previous Tab',
  '新建窗口': 'New Window',
  '移到回收站': 'Move to Trash',
  '永久删除': 'Delete Permanently',
  '快速预览': 'Quick Look',
  '属性': 'Properties',
  '全选': 'Select All',
  '聚焦搜索框': 'Focus Search',
  '编辑地址栏': 'Edit Address Bar',
  '刷新': 'Refresh',
  '后退': 'Back',
  '前进': 'Forward',
  '上一级': 'Up',
  '切换预览窗格': 'Toggle Preview Pane',
  '切换侧边栏': 'Toggle Sidebar',
  '显示/隐藏隐藏文件': 'Show/Hide Hidden Files',
  '查找重复文件': 'Find Duplicates',
  '扫描位置': 'Scan location',
  '正在扫描文件…': 'Scanning files…',
  '取消扫描': 'Cancel Scan',
  '重新扫描': 'Rescan',
  '已勾选': 'Checked',
  '删除所选': 'Delete Selected',
  '默认每组保留第一个，勾选其余项后可删除': 'The first item in each group is kept by default; check others to delete',
  '没有发现重复文件': 'No duplicate files found',
  '选择应用': 'Choose Application',
  '搜索应用…': 'Search apps…',
  '没有匹配的应用': 'No matching apps',
  '正在读取应用列表…': 'Loading applications…',
  '打开方式': 'Open With',
  '发现新版本': 'New version available',
  '稍后再说': 'Later',
  '忽略当前版本': 'Ignore this version',
  '下载并安装': 'Download & Install',
  '更新已安装，等待重启': 'Update installed, restart required',
  '立即重启': 'Restart Now',
  '下载期间请不要关闭应用。': 'Please do not close the app while downloading.',
  '正在下载更新…': 'Downloading update…',
  '正在安装更新…': 'Installing update…',
  '检查更新': 'Check for Updates',
  '正在检查更新…': 'Checking for updates…',
  '已是最新版本': 'You are up to date',
  '检查或下载更新失败': 'Update check or download failed',
  '当前版本': 'Current version',
  '自动检查': 'Auto check',
  '软件更新': 'Software Update',
  '重置': 'Reset',
  '保存': 'Save',
  '默认': 'Default',
  '选择单个文件以预览': 'Select a single file to preview',
  '文本 / Markdown 预览': 'Text / Markdown preview',
  '该文件看起来不是文本文件，无法预览': 'This file does not look like text and cannot be previewed',
  '文件较大，仅显示前一部分内容': 'File is large; showing only the beginning',
  '图片缩放/旋转': 'Image zoom / rotate',
  '适应窗口': 'Fit to window',
  '旋转': 'Rotate',
  '关闭预览': 'Close preview',
  '还原': 'Restore',
  '彻底删除': 'Delete Permanently',
  '原位置': 'Original location',
  '删除时间': 'Deleted',
  '回收站为空': 'Trash is empty',
  '清空回收站': 'Empty Trash',
  '正在复制': 'Copying',
  '正在移动': 'Moving',
  '正在压缩': 'Compressing',
  '已完成': 'Completed',
  '已取消': 'Cancelled',
  '出错': 'Error',
  '暂停': 'Pause',
  '继续': 'Resume',
  '取消': 'Cancel',
  '批量重命名（': 'Batch rename (',
  '项将被重命名': 'items will be renamed',
  '应用重命名': 'Apply Rename',
  '命名模板': 'Naming template',
  '原名称': 'Original name',
  '新名称': 'New name',
  '前缀 / 后缀': 'Prefix / suffix',
  '查找': 'Find',
  '正则': 'Regex',
  '忽略大小写': 'Ignore case',
  '替换为': 'Replace with',
  '序号': 'Number',
  '步长': 'Step',
  '位数': 'Digits',
  '追加序号': 'Append number',
  '目标位置存在同名项目': 'A file with the same name exists at the destination',
  '全部应用：': 'Apply to all:',
  '全部替换': 'Replace All',
  '全部跳过': 'Skip All',
  '全部保留两者': 'Keep Both for All',
  '保留两者（自动重命名）': 'Keep both (auto rename)',
  '与源相同': 'Same as source',
  '替换': 'Replace',
  '跳过': 'Skip',
  '批量重命名…': 'Batch rename…',
  '快捷键速查': 'Shortcut Reference',
  '自定义快捷键': 'Custom Shortcuts',
  '自定义快捷键…': 'Customize Shortcuts…',
  '恢复全部默认': 'Reset all to defaults',
  '已恢复默认快捷键': 'Default shortcuts restored',
  '请按下新的快捷键…': 'Press a new shortcut…',
  '修改': 'Change',
  '该快捷键已被': 'Shortcut already used by',
  '快捷键已更新': 'Shortcut updated',
  '关闭': 'Close',
  '完成': 'Done',
  '设置': 'Settings',
  '文件管理器': 'File Manager',
  '关于软件': 'About',
  '主要功能': 'Key Features',
  '说明': 'Notes',
  '作者': 'Author',
  '作者 GitHub': 'Author GitHub',
  'B 站主页': 'Bilibili',
  '本应用为本地工具，不收集任何个人数据。': 'This is a local tool and does not collect any personal data.',
  '预览': 'Preview',
  '拖动调整宽度': 'Drag to resize',
  '文件夹': 'Folder',
  '文件': 'File',
  '应用程序': 'Applications',
  '图片': 'Pictures',
  '磁盘映像': 'Disk image',
  'Shell 脚本': 'Shell script',
  '云盘与网络': 'Cloud & Network',
  '共享': 'Shared',
  '公共文件夹': 'Public Folder',
  '重新检测': 'Recheck',
  '重启应用': 'Restart App',
  '打开系统设置': 'Open System Settings',
  'zip / tar / gz / 7z / rar / 分卷': 'zip / tar / gz / 7z / rar / split volumes',
  '可读写': 'Read & Write',
  '只读': 'Read-only',
  '隐藏': 'Hidden',
  '2 秒': '2 seconds',
  '3 秒': '3 seconds',
  '5 秒（默认）': '5 seconds (default)',
  '10 秒': '10 seconds',
  '20 秒': '20 seconds',
  '30 秒': '30 seconds',
  '1 分钟': '1 minute',
  '2 分钟': '2 minutes',
  '5 分钟': '5 minutes',
  '小图标': 'Small icons',
  '中图标': 'Medium icons',
  '大图标': 'Large icons',
  '超大图标': 'Extra large icons',
  '网络': 'Network',
  '云盘': 'Cloud drives',
  '文件夹大小': 'Folder size',
  '当前文件夹': 'Current folder',
  '下载': 'Downloads',
  '文稿': 'Documents',
  '音乐': 'Music',
  '视频': 'Videos',
  '读取失败': 'Read failed',
  '打开失败': 'Open failed',
  '正在加载…': 'Loading…',
  '预览：': 'Preview:',
  '扫描位置：': 'Scan location:',
  '正在计算内容哈希…': 'Hashing contents…',
  '已选择': 'Selected',
  '项': 'items',
  '将': 'Move',
  '到': 'to',
  '时发现同名项目，请选择处理方式：': ' already exists at the destination. Choose how to handle it:',
  '已选中': 'Selected',
  '个文件': 'files',
  '，': ', ',
  '项有错误': 'item(s) have errors',
  '第一组': 'Group 1',
  '共': 'Total',
  '包含项目': 'Contains',
  '个文件夹': 'folders',
  '位置': 'Location',
  '完整路径': 'Full path',
  '创建时间': 'Created',
  '修改时间': 'Modified',
  '访问时间': 'Accessed',
  '文件哈希': 'File hashes',
  '计算': 'Calculate',
  '复制': 'Copy',
  '已保存标签与备注': 'Tags & comment saved',
  '保存标签与备注': 'Save tags & comment',
  '修改时间已更新': 'Modified time updated',
  '应用修改时间': 'Apply modified time',
  '备注会显示在访达的“显示简介”中': 'The comment appears in Finder’s Get Info panel',
  '标签与备注（访达）': 'Tags & comment (Finder)',
  '解压到…': 'Extract to…',
  '解压全部到「': 'Extract all to "',
  '解压所选': 'Extract selected',
  '添加文件…': 'Add files…',
  '此压缩包已加密，请输入密码解锁查看内容。': 'This archive is encrypted. Enter the password to view its contents.',
  '此压缩包已加密，请输入密码；校验通过后将自动继续解压。': 'This archive is encrypted. Enter the password; extraction will continue automatically once verified.',
  '请输入压缩包密码': 'Enter archive password',
  '请输入解压密码': 'Enter archive password',
  '请输入密码': 'Please enter a password',
  '密码错误，请重新输入': 'Wrong password, please try again',
  '解压失败：密码错误或需要密码': 'Extraction failed: wrong password or password required',
  '确定从压缩包中删除选中的': 'Remove selected items from archive:',
  '个条目吗？': 'items?',
  '请先勾选要解压的条目': 'Select items to extract first',
  '正在解压，请稍候…': 'Extracting, please wait…',
  '正在解压…': 'Extracting…',
  '个条目': 'items',
  '过滤': 'Filter',
  '正在解析…': 'Parsing…',
  '原始文件': 'Original file',
  '新文件': 'New file',
  '错误': 'Error',
  '确定': 'OK',
  '删除': 'Delete',
  '重命名': 'Rename',
  '重新命名': 'Rename',
  '打开': 'Open',
  '复制路径': 'Copy path',
  '剪切': 'Cut',
  '粘贴': 'Paste',
  '粘贴到此处': 'Paste here',
  '新建文件夹': 'New folder',
  '新建文本文档': 'New text document',
  '排序方式': 'Sort by',
  '查看': 'View',
  '工具': 'Tools',
  '名称': 'Name',
  '修改日期': 'Date modified',
  '类型': 'Type',
  '大小': 'Size',
  '文本文档': 'Text document',
  '详细信息': 'Details',
  '图标': 'Icons',
  '显示隐藏文件': 'Show hidden files',
  '显示文件扩展名': 'Show file extensions',
  '修改日期列': 'Date modified column',
  '类型列': 'Type column',
  '大小列': 'Size column',
  '列显示': 'Columns',
  '搜索': 'Search',

});

Object.assign(EN, {
  '点击「修改」后按下新的按键组合（Esc 取消）。快捷键需要包含 Ctrl/Cmd、Alt 或 Shift，或使用 F1–F12 等功能键； Mod 在 Windows 方案显示为 Ctrl，在 macOS 方案显示为 Cmd，实际两者都可用。': 'Click "Change" then press a new key combination (Esc to cancel). Shortcuts must include Ctrl/Cmd, Alt or Shift, or use function keys F1–F12. "Mod" is shown as Ctrl on Windows and Cmd on macOS; both work.',
  '需要文件访问权限': 'File Access Permission Required',
  '访问该位置被系统拒绝。若要浏览桌面、文稿、下载、邮件等受保护目录，请为本应用开启“完全磁盘访问权限”：': 'Access to this location was denied by the system. To browse protected folders such as Desktop, Documents, Downloads and Mail, enable Full Disk Access for this app:',
  '点击下方“打开系统设置”；': 'Click “Open System Settings” below;',
  '在“隐私与安全性 → 完全磁盘访问权限”中打开本应用开关；': 'Turn on this app under “Privacy & Security → Full Disk Access”;',
  '如系统提示，重新启动本应用后生效。': 'If prompted, restart this app to apply.',
  '发现新版本 v{{}}': 'New version available',
  '当前版本': 'Current version',
  '最新版本': 'Latest version',
  '更新已下载并安装，应用即将自动重启。': 'The update has been downloaded and installed. The app will restart shortly.',
  '如果没有自动重启，可以点右侧按钮。': 'If it does not restart automatically, click the button on the right.',
  '重试更新': 'Retry Update',
  '立即更新': 'Update Now',
  '稍后更新': 'Later',
  '即将更新的内容': 'What’s new',
  '可选，如 {n} - {name}；支持 {name} 原名称、{ext} 扩展名、{n} 序号': 'Optional, e.g. {n} - {name}; supports {name}, {ext}, and {n}',
  '（默认每组保留第一个，勾选其余项后可删除）': '(The first item in each group is kept; check others to delete)',
  '新扩展名': 'New extension',
  '扫描位置：': 'Scan location: ',
  '共发现': 'Found',
  '组重复文件，可释放约': 'duplicate groups, can free about',
  '哈希': 'Hash',
  '显示': 'Show',
  '操作': 'Actions',
  '还原': 'Restore',
  '彻底删除': 'Delete Permanently',
  '原位置': 'Original location',
  '删除时间': 'Deleted',
  'Search': 'Search',
  'Cmd/Ctrl + 单击': 'Cmd/Ctrl + Click',
  'Shift + 单击': 'Shift + Click',
  '空白区域按住拖动': 'Drag on empty area',
  '空白区域': 'Empty area',
  '方向键 / Home / End / PageUp / PageDown': 'Arrow keys / Home / End / PageUp / PageDown',
  '框选矩形': 'Selection box',
  '拖拽幽灵': 'Drag ghost',
  '表格列': 'Table columns',
  '标签页': 'Tabs',
  '列表': 'List',
  '图标视图尺寸': 'Icon view size',
  'PDF 预览': 'PDF preview',
  '一款 macOS 优先、交互与外观贴近 Windows 资源管理器的文件管理器。支持多标签、双栏与预览窗格、 批量重命名、重复文件查找、压缩包浏览解压、图片/视频缩略图与系统 Quick Look 预览等常用功能。': 'A macOS-first file manager with a Windows Explorer-style interface. Supports tabs, dual panes, preview pane, batch rename, duplicate finder, archive browsing/extraction, thumbnails, and system Quick Look.',
  '主要功能': 'Key Features',
  '多标签页 / 多窗口 / 会话恢复 / 双栏多窗格': 'Tabs / multi-window / session restore / dual panes',
  'Windows 风格选择、快捷键与右键菜单，支持自定义快捷键': 'Windows-style selection, shortcuts and context menus, with customizable shortcuts',
  '复制、移动、冲突处理、后台进度、回收站与撤销重做': 'Copy, move, conflict handling, background progress, Trash and undo/redo',
  '右侧预览窗格：图片、文本、Markdown、PDF、音视频': 'Preview pane: images, text, Markdown, PDF, audio and video',
  '压缩包：zip / tar / gz / 7z / rar / 分卷，支持加密与 ZIP 增删条目': 'Archives: zip / tar / gz / 7z / rar / split volumes, encryption and ZIP editing',
  '批量重命名、重复文件查找、文件属性与哈希、Finder 标签与备注编辑': 'Batch rename, duplicate finder, properties & hashes, Finder tags & comments',
  '使用中遇到问题或有想要的功能，欢迎到 GitHub 提 issue；也欢迎来 B 站看看。': 'Found a bug or have a feature request? Open an issue on GitHub or visit Bilibili.',
  '在「系统设置 → 隐私与安全性 → 完全磁盘访问权限」打开本应用开关后，需要退出并重新打开应用才会生效（或直接点“重启应用”）。若列表里已有旧的“WinFile”条目，请先移除再重新添加 /Applications/WinFile.app。': 'Turn on this app under System Settings → Privacy & Security → Full Disk Access, then quit and reopen the app (or click Restart App). If an old “WinFile” entry exists, remove it and add /Applications/WinFile.app again.',
  '在 Finder 中显示': 'Reveal in Finder',
  '打开': 'Open',
  '保存': 'Save',
  '取消': 'Cancel',

});

Object.assign(EN, {
  '浏览其他应用…': 'Browse other apps…',
  '选择应用程序': 'Choose Application',
  '应用程序': 'Applications',
  '作者：': 'Author: ',
  '项目': 'Items',
  '（不含文件夹大小）': ' (excluding folder sizes)',
  '磁盘占用': 'Disk usage',
  'Finder 标签': 'Finder tags',
  'Finder 备注': 'Finder comment',
  '符号链接目标': 'Symlink target',
  '适应': 'Fit',
  '旋转': 'Rotate',
  'PDF 预览': 'PDF preview',
  '缩放': 'Zoom',
  '原图': 'Original size',
  '切换选中 / 取消选中单项': 'Toggle selection of an item',
  '范围选择': 'Select range',
  '框选多个项目': 'Drag to select items',
  '系统全局快捷键：显示 / 隐藏主窗口': 'Global shortcut: show / hide main window',
  '移动焦点（配合 Shift 扩展选择）': 'Move focus (hold Shift to extend selection)',
  '自定义快捷键': 'Custom Shortcuts',
  '开始录制': 'Start recording',
  '保存标签与备注': 'Save tags & comment',
  '备注会显示在访达的“显示简介”中': 'Comment appears in Finder’s Get Info',
  '全部应用': 'Apply to all',
  '总大小': 'Total size',
  '新建文件夹': 'New folder',
  '移动到回收站': 'Move to Trash',
  '移到回收站': 'Move to Trash',
  '保留两者（自动重命名）': 'Keep both (auto rename)',
  '批量重命名': 'Batch rename',
  '文件夹': 'Folder',
  '文件': 'File',

});

EN['跟随系统'] = 'Follow System';
EN['关闭所有标签页'] = 'Close all tabs';
EN['关闭左侧标签页'] = 'Close tabs to the left';
EN['所有标签页'] = 'All tabs';
EN['所有标签页 (Ctrl+Shift+A)'] = 'All tabs (Ctrl+Shift+A)';
EN['显示所有标签页'] = 'Show all tabs';

Object.assign(EN, {
  '30 天后自动移除回收站中的项目': 'Automatically remove Trash items after 30 days',
  '回收站清理': 'Trash cleanup',
  '筛选': 'Filter',
  '按属性筛选': 'Filter by attributes',
  '种类': 'Kind',
  '全部种类': 'All kinds',
  '不限': 'Any',
  '今天': 'Today',
  '最近 7 天': 'Last 7 days',
  '最近 30 天': 'Last 30 days',
  '最近一年': 'Last year',
  '大小 (MB)': 'Size (MB)',
  '最小': 'Min',
  '最大': 'Max',
  '大小筛选仅对文件生效': 'Size filter applies to files only',
  '清除筛选': 'Clear filter',
  '匹配': 'Matches',
  '文档': 'Documents',
  '其他': 'Other',
});

Object.assign(EN, {
  '名称正则': 'Name (regex)',
  '名称匹配（正则）': 'Name match (regex)',
  '正则表达式无效': 'Invalid regular expression',
  '文件名后缀': 'File extension',
  '如 jpg, png, txt': 'e.g. jpg, png, txt',
  '按年/月': 'By year/month',
  '自定义范围': 'Custom range',
  '年': 'Year',
  '月': 'Month',
  '后缀与大小筛选仅对文件生效': 'Extension and size filters apply to files only',
  '文件夹优先': 'Folders first',
  '文件夹始终排在文件前面': 'Always keep folders on top of files',
  '表格边框': 'Table borders',
  '详细信息视图中显示表格边框线': 'Show table grid lines in Details view',
  '侧边栏': 'Sidebar',
});


Object.assign(EN, {
  '启用界面过渡与动画': 'Enable interface transitions and animations',
  '增强边框与文字对比度': 'Increase border and text contrast',
  '速度限制': 'Speed limit',
  'MB/s（0 表示不限制）': 'MB/s (0 = unlimited)',
  '状态栏': 'Status bar',
  '显示项目': 'Items to show',
  '项目数': 'Item count',
  '选中信息': 'Selection info',
  '选中名称': 'Selected name',
  '选中大小': 'Selected size',
  '磁盘容量': 'Disk capacity',
  '剪切板提示': 'Clipboard hint',
  '搜索侧边栏': 'Search sidebar',
  '空分组': 'Empty group',
  '重命名分组': 'Rename group',
  '删除分组': 'Delete group',
  '从分组中移除': 'Remove from group',
  '添加到分组': 'Add to group',
  '新建分组…': 'New group…',
  '新建分组': 'New group',
  '分组名称': 'Group name',
  '预设': 'Preset',
  '选择已保存的预设': 'Choose a saved preset',
  '保存为预设': 'Save as preset',
  '删除预设': 'Delete preset',
  '保存批量重命名预设': 'Save batch rename preset',
  '预设名称': 'Preset name',
  '已应用预设「(.*)」': 'Applied preset \"$1\"',
  '已保存预设「(.*)」': 'Saved preset \"$1\"',
  '已删除预设「(.*)」': 'Deleted preset \"$1\"',
  '已添加到分组「(.*)」': 'Added to group \"$1\"',
  '固定标签页': 'Pin tab',
  '取消固定标签页': 'Unpin tab',
  '移动到新窗口': 'Move to new window',
  '重新打开关闭的标签页': 'Reopen closed tab',
  '重新打开关闭的标签页 (Ctrl+Shift+T)': 'Reopen closed tab (Ctrl+Shift+T)',
  '将选中的 (.*) 个项目共享到：': 'Share $1 selected items to:',
  '正在读取分享服务…': 'Loading sharing services…',
  '当前系统没有可用的分享服务': 'No sharing services available on this system',
  '批量修改属性（(.*) 项）': 'Batch attributes ($1 items)',
  '批量修改属性…': 'Batch attributes…',
  '隐藏属性': 'Hidden attribute',
  '只读属性': 'Read-only attribute',
  '可写': 'Writable',
  '仅修改选择的属性，未选择“不修改”的项目保持不变。': 'Only selected attributes are changed; items set to \"No change\" stay as-is.',
  '已更新 (.*) 个项目的属性': 'Updated attributes for $1 items',
  '校验清单': 'Checksum manifest',
  '校验清单…': 'Checksum manifest…',
  '算法': 'Algorithm',
  '导出校验清单…': 'Export manifest…',
  '比对校验清单…': 'Compare manifest…',
  '当前文件夹：': 'Current folder:',
  '正在计算校验和…': 'Computing checksums…',
  '正在计算校验和… (.*)': 'Computing checksums… $1',
  '正在读取校验清单…': 'Reading manifest…',
  '正在比对… (.*)': 'Comparing… $1',
  '清单中没有有效的校验记录': 'No valid checksum entries found in the manifest',
  '清单文件不是文本文件': 'Manifest is not a text file',
  '保存校验清单': 'Save checksum manifest',
  '选择校验清单文件': 'Choose manifest file',
  '已导出 (.*) 个文件的校验清单': 'Exported checksums for $1 files',
  '已导出到 (.*)': 'Exported to $1',
  '一致': 'Match',
  '已变更': 'Changed',
  '缺失': 'Missing',
  '正在读取文档…': 'Reading document…',
  '文档较大，仅显示前一部分内容': 'Document is large; showing the first part only',
  '正在加载字体…': 'Loading font…',
  '仅显示前 32 KB 的十六进制内容': 'Showing the first 32 KB in hex',
  '媒体信息': 'Media info',
  '尺寸': 'Dimensions',
  '时长': 'Duration',
  '相机品牌': 'Camera make',
  '相机型号': 'Camera model',
  '镜头': 'Lens',
  '光圈': 'Aperture',
  '快门': 'Shutter',
  '焦距': 'Focal length',
  '视频码率': 'Video bitrate',
  '音频码率': 'Audio bitrate',
  '采样率': 'Sample rate',
  '声道数': 'Channels',
  '编码': 'Codec',
  '标题': 'Title',
  '艺术家': 'Artist',
  '专辑': 'Album',
  'TAR.GZ（Linux 常用）': 'TAR.GZ (common on Linux)',
  'TAR.GZ 不支持密码与分卷。': 'TAR.GZ does not support passwords or split volumes.',
  '设为默认打开方式': 'Set as default app',
  '已设为默认打开方式': 'Set as default app',
  '共享…': 'Share…',
  '将选中的': 'selected',
  '应用': 'Apply',
  '不修改': 'No change',
  '已添加 (.*) 个项目到压缩包': 'Added $1 items to archive',
});


Object.assign(EN, {
  '拖拽移动': 'Drag to move',
  '允许拖动文件到文件夹（关闭时禁用文件拖拽，避免误移动）':
    'Allow dragging files into folders (when off, file dragging is disabled to avoid accidental moves)',
  '拖拽移动已关闭，可在“设置 → 文件与显示”中开启':
    'Drag to move is disabled. Enable it in Settings → Files & Display.',
});

Object.assign(EN, {
  '远程连接': 'Remote connections',
  '远程': 'Remote',
  '管理': 'Manage',
  '管理远程连接': 'Manage remote connections',
  '添加远程连接…': 'Add remote connection…',
  '已保存的连接': 'Saved connections',
  '新建连接': 'New connection',
  '还没有远程连接，点击“新建连接”添加 SFTP / FTP / SMB 等远程目录。':
    'No remote connections yet. Click "New connection" to add SFTP / FTP / SMB remote folders.',
  '连接': 'Connect',
  '测试': 'Test',
  '编辑': 'Edit',
  '删除': 'Delete',
  '编辑连接': 'Edit connection',
  '协议': 'Protocol',
  '名称': 'Name',
  '主机': 'Host',
  '端口': 'Port',
  '留空使用默认端口': 'Leave empty for the default port',
  '用户名': 'Username',
  '密码': 'Password',
  '留空表示不修改已保存的密码': 'Leave empty to keep the saved password',
  '登录用户名': 'Login username',
  '登录密码': 'Login password',
  '共享名': 'Share name',
  'SMB 共享名称，例如 remote-test': 'SMB share name, e.g. remote-test',
  '根目录': 'Root folder',
  '共享内子目录（可留空），例如 /': 'Subfolder inside the share (optional), e.g. /',
  '远程根目录，例如 /home/user/remote-test（留空为 /）':
    'Remote root folder, e.g. /home/user/remote-test (empty = /)',
  '远程根目录，例如 /（留空为 /）': 'Remote root folder, e.g. / (empty = /)',
  '显示名称，例如：Macmini 测试机': 'Display name, e.g. Mac mini test server',
  'IP 或域名，例如 192.168.2.6': 'IP or hostname, e.g. 192.168.2.6',
  '保存': 'Save',
  '保存并测试': 'Save & test',
  '关闭': 'Close',
  '取消编辑': 'Cancel editing',
  '已保存远程连接': 'Remote connection saved',
  '删除远程连接': 'Delete remote connection',
  '已删除连接': 'Connection deleted',
  'SFTP（SSH 文件传输）': 'SFTP (SSH file transfer)',
  'FTPS（FTP over TLS）': 'FTPS (FTP over TLS)',
  'SMB / CIFS': 'SMB / CIFS',
  '下载到…': 'Download to…',
  '上传文件到此处…': 'Upload files here…',
  '上传文件…': 'Upload files…',
  '选择下载到的文件夹': 'Choose download folder',
  '选择要上传的文件': 'Choose files to upload',
  '无效的远程路径': 'Invalid remote path',
  '远程目录暂不支持直接新建文本文档，可使用上传文件':
    'Creating text files directly is not supported on remote folders; use Upload files instead',
  '远程文件请使用右键“下载到…”或直接拖拽到本地文件夹':
    'Use "Download to…" from the context menu or drag remote files to a local folder',
  '没有可上传的本地文件': 'No local files to upload',
  '正在上传到远程目录…': 'Uploading to remote folder…',
  '已上传': 'Uploaded',
  '暂不支持远程目录之间的直接复制/移动': 'Direct copy/move between remote folders is not supported yet',
  '不能同时把本地和远程项目放到一起操作': 'Cannot mix local and remote items in the same operation',
  '正在从远程目录下载…': 'Downloading from remote folder…',
  '已下载': 'Downloaded',
  '删除远程项目': 'Delete remote items',
  '已删除': 'Deleted',
  '正在下载并打开远程文件…': 'Downloading and opening remote file…',
  '远程目录暂不支持递归搜索，可使用即时过滤':
    'Recursive search is not supported on remote folders; use instant filter instead',
  '远程文件请先下载到本地': 'Please download remote files to local storage first',
  '远程目录暂不支持打开本地终端': 'Opening a local terminal is not supported for remote folders',
  '正在读取远程文件…': 'Reading remote file…',
});

Object.assign(EN, {
  'Rsync（仅浏览 / 上传 / 下载）': 'Rsync (browse / upload / download only)',
  '模块名': 'Module',
  'Rsync 模块名，例如 remote-test': 'Rsync module name, e.g. remote-test',
  '共享/模块内子目录（可留空），例如 /': 'Subfolder inside share/module (optional), e.g. /',
  'SMB / Rsync 连接需要填写共享或模块名称': 'SMB / Rsync connections require a share or module name',
});

Object.assign(EN, {
  '还没有远程连接，点击“新建连接”添加 SFTP / FTP / SMB / Rsync 远程目录。':
    'No remote connections yet. Click "New connection" to add an SFTP / FTP / SMB / Rsync remote folder.',
  '新建远程连接': 'New Remote Connection',
  '编辑远程连接': 'Edit Remote Connection',
  '复制': 'Duplicate',
  '基本设置': 'Basic settings',
  '超时与代理': 'Timeout & proxy',
  '连接超时（秒）': 'Connection timeout (seconds)',
  '超过该时间未连接成功则中止连接（默认 15 秒）':
    'Abort connecting if not connected within this time (default 15 seconds)',
  '代理类型': 'Proxy type',
  '不使用代理': 'No proxy',
  'SOCKS5 代理': 'SOCKS5 proxy',
  'HTTP 代理（CONNECT）': 'HTTP proxy (CONNECT)',
  '代理主机': 'Proxy host',
  '代理端口': 'Proxy port',
  '代理用户名': 'Proxy username',
  '代理密码': 'Proxy password',
  '代理': 'Proxy',
  '留空表示不修改已保存的代理密码': 'Leave empty to keep the saved proxy password',
  '请填写连接名称': 'Please enter a connection name',
  '请填写主机地址': 'Please enter a host address',
  '请填写 Rsync 模块名': 'Please enter the Rsync module name',
  '请填写 SMB 共享名': 'Please enter the SMB share name',
  '请填写代理主机和端口': 'Please enter the proxy host and port',
  '取消': 'Cancel',
  '可选': 'Optional',
  '例如 127.0.0.1': 'e.g. 127.0.0.1',
  '例如 1080': 'e.g. 1080',
  '启用代理时需要填写代理地址和端口': 'Proxy host and port are required when proxy is enabled',
});
Object.assign(EN, {
  '主题配色': 'Theme palette',
  '冰川蓝（默认）': 'Glacier Blue (Default)',
  '北欧极光': 'Nordic Aurora',
  '樱花粉': 'Sakura Pink',
  '抹茶绿': 'Matcha Green',
  '暖阳橙': 'Warm Sunset',
  '纯黑 AMOLED': 'Pure Black AMOLED',
  '当前': 'Current',
  '恢复从根目录开始': 'Start from root directory',
  '以当前文件夹为目录树起点': 'Use current folder as tree root',
  '设为目录树根': 'Set as tree root',
  '恢复目录树根为根目录': 'Restore tree root to root directory',
  '无法设置': 'Cannot set',
  '请先进入一个本地文件夹，再设为目录树起点。':
    'Open a local folder first, then set it as the tree root.',
  '目录树已恢复从根目录开始': 'Directory tree restored to root directory',
});
Object.assign(EN, {
  '固定到目录树': 'Pin to directory tree',
  '取消固定目录树': 'Unpin from directory tree',
  '自定义': 'Custom',
  '预置配色已锁定，选择“自定义”后可修改主题色':
    'Preset palettes are locked. Choose "Custom" to change the accent color.',
  '石墨灰': 'Graphite',
  '海洋青': 'Ocean Teal',
  '紫罗兰': 'Violet',
  '咖啡棕': 'Mocha',
  '薄荷': 'Mint',
  '绛红': 'Crimson',
});
Object.assign(EN, {
  '正在上传': 'Uploading',
  '正在下载': 'Downloading',
  '上传已暂停': 'Upload paused',
  '下载已暂停': 'Download paused',
  '已开始上传到远程目录…': 'Started uploading to the remote folder…',
  '已开始从远程目录下载…': 'Started downloading from the remote folder…',
  '在线': 'Online',
  '离线': 'Offline',
  '连接中…': 'Connecting…',
  '未检测': 'Not checked',
  '路径': 'Path',
  '定位': 'Locate',
  '分析': 'Analyze',
  '汇总': 'Summary',
  '目录': 'Folder',
  '子目录': 'Subfolder',
  '相关度': 'Relevance',
  '全部': 'All',
  '空文件夹': 'Empty folders',
  '耗时': 'Elapsed',
  '文件数': 'Files',
  '大文件': 'Large files',
  '未选择位置': 'No location selected',
  '选择文件夹…': 'Choose folder…',
  '选择要分析的文件夹': 'Choose a folder to analyze',
  '选择要建立索引的文件夹': 'Choose a folder to index',
  '导出 CSV': 'Export CSV',
  '导出磁盘分析报告': 'Export disk usage report',
  '已导出磁盘分析报告': 'Disk usage report exported',
  '请选择一个本地文件夹或磁盘': 'Please choose a local folder or disk',
  '扫描已取消': 'Scan cancelled',
  '扫描已取消，以下为部分结果。': 'Scan cancelled; partial results are shown below.',
  '该位置没有子文件夹': 'No subfolders in this location',
  '选择要删除的大文件（永久删除，不进回收站）':
    'Select large files to delete (permanent, not moved to Trash)',
  '空文件夹可批量删除（永久删除）': 'Empty folders can be deleted in bulk (permanent)',
  '全局文件搜索': 'Global File Search',
  '全局文件搜索…': 'Global file search…',
  '全局搜索': 'Global search',
  '磁盘空间分析': 'Disk Space Analysis',
  '磁盘空间分析…': 'Disk space analysis…',
  '磁盘分析': 'Disk analysis',
  '分析文件夹占用…': 'Analyze folder usage…',
  '分析当前文件夹占用…': 'Analyze current folder usage…',
  '分析磁盘占用…': 'Analyze disk usage…',
  '输入文件名关键词，空格分隔；包含 / 时匹配路径':
    'Enter filename keywords separated by spaces; include / to match paths',
  '输入关键词或设置筛选条件开始搜索': 'Enter keywords or set filters to start searching',
  '扩展名，如 pdf,docx': 'Extensions, e.g. pdf,docx',
  '最小 MB': 'Min MB',
  '最大 MB': 'Max MB',
  '包含隐藏文件': 'Include hidden files',
  '任意时间': 'Any time',
  '重建索引': 'Rebuild index',
  '选择目录重建…': 'Rebuild from folder…',
  '尚未建立索引': 'Index not built yet',
  '索引建立期间可继续使用旧结果或稍候搜索':
    'You can use previous results or wait while the index is building',
  '双击文件直接打开；双击文件夹在 WinFile 中进入':
    'Double-click a file to open it; double-click a folder to open it in WinFile',
  '没有匹配的文件': 'No matching files',
  '正在包含隐藏文件重建索引…': 'Rebuilding index with hidden files…',
  '冲突处理': 'Conflict handling',
  '每次询问': 'Ask every time',
  '全部保留两者（自动重命名）': 'Keep both for all (auto rename)',
  '记住为默认处理方式': 'Remember as default',
  '重试全部': 'Retry all',
  '检索': 'Search',
  '按回车键或点击“检索”开始搜索': 'Press Enter or click "Search" to start',
  '动画效果': 'Animations',
  '高对比度': 'High contrast',
  '路径/名称': 'Path/Name',
  '大小(字节)': 'Size (bytes)',
  '正在计算…': 'Calculating…',
  '无子文件夹': 'No subfolders',
  '已复制路径': 'Path copied',
  '展开子文件夹': 'Expand subfolders',
  '收起': 'Collapse',
});
const PATTERNS: [RegExp, string][] = [
  [/^(\d+) 个文件$/, '$1 files'],
  [/^压缩包：(.+)，支持加密与 ZIP 增删条目$/, 'Archives: $1, with encryption and ZIP editing'],
  [/^作者：(.*)$/, 'Author: $1'],
  [/^已重命名\s*(\d+)\s*项$/, 'Renamed $1 items'],
  [/^共\s*(\d+)\s*项（由本文件管理器删除的项目，可在回收站还原）$/, '$1 items (deleted by this app; restorable here)'],
  [/^扫描位置：(.+)$/, 'Scan location: $1'],
  [/^移到回收站（(\d+)）$/, 'Move to Trash ($1)'],
  [/^(\d+)\s*项将被重命名$/, '$1 items will be renamed'],
  [/^，\s*(\d+)\s*项有错误$/, ', $1 items have errors'],
  [/^(\d+)\s*项有错误$/, '$1 item(s) failed'],
  [/^新建文件夹\s+(.+)$/, 'New folder $1'],
  [/^新建文件\s+(.+)$/, 'New file $1'],
  [/^重命名\s+(.+?)\s*→\s*(.+)$/, 'Renamed $1 → $2'],
  [/^批量重命名\s+(\d+)\s*项$/, 'Batch renamed $1 items'],
  [/^复制\s+(\d+)\s*项$/, 'Copied $1 items'],
  [/^移动\s+(\d+)\s*项$/, 'Moved $1 items'],
  [/^删除\s+(\d+)\s*项到回收站$/, 'Moved $1 items to Trash'],
  [/^撤销：(.+)$/, 'Undo: $1'],
  [/^重做：(.+)$/, 'Redo: $1'],
  [/^已撤销：(.+)$/, 'Undone: $1'],
  [/^已重做：(.+)$/, 'Redone: $1'],
  [/^当前版本\s*v?(.+)$/, 'Current version v$1'],
  [/^(\d[\d,]*)\s*个项目$/, '$1 items'],
  [/^已选中\s*(\d+)\s*项$/, '$1 selected'],
  [/^已选择\s*(\d+)\s*个项目$/, 'Selected $1 items'],
  [/^已勾选\s*(\d+)\s*项$/, '$1 checked'],
  [/^共\s*(\d[\d,]*)\s*个条目$/, '$1 items'],
  [/^共\s*(\d[\d,]*)\s*项$/, '$1 items'],
  [/^共\s*(\d[\d,]*)\s*项（(.*)）$/, '$1 items ($2)'],
  [/^打开\s*(\d+)\s*项$/, 'Open $1 items'],
  [/^属性（(\d+)\s*项）$/, 'Properties ($1 items)'],
  [/^打开方式（(\d+)\s*项）$/, 'Open With ($1 items)'],
  [/^批量重命名（(\d+)\s*项）$/, 'Batch rename ($1 items)'],
  [/^解压所选（(\d+)）$/, 'Extract selected ($1)'],
  [/^解压全部到「(.*)」$/, 'Extract all to "$1"'],
  [/^正在解压…\s*(.*)$/, 'Extracting… $1'],
  [/^正在计算内容哈希…\s*(.*)$/, 'Hashing content… $1'],
  [/^正在扫描文件…\s*已发现\s*(\d+)\s*个文件$/, 'Scanning… $1 files found'],
  [/^发现新版本\s*v(.*)$/, 'New version v$1 available'],
  [/^下载并安装\s*v(.*)$/, 'Download & install v$1'],
  [/^发布于\s*(.*)$/, 'Published $1'],
  [/^第\s*(\d+)\s*组$/, 'Group $1'],
  [/^已重命名\s*(\d+)\s*项$/, 'Renamed $1 items'],
  [/^已添加\s*(\d+)\s*个文件$/, 'Added $1 files'],
  [/^已删除\s*(\d+)\s*个条目$/, 'Deleted $1 items'],
  [/^已解压\s*(\d+)\s*个文件到\s*(.*)$/, 'Extracted $1 files to $2'],
  [/^已将\s*(\d+)\s*个文件移到回收站$/, 'Moved $1 items to Trash'],
  [/^回收站：\s*(\d+)\s*项$/, 'Trash: $1 items'],
  [/^剪切板中\s*(\d+)\s*项待移动$/, '$1 items to move'],
  [/^(.+?)\s*：可用\s*(.+?)\s*\/\s*共\s*(.+)$/, '$1: $2 available / $3 total'],
  [/^大小\s*(.+)$/, 'Size $1'],
  [/^(.+?)\s*的搜索结果：\s*(\d+)\s*项$/, 'Results for "$1": $2 items'],
  [/^正在解压，请稍候…$/, 'Extracting, please wait…'],
  [/^确定从压缩包中删除选中的\s*(\d+)\s*个条目吗？$/, 'Remove $1 selected items from the archive?'],
  [/^确定将勾选的\s*(\d+)\s*个重复文件移到回收站吗？$/, 'Move $1 selected duplicate files to Trash?'],
  [/^(\d+)\s*项有错误$/, '$1 item(s) failed'],
  [/^共\s*(.+?)\s*项（\s*(\d+)\s*个文件.*$/, '$1 items ($2 files)'],
  [/^(\d+)\s*个文件\s*·\s*每个\s*(.+?)\s*·$/, '$1 files · $2 each ·'],
  [/^(.+?)\s*可用\s*\/\s*共\s*(.+)$/, '$1 available / $2 total'],
  [/^(.+?)\s*可用\s*\/\s*(.+)$/, '$1 available / $2'],
  [/^(.+?)\s*：可用\s*(.+)$/, '$1: $2 available'],
  [/^(\d+)\s*个文件\s*·\s*每个\s*(.+?)\s*·$/, '$1 files · $2 each ·'],
  [/^发现新版本\s*v(.*)$/, 'New version v$1 available'],
  [/^(.+?)\s*图像$/, '$1 image'],
  [/^(.+?)\s*音频$/, '$1 audio'],
  [/^(.+?)\s*视频$/, '$1 video'],
  [/^(.+?)\s*压缩文件$/, '$1 archive'],
  [/^(.+?)\s*压缩包$/, '$1 archive'],
  [/^(.+?)\s*文档$/, '$1 document'],
  [/^(.+?)\s*表格$/, '$1 spreadsheet'],
  [/^(.+?)\s*演示文稿$/, '$1 presentation'],
  [/^(.+?)\s*源文件$/, '$1 source file'],
  [/^(.+?)\s*归档$/, '$1 archive'],
  [/^(.+?)\s*脚本$/, '$1 script'],
  [/^([A-Z0-9]+)\s*文件$/, '$1 file'],
  [/^(.+?)\s*文件$/, '$1 file'],
  [/^(.+?)\s*个项目$/, '$1 items'],
  [/^已选择\s*(\d+)\s*个项目$/, 'Selected $1 items'],
  [/^(\d+)\s*个条目吗？$/, '$1 items?'],
  [/^(\d+)\s*\/\s*(\d+)\s*项$/, '$1/$2 items'],
  [/^\s*·\s*(\d+)\/(\d+)\s*项$/, ' · $1/$2 items'],
  [/^共\s*(\d+)\s*项（(.+)）$/, '$1 items ($2)'],
  [/^共\s*(\d+)\s*项$/, '$1 items'],
  [/^(\d+)\s*项$/, '$1 items'],
  [/^匹配\s*(\d+)\s*项$/, '$1 matches'],
  [/^Windows 风格文件管理器\s*v(.*)$/, 'Windows-style File Manager v$1'],
  [/^压缩包：(.*)$/, 'Archive: $1'],
  [/^解压全部到「(.*)」$/, 'Extract all to "$1"'],
  [/^“(.+)”\s*的搜索结果：\s*(\d+)\s*项$/, 'Results for "$1": $2 items'],
  [/^已选择\s*(\d+)\s*个项目$/, 'Selected $1 items'],
  [/^(\d+)\s*个项目$/, '$1 items'],
  [/^(.+?)\s*的搜索结果：\s*(\d+)\s*项$/, 'Results for "$1": $2 items'],
  [/^已应用预设「(.*)」$/, 'Applied preset "$1"'],
  [/^已保存预设「(.*)」$/, 'Saved preset "$1"'],
  [/^已删除预设「(.*)」$/, 'Deleted preset "$1"'],
  [/^已添加到分组「(.*)」$/, 'Added to group "$1"'],
  [/^已添加\s*(\d+)\s*个项目到压缩包$/, 'Added $1 items to archive'],
  [/^已更新\s*(\d+)\s*个项目的属性$/, 'Updated attributes for $1 items'],
  [/^已导出\s*(\d+)\s*个文件的校验清单$/, 'Exported checksums for $1 files'],
  [/^已导出到\s*(.*)$/, 'Exported to $1'],
  [/^正在计算校验和…\s*(.*)$/, 'Computing checksums… $1'],
  [/^正在比对…\s*(.*)$/, 'Comparing… $1'],
  [/^将选中的\s*(\d+)\s*个项目共享到：$/, 'Share $1 selected items to:'],
  [/^批量修改属性（(\d+)\s*项）$/, 'Batch attributes ($1 items)'],
  [/^“(.+)”已存在$/, '"$1" already exists'],
  [/^“(.+)”不存在$/, '"$1" does not exist'],
  [/^无法打开\s*(.+)$/, 'Cannot open $1'],
  [/^无法打开系统设置:\s*(.+)$/, 'Cannot open System Settings: $1'],
  [/^无法打开链接:\s*(.+)$/, 'Cannot open link: $1'],
  [/^无法在 Finder 中显示:\s*(.+)$/, 'Cannot reveal in Finder: $1'],
  [/^无法读取压缩包:\s*(.+)$/, 'Cannot read archive: $1'],
  [/^无法读取压缩包，文件可能已损坏或格式不受支持$/, 'Cannot read archive; it may be corrupted or unsupported'],
  [/^无法创建窗口:\s*(.+)$/, 'Cannot create window: $1'],
  [/^无法监听目录:\s*(.+)$/, 'Cannot watch directory: $1'],
  [/^设置默认打开方式失败:\s*(.+)$/, 'Failed to set default app: $1'],
  [/^当前不是文件夹$/, 'Current location is not a folder'],
  [/^目标不是文件夹$/, 'Target is not a folder'],
  [/^目标不存在$/, 'Target does not exist'],
  [/^没有选择文件$/, 'No files selected'],
  [/^没有可压缩的项目$/, 'No items to compress'],
  [/^任务已取消$/, 'Task cancelled'],
  [/^该压缩包已加密，请输入密码$/, 'This archive is encrypted; please enter the password'],
  [/^密码错误或需要密码$/, 'Wrong password or password required'],
  [/^该文件看起来不是文本文件，无法预览$/, 'This file does not look like text and cannot be previewed'],
  [/^暂不支持该压缩格式（支持 zip \/ tar \/ tar\.gz \/ tgz \/ gz \/ 7z \/ rar \/ 分卷）$/, 'Unsupported archive format (zip / tar / tar.gz / tgz / gz / 7z / rar / split volumes supported)'],
  [/^处理 7z \/ rar \/ 分卷压缩包需要安装 7-Zip（7zz）$/, 'Handling 7z / rar / split archives requires 7-Zip (7zz)'],
  [/^创建 7z \/ 分卷压缩包需要安装 7-Zip（7zz）$/, 'Creating 7z / split archives requires 7-Zip (7zz)'],
  [/^加密压缩包暂不支持直接添加文件，请重新压缩$/, 'Adding files to encrypted archives is not supported; please re-compress'],
  [/^加密压缩包暂不支持直接删除条目$/, 'Removing entries from encrypted archives is not supported'],
  [/^仅支持预览 docx \/ xlsx \/ pptx 文档$/, 'Only docx / xlsx / pptx documents can be previewed'],
  [/^已上传\s*(\d+)\s*个项目$/, 'Uploaded $1 items'],
  [/^已下载\s*(\d+)\s*个项目到\s*(.*)$/, 'Downloaded $1 items to $2'],
  [/^已删除\s*(\d+)\s*个远程项目$/, 'Deleted $1 remote items'],
  [/^确定要永久删除选中的\s*(\d+)\s*个远程项目吗？远程删除无法从回收站恢复。$/, 'Permanently delete $1 selected remote items? Remote deletions cannot be restored from Trash.'],
  [/^连接成功：(.*)$/, 'Connected: $1'],
  [/^连接失败：(.*)$/, 'Connection failed: $1'],
  [/^确定删除远程连接“(.*)”吗？$/, 'Delete remote connection "$1"?'],
  [/^上传文件到远程目录后，无法从回收站恢复$/, 'Uploaded files cannot be restored from Trash'],
  [/^Rsync 协议不支持(.+)，请使用 SFTP \/ FTP \/ SMB 连接完成该操作$/, 'Rsync protocol does not support $1; use an SFTP / FTP / SMB connection instead'],
  [/^已复制连接「(.*)」$/, 'Copied connection "$1"'],
  [/^连接失败或超时:\s*(.*)$/, 'Connection failed or timed out: $1'],
  [/^SSH 握手失败或超时:\s*(.*)$/, 'SSH handshake failed or timed out: $1'],
  [/^SFTP 认证失败或超时:\s*(.*)$/, 'SFTP authentication failed or timed out: $1'],
  [/^FTP 连接或响应超时:\s*(.*)$/, 'FTP connection or response timed out: $1'],
  [/^Rsync 操作超时（(\d+) 秒）$/, 'Rsync operation timed out ($1 s)'],
  [/^概览（(\d+)）$/, 'Overview ($1)'],
  [/^大文件 Top (\d+)$/, 'Largest files Top $1'],
  [/^空文件夹（(\d+)）$/, 'Empty folders ($1)'],
  [/^目录占用（(\d+)）$/, 'Folder usage ($1)'],
  [/^正在扫描… 已扫描 (.+) 项$/, 'Scanning… $1 items scanned'],
  [/^部分位置无法读取（(\d+)）：(.*)$/, 'Some locations could not be read ($1): $2'],
  [/^删除所选（(\d+)）$/, 'Delete selected ($1)'],
  [/^([\d.]+) 秒$/, '$1 s'],
  [/^正在建立索引… 已扫描 (.+) 项 · (.*)$/, 'Building index… $1 items scanned · $2'],
  [/^正在建立索引… 已扫描 (.+) 项$/, 'Building index… $1 items scanned'],
  [/^已索引 (.+) 项 · 位置：(.*) · 更新于 (.*)$/, 'Indexed $1 items · Locations: $2 · Updated $3'],
  [/^找到 (.+) 项（显示前 (.+) 项）· 用时 (.+) ms$/, 'Found $1 items (showing first $2) · $3 ms'],
  [/^找到 (.+) 项 · 第 (\d+) \/ (\d+) 页 · 用时 (.+) ms$/, 'Found $1 items · Page $2 / $3 · $4 ms'],
  [/^找到 (.+) 项 · 用时 (.+) ms$/, 'Found $1 items · $2 ms'],
  [/^失败项（(\d+)）$/, 'Failed items ($1)'],
  [/^还有 (\d+) 项失败…$/, '$1 more failed…'],
  [/^剩余 (.+)$/, 'Remaining $1'],
  [/^在线 · (\d+) ms$/, 'Online · $1 ms'],
  [/^离线：(.*)$/, 'Offline: $1'],
  [/^确定要永久删除选中的 (\d+) 项吗？此操作不可恢复。$/, 'Permanently delete $1 selected items? This cannot be undone.'],
  [/^已删除 (\d+) 项$/, 'Deleted $1 items'],
  [/^确定要永久删除文件夹「(.+)」吗？占用 (.+)，删除后无法恢复。$/, 'Permanently delete folder "$1"? It uses $2. This cannot be undone.'],
  [/^正在上传 · (.+)$/, 'Uploading · $1'],
  [/^正在下载 · (.+)$/, 'Downloading · $1'],
  [/^正在复制 · (.+)$/, 'Copying · $1'],
  [/^正在移动 · (.+)$/, 'Moving · $1'],
  [/^已完成 · (.+)$/, 'Completed · $1'],
  [/^已取消 · (.+)$/, 'Cancelled · $1'],
  [/^出错 · (.+)$/, 'Error · $1'],
  [/^上传已暂停 · (.+)$/, 'Upload paused · $1'],
  [/^下载已暂停 · (.+)$/, 'Download paused · $1'],
  [/^目录树已从「(.+)」开始显示$/, 'Directory tree now starts from "$1"'],
];

const TEXT_SKIP_SELECTOR =
  'input, textarea, [data-no-i18n], .name-text, .icon-cell-name, .status-selected-name, .recent-item, .preview-text, .preview-markdown, .preview-code, .props-value, .dup-file-row, .open-with-name, .open-with-filepath';

const ATTR_SKIP_SELECTOR =
  '[data-no-i18n], .file-row, .icon-cell, .crumb, .name-text, .recent-item, .status-selected-name, .side-label';

const CJK_RE = /[㐀-鿿]/;

let currentLocale: Locale = 'zh-CN';
let observer: MutationObserver | null = null;
let started = false;

interface TextRecord {
  orig: string;
  applied: string;
}
interface AttrRecord {
  orig: string;
  applied: string;
}
const textRecords = new WeakMap<Text, TextRecord>();
const attrRecords = new WeakMap<Element, Map<string, AttrRecord>>();
const ATTRS = ['placeholder', 'title', 'aria-label'];

export function translateText(raw: string): string {
  if (currentLocale === 'zh-CN' || !raw || !CJK_RE.test(raw)) return raw;
  const lead = raw.match(/^\s*/)?.[0] ?? '';
  const trail = raw.match(/\s*$/)?.[0] ?? '';
  const core = raw.trim();
  if (!core) return raw;
  const norm = core.replace(/\s+/g, ' ');
  const bundle = BUNDLES[currentLocale];
  let out: string | undefined = bundle
    ? (bundle.dict[core] ?? bundle.dict[norm])
    : undefined;
  if (!out) out = EN[core] ?? EN[norm];
  if (!out) {
    for (const [re, rep] of PATTERNS) {
      const target = re.test(core) ? core : re.test(norm) ? norm : null;
      if (!target) continue;
      const template = bundle ? (bundle.patterns[rep] ?? rep) : rep;
      out = target.replace(re, template);
      break;
    }
  }
  if (!out) return raw;
  return lead + out + trail;
}

function skipText(el: Element | null): boolean {
  if (!el) return false;
  if (el.closest(TEXT_SKIP_SELECTOR)) return true;
  return false;
}

function skipAttr(el: Element): boolean {
  return !!el.closest(ATTR_SKIP_SELECTOR);
}

function applyTextNode(node: Text) {
  if (currentLocale === 'zh-CN') return;
  const parent = node.parentElement;
  if (skipText(parent)) return;
  const cur = node.nodeValue ?? '';
  const rec = textRecords.get(node);
  if (rec && cur === rec.applied) return;
  if (!CJK_RE.test(cur)) {
    if (rec) textRecords.delete(node);
    return;
  }
  const out =
    cur.trim() === '位置' &&
    parent?.classList.contains('side-section-title') &&
    currentLocale === 'en-US'
      ? 'Locations'
      : translateText(cur);
  if (out !== cur) {
    textRecords.set(node, { orig: cur, applied: out });
    node.nodeValue = out;
  }
}

function applyAttrs(el: Element) {
  if (currentLocale === 'zh-CN') return;
  if (skipAttr(el)) return;
  for (const attr of ATTRS) {
    const cur = el.getAttribute(attr);
    if (!cur || !CJK_RE.test(cur)) continue;
    let map = attrRecords.get(el);
    const rec = map?.get(attr);
    if (rec && cur === rec.applied) continue;
    const out = translateText(cur);
    if (out !== cur) {
      if (!map) {
        map = new Map();
        attrRecords.set(el, map);
      }
      map.set(attr, { orig: cur, applied: out });
      el.setAttribute(attr, out);
    }
  }
}

function walk(root: Node) {
  if (root.nodeType === Node.TEXT_NODE) {
    applyTextNode(root as Text);
    return;
  }
  if (root.nodeType !== Node.ELEMENT_NODE && root.nodeType !== Node.DOCUMENT_NODE) return;
  const el = root as Element;
  if (root.nodeType === Node.ELEMENT_NODE) applyAttrs(el);
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
  let n: Node | null = walker.nextNode();
  while (n) {
    if (n.nodeType === Node.TEXT_NODE) applyTextNode(n as Text);
    else if (n.nodeType === Node.ELEMENT_NODE) applyAttrs(n as Element);
    n = walker.nextNode();
  }
}

function restoreAll() {
  // restore text nodes
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  let n: Node | null = walker.nextNode();
  const toRestoreText: [Text, string][] = [];
  while (n) {
    const rec = textRecords.get(n as Text);
    if (rec && (n as Text).nodeValue === rec.applied) {
      toRestoreText.push([n as Text, rec.orig]);
    }
    n = walker.nextNode();
  }
  for (const [node, orig] of toRestoreText) {
    node.nodeValue = orig;
    textRecords.delete(node);
  }
  const all = document.body.querySelectorAll('*');
  all.forEach((el) => {
    const map = attrRecords.get(el);
    if (!map) return;
    for (const [attr, rec] of map) {
      if (el.getAttribute(attr) === rec.applied) el.setAttribute(attr, rec.orig);
    }
    attrRecords.delete(el);
  });
}

export function setLocale(locale: Locale) {
  const next = (VALID_LOCALES as string[]).includes(locale) ? locale : 'zh-CN';
  if (next === currentLocale && started) return;
  if (next === 'zh-CN') {
    restoreAll();
    currentLocale = 'zh-CN';
    if (typeof document !== 'undefined') {
      document.documentElement.lang = currentLocale;
      document.title = 'WinFile';
    }
    return;
  }
  // 从另一语言切到当前语言时，先恢复原始中文再重新应用
  if (started && currentLocale !== 'zh-CN') restoreAll();
  currentLocale = next;
  if (typeof document !== 'undefined') {
    document.documentElement.lang = currentLocale;
    if (!started) startI18nObserver();
    walk(document.body);
    document.title = 'WinFile';
  }
}

export function getLocale(): Locale {
  return currentLocale;
}

function startI18nObserver() {
  if (started || typeof document === 'undefined' || !document.body) return;
  started = true;
  observer = new MutationObserver((muts) => {
    if (currentLocale === 'zh-CN') return;
    for (const m of muts) {
      if (m.type === 'childList') {
        m.addedNodes.forEach((node) => walk(node));
      } else if (m.type === 'characterData') {
        applyTextNode(m.target as Text);
      } else if (m.type === 'attributes' && m.target instanceof Element) {
        applyAttrs(m.target);
      }
    }
  });
  observer.observe(document.body, {
    childList: true,
    subtree: true,
    characterData: true,
    attributes: true,
    attributeFilter: ATTRS,
  });
  if (currentLocale !== 'zh-CN') walk(document.body);
}

// 供 JS 里动态生成文案时使用（绝大多数 UI 由 DOM 观察器翻译）
export function t(zh: string): string {
  return translateText(zh);
}
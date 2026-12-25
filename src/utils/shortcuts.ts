export interface ShortcutActionDef {
  id: string;
  label: string;
  group: string;
  defaultBindings: string[];
}

export const SHORTCUT_ACTIONS: ShortcutActionDef[] = [
  { id: 'newTab', label: '新建标签页', group: '标签页与窗口', defaultBindings: ['Mod+T'] },
  { id: 'closeTab', label: '关闭当前标签页', group: '标签页与窗口', defaultBindings: ['Mod+W'] },
  { id: 'nextTab', label: '下一个标签页', group: '标签页与窗口', defaultBindings: ['Mod+Tab'] },
  { id: 'prevTab', label: '上一个标签页', group: '标签页与窗口', defaultBindings: ['Mod+Shift+Tab'] },
  { id: 'tabList', label: '显示所有标签页', group: '标签页与窗口', defaultBindings: ['Mod+Shift+A'] },
  { id: 'reopenClosedTab', label: '重新打开关闭的标签页', group: '标签页与窗口', defaultBindings: ['Mod+Shift+T'] },
  { id: 'newWindow', label: '新建窗口', group: '标签页与窗口', defaultBindings: ['Mod+N'] },

  { id: 'open', label: '打开', group: '文件操作', defaultBindings: ['Enter'] },
  { id: 'rename', label: '重命名', group: '文件操作', defaultBindings: ['F2'] },
  { id: 'newFolder', label: '新建文件夹', group: '文件操作', defaultBindings: ['Mod+Shift+N'] },
  { id: 'newFile', label: '新建文本文档', group: '文件操作', defaultBindings: ['Mod+Alt+N'] },
  { id: 'copy', label: '复制', group: '文件操作', defaultBindings: ['Mod+C'] },
  { id: 'cut', label: '剪切', group: '文件操作', defaultBindings: ['Mod+X'] },
  { id: 'paste', label: '粘贴', group: '文件操作', defaultBindings: ['Mod+V'] },
  { id: 'delete', label: '移到回收站', group: '文件操作', defaultBindings: ['Delete', 'Mod+Backspace'] },
  { id: 'permanentDelete', label: '永久删除', group: '文件操作', defaultBindings: ['Shift+Delete', 'Mod+Shift+Backspace'] },
  { id: 'undo', label: '撤销', group: '文件操作', defaultBindings: ['Mod+Z'] },
  { id: 'redo', label: '重做', group: '文件操作', defaultBindings: ['Mod+Shift+Z', 'Mod+Y'] },
  { id: 'quickLook', label: '快速预览', group: '文件操作', defaultBindings: ['Space'] },
  { id: 'properties', label: '属性', group: '文件操作', defaultBindings: ['Alt+Enter'] },

  { id: 'selectAll', label: '全选', group: '选择与导航', defaultBindings: ['Mod+A'] },
  { id: 'search', label: '聚焦搜索框', group: '选择与导航', defaultBindings: ['Mod+F', 'Mod+E'] },
  { id: 'globalSearch', label: '全局文件搜索', group: '选择与导航', defaultBindings: ['Mod+Alt+F'] },
  { id: 'address', label: '编辑地址栏', group: '选择与导航', defaultBindings: ['Mod+L', 'Alt+D'] },
  { id: 'refresh', label: '刷新', group: '选择与导航', defaultBindings: ['F5', 'Mod+R'] },
  { id: 'back', label: '后退', group: '选择与导航', defaultBindings: ['Alt+ArrowLeft', 'Mod+ArrowLeft', 'Backspace'] },
  { id: 'forward', label: '前进', group: '选择与导航', defaultBindings: ['Alt+ArrowRight', 'Mod+ArrowRight'] },
  { id: 'up', label: '上一级', group: '选择与导航', defaultBindings: ['Alt+ArrowUp', 'Mod+ArrowUp'] },

  { id: 'togglePreview', label: '切换预览窗格', group: '视图', defaultBindings: ['Mod+Shift+P'] },
  { id: 'toggleSidebar', label: '切换侧边栏', group: '视图', defaultBindings: ['Mod+B'] },
  { id: 'toggleHidden', label: '显示/隐藏隐藏文件', group: '视图', defaultBindings: ['Mod+Shift+H'] },
];

export function findActionById(id: string): ShortcutActionDef | undefined {
  return SHORTCUT_ACTIONS.find((a) => a.id === id);
}

export function getBindings(actionId: string, custom: Record<string, string>): string[] {
  const c = custom[actionId];
  if (c !== undefined && c !== '') return [c];
  if (c === '') return [];
  return findActionById(actionId)?.defaultBindings || [];
}

export function eventToBinding(e: KeyboardEvent): string {
  const parts: string[] = [];
  if (e.ctrlKey || e.metaKey) parts.push('Mod');
  if (e.altKey) parts.push('Alt');
  if (e.shiftKey) parts.push('Shift');
  let key = e.key;
  if (key === ' ') key = 'Space';
  else if (key.length === 1) key = key.toUpperCase();
  parts.push(key);
  return parts.join('+');
}

export function normalizeKeyName(key: string): string {
  let k = key;
  if (k === ' ') k = 'Space';
  else if (k.length === 1) k = k.toUpperCase();
  return k.toLowerCase();
}

export function bindingMatches(e: KeyboardEvent, binding: string): boolean {
  if (!binding) return false;
  const parts = binding.split('+').filter(Boolean);
  if (parts.length === 0) return false;
  const keyPart = parts[parts.length - 1];
  const needMod = parts.includes('Mod');
  const needAlt = parts.includes('Alt');
  const needShift = parts.includes('Shift');
  const modPressed = e.ctrlKey || e.metaKey;
  if (needMod !== modPressed) return false;
  if (needAlt !== e.altKey) return false;
  if (needShift !== e.shiftKey) return false;
  return normalizeKeyName(e.key) === normalizeKeyName(keyPart);
}

export function findShortcutAction(
  e: KeyboardEvent,
  custom: Record<string, string>
): string | null {
  if (e.key === 'Meta' || e.key === 'Control' || e.key === 'Alt' || e.key === 'Shift') {
    return null;
  }
  for (const action of SHORTCUT_ACTIONS) {
    const bindings = getBindings(action.id, custom);
    for (const b of bindings) {
      if (bindingMatches(e, b)) return action.id;
    }
  }
  return null;
}

export function formatBinding(binding: string, preset: 'windows' | 'mac'): string {
  const modLabel = preset === 'mac' ? 'Cmd' : 'Ctrl';
  return binding
    .split('+')
    .map((p) => {
      if (p === 'Mod') return modLabel;
      if (p === 'ArrowLeft') return '←';
      if (p === 'ArrowRight') return '→';
      if (p === 'ArrowUp') return '↑';
      if (p === 'ArrowDown') return '↓';
      if (p === 'Backspace') return '⌫';
      if (p === 'Delete') return 'Delete';
      return p;
    })
    .join(' + ');
}

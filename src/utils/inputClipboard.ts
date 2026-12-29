import { api } from '../services/api';

/** 更新原生 input 的值并通知 Vue v-model / Naive UI 内部状态 */
export function setNativeInputValue(input: HTMLInputElement, value: string) {
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set;
  setter?.call(input, value);
  input.dispatchEvent(new Event('input', { bubbles: true }));
}

export async function writeClipboardText(text: string): Promise<boolean> {
  // 优先走 Rust 后端，避免 WebView2 弹出剪贴板权限请求
  try {
    await api.clipboardWriteText(text);
    return true;
  } catch {
    // fall through to web api
  }
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

export async function readClipboardText(): Promise<string | null> {
  try {
    return await api.clipboardReadText();
  } catch {
    // fall through to web api
  }
  try {
    return await navigator.clipboard.readText();
  } catch {
    return null;
  }
}

export interface InputClipboardOptions {
  /** 粘贴前对剪贴板文本做清理，例如路径/文件名去掉换行 */
  pasteTransform?: (text: string) => string;
}

/** 处理 input 内的 Cmd/Ctrl + A / C / X / V；已处理返回 true */
export async function handleInputClipboard(
  e: KeyboardEvent,
  input: HTMLInputElement,
  options: InputClipboardOptions = {}
): Promise<boolean> {
  const mod = e.metaKey || e.ctrlKey;
  if (!mod || e.altKey) return false;
  const key = e.key.toLowerCase();
  if (key === 'a') {
    e.preventDefault();
    e.stopPropagation();
    input.focus();
    input.select();
    return true;
  }
  if (key === 'c' || key === 'x') {
    const start = input.selectionStart ?? 0;
    const end = input.selectionEnd ?? 0;
    e.preventDefault();
    e.stopPropagation();
    if (start === end) return true;
    const selected = input.value.slice(start, end);
    await writeClipboardText(selected);
    if (key === 'x') {
      const next = input.value.slice(0, start) + input.value.slice(end);
      setNativeInputValue(input, next);
      input.focus();
      input.setSelectionRange(start, start);
    }
    return true;
  }
  if (key === 'v') {
    e.preventDefault();
    e.stopPropagation();
    const raw = await readClipboardText();
    if (raw == null) return true;
    const clean = options.pasteTransform ? options.pasteTransform(raw) : raw;
    const start = input.selectionStart ?? input.value.length;
    const end = input.selectionEnd ?? input.value.length;
    const next = input.value.slice(0, start) + clean + input.value.slice(end);
    setNativeInputValue(input, next);
    const caret = start + clean.length;
    input.focus();
    input.setSelectionRange(caret, caret);
    return true;
  }
  return false;
}

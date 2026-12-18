import { createApp } from 'vue';
import { createPinia } from 'pinia';
import { invoke } from '@tauri-apps/api/core';
import App from './App.vue';
import './styles/main.css';

function reportError(message: string) {
  try {
    if ('__TAURI_INTERNALS__' in window) {
      invoke('client_log', { message }).catch(() => {});
    }
  } catch {
    // ignore
  }
}

window.addEventListener('error', (e) => {
  reportError(`window.error: ${e.message} @ ${e.filename}:${e.lineno}:${e.colno}\n${e.error?.stack || ''}`);
});
window.addEventListener('unhandledrejection', (e) => {
  reportError(`unhandledrejection: ${String(e.reason?.stack || e.reason)}`);
});

// 关闭 macOS / WebKit 输入框的首字母自动大写、自动纠错和拼写检查（例如文件名输入 test 被改成 Test）
function disableAutoCapitalize(target: EventTarget | null) {
  if (!(target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)) return;
  if (target.getAttribute('autocapitalize') !== 'off') target.setAttribute('autocapitalize', 'off');
  if (target.getAttribute('autocorrect') !== 'off') target.setAttribute('autocorrect', 'off');
  if (target.getAttribute('autocomplete') !== 'off') target.setAttribute('autocomplete', 'off');
  if (target.getAttribute('spellcheck') !== 'false') target.setAttribute('spellcheck', 'false');
}

function setupInputBehavior() {
  document.addEventListener('focusin', (e) => disableAutoCapitalize(e.target), true);
  const apply = (root: Node) => {
    if (root instanceof HTMLInputElement || root instanceof HTMLTextAreaElement) {
      disableAutoCapitalize(root);
      return;
    }
    if (root instanceof Element) {
      root.querySelectorAll('input, textarea').forEach((el) => disableAutoCapitalize(el));
    }
  };
  apply(document);
  new MutationObserver((muts) => {
    for (const m of muts) {
      m.addedNodes.forEach((n) => apply(n));
    }
  }).observe(document.documentElement, { childList: true, subtree: true });
}

async function bootstrap() {
  setupInputBehavior();
  if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) {
    await import('./services/mockTauri');
  }
  const app = createApp(App);
  app.config.errorHandler = (err, _vm, info) => {
    reportError(`vue.error (${info}): ${String((err as Error)?.stack || err)}`);
  };
  app.use(createPinia());
  app.mount('#app');
  reportError('bootstrap mounted');
}

bootstrap().catch((err) => {
  reportError(`bootstrap.failed: ${String(err?.stack || err)}`);
});
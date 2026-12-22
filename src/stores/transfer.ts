import { defineStore } from 'pinia';
import { ref } from 'vue';
import { listen } from '@tauri-apps/api/event';
import type { TransferProgress } from '../types';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';
import { useUiStore } from './ui';
import { useSettingsStore } from './settings';

export interface TransferOpts {
  clearCut?: boolean;
  onDone?: (p: TransferProgress) => void;
}

interface PendingTransfer {
  op: 'copy' | 'move';
  sources: string[];
  dest: string;
  opts?: TransferOpts;
}

export const useTransferStore = defineStore('transfer', () => {
  const tasks = ref<TransferProgress[]>([]);
  const pending = ref<PendingTransfer | null>(null);
  const callbacks = new Map<string, TransferOpts>();
  const closeTimers = new Map<string, ReturnType<typeof setTimeout>>();
  let initialized = false;

  function scheduleAutoClose(taskId: string) {
    const existing = closeTimers.get(taskId);
    if (existing) clearTimeout(existing);
    const settings = useSettingsStore().settings;
    if (!settings.transferAutoClose) return;
    const delay = Math.max(1000, settings.transferAutoCloseDelay || 5000);
    const timer = setTimeout(() => {
      closeTimers.delete(taskId);
      dismiss(taskId);
    }, delay);
    closeTimers.set(taskId, timer);
  }

  async function completeTask(p: TransferProgress, opts?: TransferOpts) {
    if (p.status === 'done' && opts?.clearCut) {
      try {
        await api.clipboardMarkCutDone();
      } catch {
        // ignore
      }
    }
    if (p.status === 'error' && p.error) message.error(p.error);
    opts?.onDone?.(p);
  }

  async function init() {
    if (initialized) return;
    initialized = true;
    await listen<TransferProgress>('transfer-progress', (ev) => {
      const p = ev.payload;
      const idx = tasks.value.findIndex((t) => t.taskId === p.taskId);
      if (idx >= 0) tasks.value[idx] = p;
      else tasks.value.unshift(p);
      if (p.status === 'done' || p.status === 'error' || p.status === 'cancelled') {
        const opts = callbacks.get(p.taskId);
        callbacks.delete(p.taskId);
        scheduleAutoClose(p.taskId);
        void completeTask(p, opts);
      }
    });
  }

  async function startWithDecisions(
    op: 'copy' | 'move',
    sources: string[],
    dest: string,
    decisions: Record<string, string>,
    opts?: TransferOpts
  ) {
    try {
      const taskId = await api.startTransfer({
        op,
        sources,
        dest,
        decisions,
        speedLimitMb: Math.max(0, Number(useSettingsStore().settings.transferSpeedLimitMb) || 0),
      });
      callbacks.set(taskId, opts || {});
      if (!tasks.value.some((t) => t.taskId === taskId)) {
        tasks.value.unshift({
          taskId,
          status: 'running',
          op,
          currentName: '',
          index: 0,
          total: sources.length,
          bytesDone: 0,
          bytesTotal: 0,
          speed: 0,
          error: null,
          dest,
          doneItems: 0,
          failedItems: 0,
        });
      }
      // 小文件/同卷移动可能在 invoke 返回前就完成了，事件可能先于回调注册到达；
      // 此时补触发一次完成回调，避免源/目标窗格不刷新。
      const existing = tasks.value.find((t) => t.taskId === taskId);
      if (
        existing &&
        ['done', 'error', 'cancelled'].includes(existing.status)
      ) {
        const cb = callbacks.get(taskId);
        if (cb) {
          callbacks.delete(taskId);
          void completeTask(existing, cb);
        }
      }
      return taskId;
    } catch (e) {
      message.error(extractError(e));
      throw e;
    }
  }

  async function planAndStart(
    op: 'copy' | 'move',
    sources: string[],
    dest: string,
    opts?: TransferOpts
  ) {
    if (!sources.length) return;
    const ui = useUiStore();
    try {
      const conflicts = await api.planTransfer(sources, dest, op);
      if (conflicts.length > 0) {
        pending.value = { op, sources, dest, opts };
        ui.showConflict({ op, sources, dest, conflicts });
        return;
      }
      await startWithDecisions(op, sources, dest, {}, opts);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function resolveConflict(decisions: Record<string, string>) {
    const ui = useUiStore();
    const p = pending.value;
    pending.value = null;
    ui.hideConflict();
    if (!p) return;
    await startWithDecisions(p.op, p.sources, p.dest, decisions, p.opts);
  }

  function cancelConflict() {
    const ui = useUiStore();
    pending.value = null;
    ui.hideConflict();
  }

  async function pause(taskId: string, pause: boolean) {
    try {
      await api.pauseTask(taskId, pause);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  async function cancel(taskId: string) {
    try {
      await api.cancelTask(taskId);
    } catch (e) {
      message.error(extractError(e));
    }
  }

  function dismiss(taskId: string) {
    const timer = closeTimers.get(taskId);
    if (timer) {
      clearTimeout(timer);
      closeTimers.delete(taskId);
    }
    tasks.value = tasks.value.filter((t) => t.taskId !== taskId);
  }

  return {
    tasks,
    pending,
    init,
    planAndStart,
    startWithDecisions,
    resolveConflict,
    cancelConflict,
    pause,
    cancel,
    dismiss,
  };
});
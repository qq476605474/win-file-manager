import { defineStore } from 'pinia';
import { ref } from 'vue';
import { listen } from '@tauri-apps/api/event';
import type { TransferProgress, ConflictPolicy } from '../types';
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

interface LocalTaskMeta {
  kind: 'local';
  op: 'copy' | 'move';
  sources: string[];
  dest: string;
  decisions: Record<string, string>;
  opts?: TransferOpts;
}

interface RemoteTaskMeta {
  kind: 'remote';
  op: 'upload' | 'download';
  connection: { id: string; name: string; protocol: string };
  paths: string[];
  dest: string;
  opts?: TransferOpts;
}

type TaskMeta = LocalTaskMeta | RemoteTaskMeta;

export const useTransferStore = defineStore('transfer', () => {
  const tasks = ref<TransferProgress[]>([]);
  const pending = ref<PendingTransfer | null>(null);
  const callbacks = new Map<string, TransferOpts>();
  const metas = new Map<string, TaskMeta>();
  const closeTimers = new Map<string, ReturnType<typeof setTimeout>>();
  let initialized = false;

  function scheduleAutoClose(taskId: string) {
    const existing = closeTimers.get(taskId);
    if (existing) clearTimeout(existing);
    const task = tasks.value.find((t) => t.taskId === taskId);
    // 失败任务保留，便于逐项重试
    if (task && (task.status === 'error' || (task.failed?.length || 0) > 0)) return;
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

  function onProgressEvent(raw: TransferProgress) {
    const p: TransferProgress = {
      ...raw,
      kind: raw.kind || 'local',
      failed: raw.failed || [],
    };
    const idx = tasks.value.findIndex((t) => t.taskId === p.taskId);
    if (idx >= 0) tasks.value[idx] = p;
    else tasks.value.unshift(p);
    if (p.status === 'done' || p.status === 'error' || p.status === 'cancelled') {
      const opts = callbacks.get(p.taskId);
      callbacks.delete(p.taskId);
      scheduleAutoClose(p.taskId);
      void completeTask(p, opts);
    }
  }

  async function init() {
    if (initialized) return;
    initialized = true;
    await listen<TransferProgress>('transfer-progress', (ev) => onProgressEvent(ev.payload));
    await listen<TransferProgress>('remote-transfer-progress', (ev) => onProgressEvent(ev.payload));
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
      metas.set(taskId, {
        kind: 'local',
        op,
        sources: [...sources],
        dest,
        decisions: { ...decisions },
        opts,
      });
      if (!tasks.value.some((t) => t.taskId === taskId)) {
        tasks.value.unshift({
          taskId,
          kind: 'local',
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
          failed: [],
        });
      }
      // 小文件/同卷移动可能在 invoke 返回前就完成了，事件可能先于回调注册到达；
      // 此时补触发一次完成回调，避免源/目标窗格不刷新。
      const existing = tasks.value.find((t) => t.taskId === taskId);
      if (existing && ['done', 'error', 'cancelled'].includes(existing.status)) {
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
        const policy = useSettingsStore().settings.conflictPolicy;
        if (policy !== 'ask') {
          const decisions: Record<string, string> = {};
          for (const c of conflicts) decisions[c.source] = policy;
          await startWithDecisions(op, sources, dest, decisions, opts);
          return;
        }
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

  async function startRemoteTransfer(
    connection: { id: string; name: string; protocol: string },
    op: 'upload' | 'download',
    paths: string[],
    dest: string,
    opts?: TransferOpts
  ) {
    if (!paths.length) return;
    try {
      const taskId = await api.remoteStartTransfer({
        id: connection.id,
        op,
        paths,
        dest,
      });
      callbacks.set(taskId, opts || {});
      metas.set(taskId, {
        kind: 'remote',
        op,
        connection,
        paths: [...paths],
        dest,
        opts,
      });
      if (!tasks.value.some((t) => t.taskId === taskId)) {
        tasks.value.unshift({
          taskId,
          kind: 'remote',
          status: 'running',
          op,
          currentName: '',
          index: 0,
          total: paths.length,
          bytesDone: 0,
          bytesTotal: 0,
          speed: 0,
          error: null,
          dest,
          doneItems: 0,
          failedItems: 0,
          failed: [],
          connectionId: connection.id,
          connectionName: connection.name,
          protocol: connection.protocol,
        });
      }
      const existing = tasks.value.find((t) => t.taskId === taskId);
      if (existing && ['done', 'error', 'cancelled'].includes(existing.status)) {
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

  async function retryFailed(taskId: string, sources?: string[]) {
    const task = tasks.value.find((t) => t.taskId === taskId);
    const meta = metas.get(taskId);
    if (!task || !meta) return;
    const failed = task.failed || [];
    const chosen = sources?.length
      ? failed.filter((f) => sources.includes(f.source))
      : failed;
    if (!chosen.length) return;
    const retryPaths = [...new Set(chosen.map((f) => f.source))];
    if (meta.kind === 'local') {
      const decisions: Record<string, string> = {};
      for (const p of retryPaths) decisions[p] = meta.decisions[p] || 'replace';
      await startWithDecisions(meta.op, retryPaths, meta.dest, decisions, meta.opts);
    } else {
      await startRemoteTransfer(meta.connection, meta.op, retryPaths, meta.dest, meta.opts);
    }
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
    metas.delete(taskId);
    callbacks.delete(taskId);
    tasks.value = tasks.value.filter((t) => t.taskId !== taskId);
  }

  return {
    tasks,
    pending,
    init,
    planAndStart,
    startWithDecisions,
    startRemoteTransfer,
    retryFailed,
    resolveConflict,
    cancelConflict,
    pause,
    cancel,
    dismiss,
  };
});

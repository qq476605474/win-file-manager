import { defineStore } from 'pinia';
import { computed, reactive, ref } from 'vue';
import type { RemoteConnection, RemoteConnectionInput } from '../types';
import { api, extractError } from '../services/api';

export type RemoteConnHealth = 'idle' | 'checking' | 'online' | 'offline';

export interface RemoteConnectionStatus {
  status: RemoteConnHealth;
  latencyMs: number;
  lastError: string;
  lastCheck: number;
}

const IDLE_STATUS: RemoteConnectionStatus = {
  status: 'idle',
  latencyMs: 0,
  lastError: '',
  lastCheck: 0,
};

export const useRemoteStore = defineStore('remote', () => {
  const connections = ref<RemoteConnection[]>([]);
  const statusMap = reactive<Record<string, RemoteConnectionStatus>>({});
  // 当前有已加载远程标签页正在使用的连接；关闭全部相关标签页后即视为断开
  const activeIds = reactive(new Set<string>());
  let keepaliveTimer: ReturnType<typeof setInterval> | undefined;
  const loaded = ref(false);
  const dialogVisible = ref(false);
  const editVisible = ref(false);
  const editorMode = ref<'new' | 'edit'>('new');
  const editorSource = ref<RemoteConnection | null>(null);

  function statusOf(id: string): RemoteConnectionStatus {
    return statusMap[id] || IDLE_STATUS;
  }

  function markChecking(id: string) {
    if (!id) return;
    const cur = statusMap[id];
    if (!cur || cur.status === 'idle' || cur.status === 'offline') {
      statusMap[id] = { ...(cur || IDLE_STATUS), status: 'checking', lastError: '' };
    }
  }

  function markOnline(id: string, latencyMs = 0) {
    if (!id) return;
    statusMap[id] = {
      status: 'online',
      latencyMs: Math.max(0, Math.round(latencyMs)),
      lastError: '',
      lastCheck: Date.now(),
    };
  }

  function markOffline(id: string, error = '') {
    if (!id) return;
    statusMap[id] = {
      ...(statusMap[id] || IDLE_STATUS),
      status: 'offline',
      lastError: String(error || ''),
      lastCheck: Date.now(),
    };
  }

  async function ping(id: string): Promise<boolean> {
    if (!activeIds.has(id)) return false;
    try {
      const ms = await api.remotePingConnection(id);
      if (!activeIds.has(id)) return false;
      markOnline(id, ms);
      return true;
    } catch (e) {
      if (!activeIds.has(id)) return false;
      markOffline(id, extractError(e));
      return false;
    }
  }

  /** 同步当前正在使用的连接；不再被任何已打开标签页使用的连接立即清除状态并停止保活 */
  function setActiveConnections(ids: Set<string>) {
    for (const id of Array.from(activeIds)) {
      if (!ids.has(id)) activeIds.delete(id);
    }
    for (const id of ids) activeIds.add(id);
    for (const id of Object.keys(statusMap)) {
      if (!ids.has(id)) delete statusMap[id];
    }
  }

  function isActive(id: string): boolean {
    return activeIds.has(id);
  }

  function startKeepalive() {
    if (keepaliveTimer) return;
    keepaliveTimer = setInterval(() => {
      if (typeof document !== 'undefined' && document.hidden) return;
      const targets = connections.value.filter(
        (c) => activeIds.has(c.id) && statusMap[c.id]?.status === 'online'
      );
      for (const c of targets) {
        void ping(c.id);
      }
    }, 45000);
  }

  function stopKeepalive() {
    if (keepaliveTimer) {
      clearInterval(keepaliveTimer);
      keepaliveTimer = undefined;
    }
  }

  async function load() {
    try {
      connections.value = await api.remoteListConnections();
      loaded.value = true;
    } catch {
      connections.value = [];
    }
  }

  async function ensureLoaded() {
    if (!loaded.value) await load();
  }

  async function save(input: RemoteConnectionInput) {
    const saved = await api.remoteSaveConnection(input);
    await load();
    delete statusMap[saved.id];
    return saved;
  }

  async function remove(id: string) {
    await api.remoteDeleteConnection(id);
    delete statusMap[id];
    await load();
  }

  async function duplicate(id: string) {
    const saved = await api.remoteDuplicateConnection(id);
    await load();
    return saved;
  }

  async function test(id: string) {
    markChecking(id);
    const started = Date.now();
    try {
      const res = await api.remoteTestConnection(id);
      markOnline(id, Date.now() - started);
      return res;
    } catch (e) {
      markOffline(id, extractError(e));
      throw e;
    }
  }

  const byId = computed(() => {
    const map = new Map<string, RemoteConnection>();
    for (const c of connections.value) map.set(c.id, c);
    return map;
  });

  function openDialog() {
    dialogVisible.value = true;
    void load();
  }

  function closeDialog() {
    dialogVisible.value = false;
  }

  function openEditor(mode: 'new' | 'edit', source: RemoteConnection | null = null) {
    editorMode.value = mode;
    editorSource.value = source;
    editVisible.value = true;
    dialogVisible.value = false;
  }

  function closeEditor(reopenList = true) {
    editVisible.value = false;
    editorSource.value = null;
    if (reopenList) {
      dialogVisible.value = true;
      void load();
    }
  }

  return {
    connections,
    loaded,
    dialogVisible,
    editVisible,
    editorMode,
    editorSource,
    byId,
    statusMap,
    statusOf,
    markChecking,
    markOnline,
    markOffline,
    ping,
    setActiveConnections,
    isActive,
    startKeepalive,
    stopKeepalive,
    load,
    ensureLoaded,
    save,
    remove,
    duplicate,
    test,
    openDialog,
    closeDialog,
    openEditor,
    closeEditor,
  };
});

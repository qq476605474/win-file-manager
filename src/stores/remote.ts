import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import type { RemoteConnection, RemoteConnectionInput } from '../types';
import { api } from '../services/api';

export const useRemoteStore = defineStore('remote', () => {
  const connections = ref<RemoteConnection[]>([]);
  const loaded = ref(false);
  const dialogVisible = ref(false);
  const editVisible = ref(false);
  const editorMode = ref<'new' | 'edit'>('new');
  const editorSource = ref<RemoteConnection | null>(null);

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
    return saved;
  }

  async function remove(id: string) {
    await api.remoteDeleteConnection(id);
    await load();
  }

  async function duplicate(id: string) {
    const saved = await api.remoteDuplicateConnection(id);
    await load();
    return saved;
  }

  async function test(id: string) {
    return await api.remoteTestConnection(id);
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

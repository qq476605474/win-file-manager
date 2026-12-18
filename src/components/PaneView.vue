<template>
  <div
    class="pane-view"
    :class="{ active: isActive }"
    :data-drop-path="dropPath"
    @mousedown.capture="onPaneMouseDown"
  >
    <TabBar />
    <AddressBar />
    <div class="pane-content">
      <TrashTable v-if="isTrash" />
      <FileTable v-else />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, provide } from 'vue';
import { useFsStore, useSecondaryFsStore } from '../stores/fs';
import { useUiStore } from '../stores/ui';
import { PANE_FS_KEY, PANE_ID_KEY } from '../stores/pane';
import { TRASH_PATH } from '../utils/path';
import TabBar from './TabBar.vue';
import AddressBar from './AddressBar.vue';
import FileTable from './FileTable.vue';
import TrashTable from './TrashTable.vue';

const props = defineProps<{ paneId: 'primary' | 'secondary' }>();
const store = props.paneId === 'secondary' ? useSecondaryFsStore() : useFsStore();
provide(PANE_FS_KEY, store);
provide(PANE_ID_KEY, props.paneId);

const ui = useUiStore();
const isActive = computed(() => ui.activePane === props.paneId);
const isTrash = computed(() => store.activeTab?.path === TRASH_PATH);
const dropPath = computed(() => {
  const p = store.activeTab?.path;
  return p && p !== TRASH_PATH && !p.endsWith('://') ? p : undefined;
});

function onPaneMouseDown() {
  if (ui.activePane !== props.paneId) {
    ui.activePane = props.paneId;
  }
}
</script>
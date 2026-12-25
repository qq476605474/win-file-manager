<template>
  <n-modal
    :show="!!ui.conflict"
    preset="card"
    title="目标位置存在同名项目"
    style="width: 720px"
    :mask-closable="false"
    @update:show="(v: boolean) => !v && transfer.cancelConflict()"
  >
    <template v-if="ui.conflict">
      <div class="conflict-info">
        将 {{ ui.conflict.conflicts.length }} 项{{ ui.conflict.op === 'copy' ? '复制' : '移动' }}到
        <span class="path-strong">{{ ui.conflict.dest }}</span>
        时发现同名项目，请选择处理方式：
      </div>
      <div class="conflict-bulk">
        <span>全部应用：</span>
        <n-button size="tiny" @click="setAll('replace')">全部替换</n-button>
        <n-button size="tiny" @click="setAll('skip')">全部跳过</n-button>
        <n-button size="tiny" @click="setAll('keepBoth')">全部保留两者</n-button>
        <n-checkbox v-model:checked="rememberDefault" size="small">记住为默认处理方式</n-checkbox>
      </div>
      <div class="conflict-list">
        <div v-for="c in ui.conflict.conflicts" :key="c.source" class="conflict-row">
          <div class="conflict-source" :title="c.source">
            <n-icon :size="16" :component="iconComponent(c.isDir ? 'folder' : 'file')" />
            <span class="conflict-name">{{ c.name }}</span>
            <span class="conflict-kind">{{ c.isDir ? '文件夹' : '文件' }}</span>
            <span v-if="c.same" class="conflict-same">与源相同</span>
          </div>
          <n-select
            size="small"
            style="width: 210px"
            :value="decisions[c.source] || 'keepBoth'"
            :options="policyOptions"
            @update:value="(v: ConflictPolicy) => setOne(c.source, v)"
          />
        </div>
      </div>
    </template>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="transfer.cancelConflict()">取消</n-button>
        <n-button type="primary" @click="confirm">继续</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { reactive, ref, watch } from 'vue';
import { NButton, NCheckbox, NIcon, NModal, NSelect } from 'naive-ui';
import type { ConflictPolicy } from '../types';
import { useUiStore } from '../stores/ui';
import { useTransferStore } from '../stores/transfer';
import { useSettingsStore } from '../stores/settings';
import { iconComponent } from '../icons';

const ui = useUiStore();
const transfer = useTransferStore();
const settingsStore = useSettingsStore();
const rememberDefault = ref(false);
const decisions = reactive<Record<string, ConflictPolicy>>({});

const policyOptions: { label: string; value: ConflictPolicy }[] = [
  { label: '替换', value: 'replace' },
  { label: '跳过', value: 'skip' },
  { label: '保留两者（自动重命名）', value: 'keepBoth' },
];

watch(
  () => ui.conflict,
  (c) => {
    Object.keys(decisions).forEach((k) => delete decisions[k]);
    rememberDefault.value = false;
    if (c) {
      for (const item of c.conflicts) {
        decisions[item.source] = 'keepBoth';
      }
    }
  }
);

function setOne(source: string, v: ConflictPolicy) {
  decisions[source] = v;
}

function setAll(v: ConflictPolicy) {
  if (!ui.conflict) return;
  for (const item of ui.conflict.conflicts) decisions[item.source] = v;
}

function confirm() {
  const map: Record<string, string> = {};
  if (ui.conflict) {
    for (const item of ui.conflict.conflicts) {
      map[item.source] = decisions[item.source] || 'keepBoth';
    }
  }
  if (rememberDefault.value && ui.conflict) {
    const values = new Set(Object.values(map));
    if (values.size === 1) {
      const v = [...values][0];
      if (v === 'replace' || v === 'skip' || v === 'keepBoth') {
        settingsStore.settings.conflictPolicy = v;
      }
    }
  }
  transfer.resolveConflict(map);
}
</script>
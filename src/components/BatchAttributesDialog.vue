<template>
  <n-modal
    :show="ui.batchAttrsDialog.visible"
    preset="card"
    :title="`批量修改属性（${ui.batchAttrsDialog.paths.length} 项）`"
    style="width: 480px"
    @update:show="(v: boolean) => !v && ui.closeBatchAttrs()"
  >
    <div class="batch-attrs-body">
      <div class="batch-attrs-row">
        <span class="batch-attrs-label">隐藏属性</span>
        <n-radio-group v-model:value="hiddenMode" size="small">
          <n-radio-button value="keep">不修改</n-radio-button>
          <n-radio-button value="show">取消隐藏</n-radio-button>
          <n-radio-button value="hide">隐藏</n-radio-button>
        </n-radio-group>
      </div>
      <div class="batch-attrs-row">
        <span class="batch-attrs-label">只读属性</span>
        <n-radio-group v-model:value="readonlyMode" size="small">
          <n-radio-button value="keep">不修改</n-radio-button>
          <n-radio-button value="rw">可写</n-radio-button>
          <n-radio-button value="ro">只读</n-radio-button>
        </n-radio-group>
      </div>
      <div class="batch-attrs-hint">仅修改选择的属性，未选择“不修改”的项目保持不变。</div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="ui.closeBatchAttrs()">取消</n-button>
        <n-button type="primary" :loading="applying" :disabled="!changed" @click="apply">
          应用
        </n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import {
  NButton,
  NModal,
  NRadioButton,
  NRadioGroup,
} from 'naive-ui';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { useActiveFs } from '../stores/pane';

const ui = useUiStore();
const fs = useActiveFs();
const hiddenMode = ref<'keep' | 'show' | 'hide'>('keep');
const readonlyMode = ref<'keep' | 'rw' | 'ro'>('keep');
const applying = ref(false);

const changed = computed(() => hiddenMode.value !== 'keep' || readonlyMode.value !== 'keep');

watch(
  () => ui.batchAttrsDialog.visible,
  (v) => {
    if (v) {
      hiddenMode.value = 'keep';
      readonlyMode.value = 'keep';
    }
  }
);

async function apply() {
  if (!changed.value) return;
  applying.value = true;
  const hidden =
    hiddenMode.value === 'keep' ? null : hiddenMode.value === 'hide';
  const readonly =
    readonlyMode.value === 'keep' ? null : readonlyMode.value === 'ro';
  try {
    for (const p of ui.batchAttrsDialog.paths) {
      await api.setFileAttr(p, hidden, readonly);
    }
    message.success(`已更新 ${ui.batchAttrsDialog.paths.length} 个项目的属性`);
    ui.closeBatchAttrs();
    await fs.refresh();
  } catch (e) {
    message.error(extractError(e));
  } finally {
    applying.value = false;
  }
}
</script>

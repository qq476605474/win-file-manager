<template>
  <n-modal
    :show="ui.checksumDialog.visible"
    preset="card"
    title="校验清单"
    style="width: 720px"
    @update:show="(v: boolean) => !v && ui.closeChecksum()"
  >
    <div class="checksum-body">
      <div class="checksum-row">
        <label>算法</label>
        <n-radio-group v-model:value="algo" size="small">
          <n-radio-button value="sha256">SHA-256</n-radio-button>
          <n-radio-button value="sha1">SHA-1</n-radio-button>
          <n-radio-button value="md5">MD5</n-radio-button>
        </n-radio-group>
        <div class="checksum-spacer"></div>
        <n-button size="small" :disabled="busy || !filePaths.length" @click="exportManifest">
          导出校验清单…
        </n-button>
        <n-button size="small" :disabled="busy" @click="compareManifest">
          比对校验清单…
        </n-button>
      </div>
      <div class="checksum-target">
        当前文件夹：<span :title="ui.checksumDialog.baseDir">{{ ui.checksumDialog.baseDir }}</span>
        · <span>{{ filePaths.length }} 个文件</span>
      </div>
      <div v-if="busy || statusText" class="checksum-status">
        <n-spin v-if="busy" size="small" />
        <span>{{ statusText }}</span>
      </div>
      <n-progress
        v-if="busy && total > 0"
        type="line"
        :percentage="Math.round((done / total) * 100)"
        :height="6"
        :processing="true"
      />
      <div v-if="summary" class="checksum-summary">
        <span class="ok"><span>一致</span> {{ summary.ok }}</span>
        <span class="changed"><span>已变更</span> {{ summary.changed }}</span>
        <span class="missing"><span>缺失</span> {{ summary.missing }}</span>
      </div>
      <div v-if="results.length" class="checksum-results">
        <div
          v-for="(r, i) in results"
          :key="i"
          class="checksum-result"
          :class="r.status"
        >
          <span class="checksum-badge">{{ statusLabel(r.status) }}</span>
          <span class="checksum-path" :title="r.path">{{ r.path }}</span>
          <span class="checksum-detail">{{ r.detail }}</span>
        </div>
      </div>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button @click="ui.closeChecksum()">关闭</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import {
  NButton,
  NModal,
  NProgress,
  NRadioButton,
  NRadioGroup,
  NSpin,
} from 'naive-ui';
import { api, extractError, pickFiles, pickSavePath } from '../services/api';
import { message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { joinPath } from '../utils/path';

type Algo = 'sha256' | 'sha1' | 'md5';
interface CheckResult {
  status: 'ok' | 'changed' | 'missing';
  path: string;
  detail: string;
}

const ui = useUiStore();
const algo = ref<Algo>('sha256');
const busy = ref(false);
const statusText = ref('');
const done = ref(0);
const total = ref(0);
const summary = ref<{ ok: number; changed: number; missing: number } | null>(null);
const results = ref<CheckResult[]>([]);

const filePaths = computed(() =>
  ui.checksumDialog.paths.filter((p) => !p.endsWith('/'))
);

function relPath(p: string): string {
  const base = ui.checksumDialog.baseDir.replace(/\/+$/, '');
  if (base && p.startsWith(base + '/')) return p.slice(base.length + 1);
  return p;
}

function statusLabel(s: CheckResult['status']): string {
  if (s === 'ok') return '一致';
  if (s === 'changed') return '已变更';
  return '缺失';
}

watch(
  () => ui.checksumDialog.visible,
  (v) => {
    if (v) {
      statusText.value = '';
      summary.value = null;
      results.value = [];
      done.value = 0;
      total.value = 0;
    }
  }
);

async function exportManifest() {
  if (busy.value) return;
  const paths = filePaths.value;
  if (!paths.length) {
    message.info('当前没有可生成校验清单的文件');
    return;
  }
  const defaultPath = joinPath(
    ui.checksumDialog.baseDir || '',
    `checksums.${algo.value}`
  );
  const outPath = await pickSavePath('保存校验清单', defaultPath, [
    { name: '校验清单', extensions: ['sha256', 'sha1', 'md5', 'txt'] },
  ]);
  if (!outPath) return;
  busy.value = true;
  done.value = 0;
  total.value = paths.length;
  summary.value = null;
  results.value = [];
  statusText.value = '正在计算校验和…';
  try {
    const lines: string[] = [];
    for (const p of paths) {
      const hash = await api.computeFileHash(p, algo.value);
      lines.push(`${hash}  ${relPath(p)}`);
      done.value++;
      statusText.value = `正在计算校验和… ${done.value}/${total.value}`;
    }
    const suffix = outPath.toLowerCase().endsWith('.txt') ? '' : '';
    void suffix;
    await api.writeTextFile(outPath, lines.join('\n') + '\n');
    message.success(`已导出 ${lines.length} 个文件的校验清单`);
    statusText.value = `已导出到 ${outPath}`;
  } catch (e) {
    statusText.value = '';
    message.error(extractError(e));
  } finally {
    busy.value = false;
  }
}

async function compareManifest() {
  if (busy.value) return;
  const picked = await pickFiles('选择校验清单文件');
  const manifestPath = picked[0];
  if (!manifestPath) return;
  busy.value = true;
  summary.value = null;
  results.value = [];
  statusText.value = '正在读取校验清单…';
  done.value = 0;
  total.value = 0;
  try {
    const text = await api.readTextPreview(manifestPath, 5_000_000);
    if (text.binary) {
      throw new Error('清单文件不是文本文件');
    }
    const entries: { hash: string; rel: string }[] = [];
    for (const line of text.content.split(/\r?\n/)) {
      const m = line.trim().match(/^([0-9a-fA-F]{32,128})\s+\*?(.+)$/);
      if (m) entries.push({ hash: m[1].toLowerCase(), rel: m[2].trim() });
    }
    if (!entries.length) {
      statusText.value = '清单中没有有效的校验记录';
      return;
    }
    total.value = entries.length;
    const base = ui.checksumDialog.baseDir.replace(/\/+$/, '');
    const list: CheckResult[] = [];
    for (const ent of entries) {
      done.value++;
      statusText.value = `正在比对… ${done.value}/${total.value}`;
      const fullPath = ent.rel.startsWith('/') ? ent.rel : joinPath(base, ent.rel);
      const row = { path: ent.rel, detail: '' };
      try {
        const hash = (await api.computeFileHash(fullPath, algo.value)).toLowerCase();
        if (hash === ent.hash) {
          list.push({ ...row, status: 'ok', detail: '' });
        } else {
          list.push({
            ...row,
            status: 'changed',
            detail: `期望 ${ent.hash.slice(0, 12)}… 实际 ${hash.slice(0, 12)}…`,
          });
        }
      } catch {
        list.push({ ...row, status: 'missing', detail: '文件不存在或无法读取' });
      }
    }
    results.value = list;
    summary.value = {
      ok: list.filter((r) => r.status === 'ok').length,
      changed: list.filter((r) => r.status === 'changed').length,
      missing: list.filter((r) => r.status === 'missing').length,
    };
    statusText.value = '';
  } catch (e) {
    statusText.value = '';
    message.error(extractError(e));
  } finally {
    busy.value = false;
  }
}
</script>

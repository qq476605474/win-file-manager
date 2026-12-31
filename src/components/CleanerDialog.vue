<template>
  <n-modal
    :show="ui.cleanerVisible"
    preset="card"
    title="垃圾清理"
    style="width: 900px"
    @update:show="(v: boolean) => !v && close()"
  >
    <div class="cleaner-body">
      <div class="cleaner-toolbar">
        <div class="cleaner-hint">
          扫描并清理应用缓存、临时文件、日志与崩溃报告；系统关键目录不会被触碰。勾选“包含个人文档”后会同时扫描桌面、文档、下载中的垃圾文件。
        </div>
        <div class="cleaner-actions">
          <n-popover
            trigger="click"
            placement="bottom-end"
            :show="showWhitelist"
            @update:show="(v: boolean) => (showWhitelist = v)"
            style="padding: 0"
          >
            <template #trigger>
              <n-button size="small" :type="showWhitelist ? 'primary' : 'default'" secondary>
                白名单（{{ whitelist.length }}）
              </n-button>
            </template>
            <div class="cleaner-whitelist-pop">
              <div class="cleaner-whitelist-pop-head">
                <div class="cleaner-whitelist-pop-title">白名单</div>
                <div class="cleaner-whitelist-pop-desc">以下路径或通配符匹配的路径不会被扫描或清理</div>
              </div>
              <div class="cleaner-whitelist-add">
                <n-input
                  v-model:value="whitelistInput"
                  size="small"
                  clearable
                  placeholder="输入文件/文件夹路径，支持 *、**、? 通配符与 ~ 主目录"
                  @keydown.enter="addWhitelistManual"
                />
                <div class="cleaner-whitelist-add-actions">
                  <n-button size="tiny" @click="pickWhitelistFolder">选择文件夹…</n-button>
                  <n-button
                    size="tiny"
                    type="primary"
                    :disabled="!whitelistInput.trim()"
                    @click="addWhitelistManual"
                  >
                    添加
                  </n-button>
                </div>
                <div class="cleaner-whitelist-hint">
                  ~ 表示用户主目录；* 匹配同一层任意字符，** 匹配任意多级目录，? 匹配单个字符。例如 ~/Downloads/*.tmp
                </div>
              </div>
              <div class="cleaner-whitelist-pop-body">
                <div v-if="!whitelist.length" class="cleaner-whitelist-empty">
                  暂无忽略的路径。可在清理项右侧点击“忽略”或在上方手动添加。
                </div>
                <div v-for="w in whitelist" :key="w" class="cleaner-whitelist-row">
                  <n-icon :size="14" :component="iconComponent('lock')" class="cleaner-whitelist-ico" />
                  <span class="cleaner-whitelist-path" :title="w">{{ w }}</span>
                  <n-button size="tiny" quaternary type="error" @click="removeWhitelist(w)">
                    移除
                  </n-button>
                </div>
              </div>
            </div>
          </n-popover>
        </div>
      </div>

      <div class="cleaner-categories">
        <span class="cleaner-categories-label">扫描类别：</span>
        <n-checkbox
          v-for="opt in CATEGORY_OPTIONS"
          :key="opt.id"
          :checked="selectedCategories.has(opt.id)"
          :disabled="loading"
          @update:checked="(v: boolean) => toggleScanCategory(opt.id, v)"
        >
          {{ opt.label }}
        </n-checkbox>
        <span class="cleaner-categories-sep" aria-hidden="true"></span>
        <span class="cleaner-categories-label">额外扫描：</span>
        <n-checkbox
          v-model:checked="includePersonal"
          class="cleaner-personal-opt"
          :disabled="loading"
          title="扫描桌面、文档、下载中超过 24 小时的临时/备份文件与系统残留文件"
        >
          包含个人文档
        </n-checkbox>
        <div class="cleaner-scan-actions">
          <n-button v-if="loading" size="small" @click="cancelScan">取消扫描</n-button>
          <n-button v-else size="small" :loading="loading" @click="startScan">
            {{ hasScanned ? '重新扫描' : '开始扫描' }}
          </n-button>
        </div>
      </div>

      <div v-if="optionsDirty" class="cleaner-stale-hint">
        扫描选项已更改，点击“重新扫描”更新结果。
      </div>

      <div v-if="loading" class="cleaner-loading">
        <n-spin size="medium" />
        <div class="cleaner-loading-text">正在扫描… 已扫描 {{ scanned.toLocaleString() }} 项</div>
        <div v-if="currentPath" class="cleaner-loading-path" :title="currentPath">
          {{ currentPath }}
        </div>
      </div>

      <div v-else-if="error" class="cleaner-error">
        <n-icon :size="16" :component="iconComponent('error')" />
        <span>{{ error }}</span>
        <n-button size="tiny" @click="startScan">重试</n-button>
      </div>

      <template v-else-if="report">
        <div v-if="report.cancelled" class="cleaner-cancelled">
          扫描已取消，以下为部分结果。
        </div>
        <div class="cleaner-stats">
          <div class="cleaner-stat-card">
            <div class="cleaner-stat-label">可清理大小</div>
            <div class="cleaner-stat-value">
              {{ formatSize(report.totalSize, unit1024) }}
            </div>
          </div>
          <div class="cleaner-stat-card">
            <div class="cleaner-stat-label">文件数</div>
            <div class="cleaner-stat-value">{{ report.totalFiles.toLocaleString() }}</div>
          </div>
          <div class="cleaner-stat-card">
            <div class="cleaner-stat-label">分类</div>
            <div class="cleaner-stat-value">{{ report.categories.length }}</div>
          </div>
          <div class="cleaner-stat-card">
            <div class="cleaner-stat-label">耗时</div>
            <div class="cleaner-stat-value">{{ (report.durationMs / 1000).toFixed(2) }} 秒</div>
          </div>
        </div>

        <div v-if="!report.categories.length" class="cleaner-empty">
          <n-empty size="small" description="没有发现可清理的垃圾文件" />
        </div>

        <div v-else class="cleaner-results">
          <div v-for="cat in report.categories" :key="cat.id" class="cleaner-cat">
            <div class="cleaner-cat-head" @click="toggleCatExpand(cat.id)">
              <span class="cleaner-cat-check" @click.stop>
                <n-checkbox
                  :checked="catAllSelected(cat)"
                  :indeterminate="catIndeterminate(cat)"
                  @update:checked="(v: boolean) => toggleCategory(cat, v)"
                />
              </span>
              <span class="cleaner-cat-toggle">
                <n-icon
                  :size="13"
                  :component="iconComponent('chevronRight')"
                  :class="{ expanded: expandedCats.has(cat.id) }"
                />
              </span>
              <div class="cleaner-cat-meta">
                <div class="cleaner-cat-name"><span>{{ cat.name }}</span><span> ({{ cat.items.length }})</span></div>
                <div class="cleaner-cat-desc">{{ cat.description }}</div>
              </div>
              <span v-if="catSelectedCount(cat)" class="cleaner-cat-sel">
                已选 {{ catSelectedCount(cat) }}
              </span>
              <div class="cleaner-cat-size">{{ formatSize(cat.totalSize, unit1024) }}</div>
            </div>
            <div v-if="expandedCats.has(cat.id)" class="cleaner-items">
              <div v-for="item in cat.items" :key="item.path" class="cleaner-item">
                <div class="cleaner-item-main">
                  <n-checkbox
                    :checked="isNodeChecked(item.path)"
                    :indeterminate="isNodeIndeterminate(item.path)"
                    :disabled="isNodeDisabled(item.path)"
                    @update:checked="(v: boolean) => toggleNode(item.path, v)"
                  />
                  <button
                    class="cleaner-expand-btn"
                    :title="item.isDir ? (expandedNodes.has(item.path) ? '收起' : '展开') : '文件'"
                    :disabled="!item.isDir"
                    @click.stop="toggleDir(item)"
                  >
                    <n-icon
                      :size="13"
                      :component="iconComponent('chevronRight')"
                      :class="{ expanded: expandedNodes.has(item.path) }"
                    />
                  </button>
                  <n-icon
                    :size="16"
                    :component="iconComponent(item.isDir ? 'folder' : 'file')"
                    class="cleaner-item-ico"
                  />
                  <div class="cleaner-item-info">
                    <div class="cleaner-item-name" :title="item.path">
                      <span class="cleaner-item-title">{{ item.name }}</span>
                      <span class="cleaner-rule-label">{{ item.ruleLabel }}</span>
                    </div>
                    <div class="cleaner-item-path" :title="item.path">
                      {{ item.path }} · {{ item.fileCount }} 个文件
                    </div>
                  </div>
                  <span class="cleaner-item-size">{{ formatSize(item.size, unit1024) }}</span>
                  <n-button size="tiny" quaternary @click="ignoreItem(item)">忽略</n-button>
                </div>
                <div v-if="item.isDir && expandedNodes.has(item.path)" class="cleaner-tree">
                  <div v-if="loadingNodes.has(item.path)" class="cleaner-tree-loading">
                    正在读取…
                  </div>
                  <template v-for="row in treeRows(item)" :key="row.node.path">
                    <div class="cleaner-tree-row" :style="{ paddingLeft: 26 + row.depth * 18 + 'px' }">
                      <n-checkbox
                        :checked="isNodeChecked(row.node.path)"
                        :indeterminate="isNodeIndeterminate(row.node.path)"
                        :disabled="isNodeDisabled(row.node.path)"
                        @update:checked="(v: boolean) => toggleNode(row.node.path, v)"
                      />
                      <button
                        v-if="row.node.isDir"
                        class="cleaner-expand-btn"
                        :title="expandedNodes.has(row.node.path) ? '收起' : '展开'"
                        @click.stop="toggleDir(row.node)"
                      >
                        <n-icon
                          :size="13"
                          :component="iconComponent('chevronRight')"
                          :class="{ expanded: expandedNodes.has(row.node.path) }"
                        />
                      </button>
                      <span v-else class="cleaner-expand-spacer"></span>
                      <n-icon
                        :size="14"
                        :component="iconComponent(row.node.isDir ? 'folder' : 'file')"
                        class="cleaner-item-ico"
                      />
                      <span class="cleaner-tree-name" :title="row.node.path">{{ row.node.name }}</span>
                      <span class="cleaner-tree-count">
                        {{ row.node.isDir ? row.node.fileCount + ' 个文件' : '' }}
                      </span>
                      <span class="cleaner-tree-size">
                        {{ formatSize(row.node.size, unit1024) }}
                      </span>
                    </div>
                    <div
                      v-if="row.node.isDir && loadingNodes.has(row.node.path)"
                      class="cleaner-tree-loading"
                      :style="{ paddingLeft: 44 + row.depth * 18 + 'px' }"
                    >
                      正在读取…
                    </div>
                  </template>
                  <div
                    v-if="!loadingNodes.has(item.path) && treeRows(item).length === 0"
                    class="cleaner-tree-empty"
                  >
                    此文件夹为空
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </template>

      <div v-else class="cleaner-idle">
        <n-empty
          size="small"
          description="尚未扫描，选择扫描类别后点击“开始扫描”查找可清理的垃圾文件"
        />
      </div>
    </div>

    <template #footer>
      <div class="modal-footer cleaner-footer">
        <n-checkbox v-model:checked="useTrash" class="cleaner-trash-opt">
          移入回收站（可还原，暂不释放磁盘空间）
        </n-checkbox>
        <div class="cleaner-footer-right">
          <span class="cleaner-selected">
            已选 {{ selected.size }} 项 · {{ formatSize(selectedSize, unit1024) }}
          </span>
          <n-button @click="close">关闭</n-button>
          <n-button
            type="primary"
            :disabled="!selected.size || loading || cleaning"
            :loading="cleaning"
            @click="confirmClean"
          >
            清理所选
          </n-button>
        </div>
      </div>
    </template>
  </n-modal>

  <n-modal
    :show="confirmOpen"
    preset="card"
    :title="confirmTrash ? '移入回收站' : '清理垃圾文件'"
    style="width: 440px"
    :mask-closable="false"
    :closable="!confirmDeleting"
    :close-on-esc="!confirmDeleting"
    @update:show="(v: boolean) => !v && !confirmDeleting && (confirmOpen = false)"
  >
    <div class="cleaner-confirm-text">{{ confirmContent }}</div>
    <template #footer>
      <div class="modal-footer cleaner-confirm-footer">
        <n-button :disabled="confirmDeleting" @click="confirmOpen = false">取消</n-button>
        <n-button
          type="primary"
          :loading="confirmDeleting"
          :disabled="confirmDeleting"
          @click="runConfirmedClean"
        >
          {{
            confirmDeleting
              ? confirmTrash
                ? '移入中…'
                : '清理中…'
              : confirmTrash
                ? '移入回收站'
                : '永久清理'
          }}
        </n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref, watch } from 'vue';
import { listen } from '@tauri-apps/api/event';
import { NButton, NCheckbox, NEmpty, NIcon, NInput, NModal, NPopover, NSpin } from 'naive-ui';
import { api, extractError, pickDirectory } from '../services/api';
import { message } from '../services/feedback';
import { useUiStore } from '../stores/ui';
import { useSettingsStore } from '../stores/settings';
import { iconComponent } from '../icons';
import { formatSize } from '../utils/format';
import { isPathWithin } from '../utils/path';
import type {
  CleanerCategory,
  CleanerChild,
  CleanerItem,
  CleanerReport,
} from '../types';


const ui = useUiStore();
const settingsStore = useSettingsStore();
const unit1024 = computed(() => settingsStore.settings.unit1024);

const CATEGORY_OPTIONS = [
  { id: 'temp', label: '临时文件' },
  { id: 'cache', label: '应用缓存' },
  { id: 'logs', label: '日志与崩溃报告' },
];

const loading = ref(false);
const cleaning = ref(false);
const hasScanned = ref(false);
const optionsDirty = ref(false);
const error = ref('');
const report = ref<CleanerReport | null>(null);
const scanned = ref(0);
const currentPath = ref('');
const whitelist = ref<string[]>([]);
const whitelistInput = ref('');
const showWhitelist = ref(false);
const useTrash = ref(false);
const includePersonal = ref(false);
const selectedCategories = reactive(new Set<string>(['temp', 'cache', 'logs']));
const selected = reactive(new Set<string>());
const expandedCats = reactive(new Set<string>());
const expandedNodes = reactive(new Set<string>());
const loadingNodes = reactive(new Set<string>());
const treeCache = reactive<Record<string, CleanerChild[]>>({});
const nodeMeta = reactive<Record<string, CleanerChild>>({});
let unlistenProgress: (() => void) | null = null;
let scanToken = 0;

const confirmOpen = ref(false);
const confirmDeleting = ref(false);
const confirmTrash = ref(false);
const confirmPaths = ref<string[]>([]);
const confirmSizeText = ref('');
const confirmContent = computed(() =>
  confirmTrash.value
    ? `确定将选中的 ${confirmPaths.value.length} 项（${confirmSizeText.value}）移入应用回收站吗？可在回收站中还原。`
    : `确定永久删除选中的 ${confirmPaths.value.length} 项吗？预计释放 ${confirmSizeText.value}，删除后无法恢复。`
);

const selectedSize = computed(() => {
  let total = 0;
  for (const p of selected) {
    total += nodeMeta[p]?.size || 0;
  }
  return total;
});

function samePath(a: string, b: string): boolean {
  return isPathWithin(a, b) && isPathWithin(b, a);
}

function selectedAncestor(path: string): string | null {
  for (const s of selected) {
    if (s !== path && isPathWithin(path, s)) return s;
  }
  return null;
}

function isNodeDisabled(path: string): boolean {
  return selectedAncestor(path) !== null;
}

function isNodeChecked(path: string): boolean {
  return selected.has(path) || isNodeDisabled(path);
}

function isNodeIndeterminate(path: string): boolean {
  if (selected.has(path) || isNodeDisabled(path)) return false;
  for (const s of selected) {
    if (s !== path && isPathWithin(s, path)) return true;
  }
  return false;
}

function toggleNode(path: string, checked: boolean) {
  if (checked) {
    for (const s of Array.from(selected)) {
      if (s !== path && isPathWithin(s, path)) selected.delete(s);
    }
    selected.add(path);
  } else {
    selected.delete(path);
    for (const s of Array.from(selected)) {
      if (s !== path && isPathWithin(s, path)) selected.delete(s);
    }
  }
}

function catHasSelection(cat: CleanerCategory): boolean {
  return cat.items.some((item) =>
    Array.from(selected).some(
      (s) => samePath(s, item.path) || isPathWithin(s, item.path)
    )
  );
}

function catSelectedCount(cat: CleanerCategory): number {
  return [...selected].filter((s) =>
    cat.items.some((item) => samePath(s, item.path) || isPathWithin(s, item.path))
  ).length;
}

function catAllSelected(cat: CleanerCategory): boolean {
  return (
    cat.items.length > 0 &&
    cat.items.every((item) => selected.has(item.path))
  );
}

function catIndeterminate(cat: CleanerCategory): boolean {
  return !catAllSelected(cat) && catHasSelection(cat);
}

function toggleCategory(cat: CleanerCategory, checked: boolean) {
  for (const item of cat.items) {
    if (checked) {
      toggleNode(item.path, true);
    } else {
      selected.delete(item.path);
      for (const s of Array.from(selected)) {
        if (isPathWithin(s, item.path)) selected.delete(s);
      }
    }
  }
}

function toggleCatExpand(id: string) {
  if (expandedCats.has(id)) expandedCats.delete(id);
  else expandedCats.add(id);
}

function markOptionsDirty() {
  if (ui.cleanerVisible && report.value) optionsDirty.value = true;
}

function toggleScanCategory(id: string, checked: boolean) {
  if (checked) selectedCategories.add(id);
  else selectedCategories.delete(id);
  markOptionsDirty();
}

interface TreeRow {
  node: CleanerChild;
  depth: number;
}

function treeRows(item: CleanerItem): TreeRow[] {
  const rows: TreeRow[] = [];
  const walk = (nodes: CleanerChild[], depth: number) => {
    for (const n of nodes) {
      rows.push({ node: n, depth });
      if (n.isDir && expandedNodes.has(n.path)) {
        const kids = treeCache[n.path];
        if (kids) walk(kids, depth + 1);
      }
    }
  };
  if (item.isDir && expandedNodes.has(item.path)) {
    const kids = treeCache[item.path];
    if (kids) walk(kids, 1);
  }
  return rows;
}

async function toggleDir(node: { path: string; isDir: boolean }) {
  if (!node.isDir) return;
  if (expandedNodes.has(node.path)) {
    expandedNodes.delete(node.path);
    return;
  }
  expandedNodes.add(node.path);
  if (!treeCache[node.path]) {
    loadingNodes.add(node.path);
    try {
      const kids = await api.cleanerListChildren(node.path);
      treeCache[node.path] = kids;
      for (const k of kids) nodeMeta[k.path] = k;
    } catch (e) {
      expandedNodes.delete(node.path);
      message.error(extractError(e));
    } finally {
      loadingNodes.delete(node.path);
    }
  }
}

function recomputeReport() {
  const r = report.value;
  if (!r) return;
  r.categories = r.categories.filter((c) => c.items.length > 0);
  for (const id of Array.from(expandedCats)) {
    if (!r.categories.some((c) => c.id === id)) expandedCats.delete(id);
  }
  let totalSize = 0;
  let totalFiles = 0;
  for (const cat of r.categories) {
    cat.totalSize = cat.items.reduce((sum, i) => sum + i.size, 0);
    cat.fileCount = cat.items.reduce((sum, i) => sum + i.fileCount, 0);
    totalSize += cat.totalSize;
    totalFiles += cat.fileCount;
  }
  r.totalSize = totalSize;
  r.totalFiles = totalFiles;
}

function applyCleanedPaths(paths: string[]) {
  const r = report.value;
  if (!r || !paths.length) return;
  for (const p of paths) {
    const m = nodeMeta[p];
    r.totalSize = Math.max(0, r.totalSize - (m?.size || 0));
    r.totalFiles = Math.max(0, r.totalFiles - (m?.fileCount || 0));
  }
  for (const cat of r.categories) {
    for (const item of cat.items) {
      if (paths.some((p) => samePath(p, item.path))) continue;
      let dSize = 0;
      let dFiles = 0;
      for (const p of paths) {
        if (p !== item.path && isPathWithin(p, item.path)) {
          const m = nodeMeta[p];
          dSize += m?.size || 0;
          dFiles += m?.fileCount || 0;
        }
      }
      if (dSize || dFiles) {
        item.size = Math.max(0, item.size - dSize);
        item.fileCount = Math.max(0, item.fileCount - dFiles);
      }
    }
    cat.items = cat.items.filter(
      (item) => !paths.some((p) => samePath(p, item.path))
    );
  }
  for (const key of Object.keys(treeCache)) {
    if (paths.some((p) => samePath(p, key) || isPathWithin(key, p))) {
      delete treeCache[key];
      expandedNodes.delete(key);
      loadingNodes.delete(key);
      continue;
    }
    const list = treeCache[key];
    if (!list) continue;
    treeCache[key] = list.filter(
      (n) => !paths.some((p) => samePath(p, n.path))
    );
    for (const n of treeCache[key]) {
      let dSize = 0;
      let dFiles = 0;
      for (const p of paths) {
        if (p !== n.path && isPathWithin(p, n.path)) {
          const m = nodeMeta[p];
          dSize += m?.size || 0;
          dFiles += m?.fileCount || 0;
        }
      }
      if (dSize || dFiles) {
        n.size = Math.max(0, n.size - dSize);
        n.fileCount = Math.max(0, n.fileCount - dFiles);
      }
    }
  }
  for (const p of paths) {
    selected.delete(p);
    expandedNodes.delete(p);
    delete nodeMeta[p];
  }
  for (const key of Array.from(expandedNodes)) {
    if (paths.some((p) => isPathWithin(key, p))) expandedNodes.delete(key);
  }
  recomputeReport();
}

function recomputeReportAfterWhitelist(entry: string) {
  const r = report.value;
  if (!r) return;
  let changed = false;
  for (const cat of r.categories) {
    const kept = cat.items.filter((item) => {
      if (whitelistMatches(item.path, entry)) {
        selected.delete(item.path);
        expandedNodes.delete(item.path);
        return false;
      }
      return true;
    });
    if (kept.length !== cat.items.length) {
      cat.items = kept;
      changed = true;
    }
  }
  if (changed) recomputeReport();
}

function wildcardSegmentMatch(pattern: string, text: string): boolean {
  const p = Array.from(pattern);
  const t = Array.from(text);
  const dp: boolean[][] = Array.from({ length: p.length + 1 }, () =>
    Array<boolean>(t.length + 1).fill(false)
  );
  dp[0][0] = true;
  for (let i = 1; i <= p.length; i++) {
    if (p[i - 1] === '*') dp[i][0] = dp[i - 1][0];
  }
  for (let i = 1; i <= p.length; i++) {
    for (let j = 1; j <= t.length; j++) {
      if (p[i - 1] === '*') {
        dp[i][j] = dp[i - 1][j] || dp[i][j - 1];
      } else if (p[i - 1] === '?' || p[i - 1] === t[j - 1]) {
        dp[i][j] = dp[i - 1][j - 1];
      }
    }
  }
  return dp[p.length][t.length];
}

function wildcardMatch(pattern: string, path: string): boolean {
  const pseg = pattern.split('/');
  const tseg = path.split('/');
  const n = pseg.length;
  const m = tseg.length;
  const dp: boolean[][] = Array.from({ length: n + 1 }, () =>
    Array<boolean>(m + 1).fill(false)
  );
  dp[0][0] = true;
  for (let i = 1; i <= n; i++) {
    if (pseg[i - 1] === '**') dp[i][0] = dp[i - 1][0];
  }
  for (let i = 1; i <= n; i++) {
    for (let j = 1; j <= m; j++) {
      if (pseg[i - 1] === '**') {
        dp[i][j] = dp[i - 1][j] || dp[i][j - 1];
      } else if (wildcardSegmentMatch(pseg[i - 1], tseg[j - 1])) {
        dp[i][j] = dp[i - 1][j - 1];
      }
    }
  }
  return dp[n][m];
}

function whitelistMatches(path: string, entry: string): boolean {
  const cleaned = entry.trim().replace(/^["']|["']$/g, '');
  if (!cleaned || cleaned.startsWith('~')) return false;
  const norm = (s: string) => {
    const replaced = s.replace(/\\/g, '/');
    const trimmed = replaced.replace(/\/+$/, '');
    return trimmed === '' && replaced.startsWith('/') ? '/' : trimmed;
  };
  const p = norm(path);
  const pat = norm(cleaned);
  if (pat.includes('*') || pat.includes('?')) {
    if (wildcardMatch(pat, p)) return true;
    const parts = p.split('/');
    for (let i = 1; i < parts.length; i++) {
      if (wildcardMatch(pat, parts.slice(0, i).join('/'))) return true;
    }
    return false;
  }
  return p === pat || p.startsWith(`${pat}/`);
}

async function startScan() {
  if (selectedCategories.size === 0 && !includePersonal.value) {
    message.info('请至少选择一个扫描类别');
    return;
  }
  const token = ++scanToken;
  loading.value = true;
  hasScanned.value = true;
  optionsDirty.value = false;
  error.value = '';
  scanned.value = 0;
  currentPath.value = '';
  report.value = null;
  selected.clear();
  expandedCats.clear();
  expandedNodes.clear();
  loadingNodes.clear();
  for (const k of Object.keys(treeCache)) delete treeCache[k];
  for (const k of Object.keys(nodeMeta)) delete nodeMeta[k];
  const scanCategories = Array.from(selectedCategories);
  if (includePersonal.value) scanCategories.push('personal');
  try {
    const res = await api.cleanerScan(includePersonal.value, scanCategories);
    if (token !== scanToken) return;
    report.value = res;
    for (const cat of res.categories) {
      for (const item of cat.items) {
        nodeMeta[item.path] = {
          path: item.path,
          name: item.name,
          isDir: item.isDir,
          size: item.size,
          fileCount: item.fileCount,
          modified: 0,
        };
      }
    }
    if (res.cancelled) message.info('扫描已取消');
  } catch (e) {
    if (token !== scanToken) return;
    error.value = extractError(e);
    report.value = null;
  } finally {
    if (token === scanToken) loading.value = false;
  }
}

async function cancelScan() {
  try {
    await api.cleanerCancel();
  } catch {
    // ignore
  }
}

async function ignoreItem(item: CleanerItem) {
  try {
    whitelist.value = await api.cleanerAddWhitelist(item.path);
    selected.delete(item.path);
    delete treeCache[item.path];
    expandedNodes.delete(item.path);
    delete nodeMeta[item.path];
    const r = report.value;
    if (!r) return;
    for (const cat of r.categories) {
      cat.items = cat.items.filter((i) => i.path !== item.path);
    }
    recomputeReport();
    message.success('已加入白名单');
  } catch (e) {
    message.error(extractError(e));
  }
}

async function addWhitelistManual() {
  const entry = whitelistInput.value.trim();
  if (!entry) return;
  try {
    whitelist.value = await api.cleanerAddWhitelist(entry);
    whitelistInput.value = '';
    recomputeReportAfterWhitelist(entry);
    message.success('已添加到白名单');
  } catch (e) {
    message.error(extractError(e));
  }
}

async function pickWhitelistFolder() {
  const dir = await pickDirectory('选择要忽略的文件夹');
  if (!dir) return;
  whitelistInput.value = dir;
  await addWhitelistManual();
}

async function removeWhitelist(path: string) {
  try {
    whitelist.value = await api.cleanerRemoveWhitelist(path);
    message.success('已从白名单移除，重新扫描后生效');
  } catch (e) {
    message.error(extractError(e));
  }
}

function confirmClean() {
  const paths = [...selected];
  if (!paths.length) return;
  confirmPaths.value = paths;
  confirmTrash.value = useTrash.value;
  confirmSizeText.value = formatSize(selectedSize.value, unit1024.value);
  confirmOpen.value = true;
}

async function runConfirmedClean() {
  if (confirmDeleting.value) return;
  confirmDeleting.value = true;
  cleaning.value = true;
  try {
    const ok = await doClean(confirmPaths.value, confirmTrash.value);
    if (ok) confirmOpen.value = false;
  } finally {
    confirmDeleting.value = false;
    cleaning.value = false;
  }
}

async function doClean(paths: string[], trash: boolean): Promise<boolean> {
  try {
    const res = await api.cleanerClean(paths, trash);
    const freedText = formatSize(res.freedSize, unit1024.value);
    const failedCount = res.failed.length;
    if (trash) {
      if (res.trashedItems > 0) {
        message.success(
          failedCount
            ? `已移入回收站 ${res.trashedItems} 项，${failedCount} 项失败（可能正在使用）`
            : `已移入回收站 ${res.trashedItems} 项`
        );
      } else if (failedCount) {
        message.warning(`没有项目移入回收站，${failedCount} 项失败（可能正在使用）`);
      }
    } else if (res.deletedFiles > 0) {
      message.success(
        failedCount
          ? `已清理 ${res.deletedFiles} 个文件，释放 ${freedText}；${failedCount} 项失败（可能正在使用）`
          : `已清理 ${res.deletedFiles} 个文件，释放 ${freedText}`
      );
    } else if (failedCount) {
      message.warning(`没有文件被清理，${failedCount} 项失败（可能正在使用）`);
    }
    const succeeded = paths.filter(
      (p) => !res.failed.some((f) => isPathWithin(f.path, p))
    );
    applyCleanedPaths(succeeded);
    window.dispatchEvent(new Event('fm:refresh-all'));
    return true;
  } catch (e) {
    message.error(extractError(e));
    return false;
  }
}

function close() {
  scanToken++;
  if (loading.value) void api.cleanerCancel().catch(() => {});
  loading.value = false;
  showWhitelist.value = false;
  confirmOpen.value = false;
  ui.closeCleaner();
}

onMounted(async () => {
  unlistenProgress = await listen<{ scanned?: number; currentPath?: string; done?: boolean }>(
    'cleaner-progress',
    (ev) => {
      if (ev.payload.done) return;
      scanned.value = ev.payload.scanned || 0;
      currentPath.value = ev.payload.currentPath || '';
    }
  );
});

onUnmounted(() => {
  unlistenProgress?.();
});

watch(includePersonal, markOptionsDirty);

watch(
  () => ui.cleanerVisible,
  async (v) => {
    if (!v) {
      scanToken++;
      if (loading.value) void api.cleanerCancel().catch(() => {});
      loading.value = false;
      return;
    }
    showWhitelist.value = false;
    try {
      whitelist.value = await api.cleanerGetWhitelist();
    } catch {
      whitelist.value = [];
    }
    // 保留上一次的扫描结果、勾选、折叠和扫描选项状态，不自动扫描
  }
);
</script>

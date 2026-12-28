<template>
  <n-modal
    :show="ui.settingsVisible"
    preset="card"
    title="设置"
    style="width: 700px"
    @update:show="(v: boolean) => (ui.settingsVisible = v)"
  >
    <div class="settings-body">
      <div class="settings-section-title">外观</div>
      <n-form
        label-placement="left"
        label-width="110"
        label-align="left"
        size="small"
        :show-feedback="false"
        class="settings-form"
      >
        <n-form-item label="界面语言">
          <n-select
            v-model:value="s.language"
            class="settings-control"
            :options="localeOptions"
            :render-label="renderLocaleLabel"
          />
        </n-form-item>
        <n-form-item label="主题">
          <n-radio-group v-model:value="s.theme" size="small">
            <n-radio-button value="system">跟随系统</n-radio-button>
            <n-radio-button value="light">浅色</n-radio-button>
            <n-radio-button value="dark">深色</n-radio-button>
          </n-radio-group>
        </n-form-item>
        <n-form-item label="主题配色">
          <n-select
            :value="s.colorTheme"
            class="settings-control"
            :options="themeOptions"
            :render-label="renderThemeLabel"
            @update:value="applyColorTheme"
          />
        </n-form-item>
        <n-form-item label="主题色">
          <div class="settings-accent-wrap">
            <n-color-picker
              v-model:value="s.accentColor"
              size="small"
              :modes="['hex']"
              :show-alpha="false"
              :disabled="s.colorTheme !== 'custom'"
              style="width: 210px"
            />
            <span v-if="s.colorTheme !== 'custom'" class="settings-hint">
              预置配色已锁定，选择“自定义”后可修改主题色
            </span>
          </div>
        </n-form-item>
        <n-form-item label="界面密度">
          <n-radio-group v-model:value="s.density" size="small">
            <n-radio-button value="normal">标准</n-radio-button>
            <n-radio-button value="compact">紧凑</n-radio-button>
          </n-radio-group>
        </n-form-item>
        <n-form-item label="界面字体">
          <n-select
            v-model:value="s.fontFamily"
            class="settings-control"
            :options="fontFamilyOptions"
          />
        </n-form-item>
        <n-form-item label="字体大小">
          <n-select v-model:value="s.fontSize" class="settings-control" :options="fontSizeOptions" />
        </n-form-item>
        <n-form-item label="工具栏样式">
          <n-radio-group v-model:value="s.toolbarStyle" size="small">
            <n-radio-button value="command">现代命令栏</n-radio-button>
            <n-radio-button value="ribbon">Win10 Ribbon 功能区</n-radio-button>
          </n-radio-group>
        </n-form-item>
        <n-form-item label="默认视图">
          <n-radio-group v-model:value="s.viewMode" size="small">
            <n-radio-button value="details">详细信息</n-radio-button>
            <n-radio-button value="icons">图标</n-radio-button>
          </n-radio-group>
        </n-form-item>
        <n-form-item label="图标大小">
          <n-select
            v-model:value="s.iconSize"
            class="settings-control"
            :options="iconSizeOptions"
          />
        </n-form-item>
        <n-form-item label="详细信息列">
          <n-space :size="16">
            <n-checkbox v-model:checked="s.columnVisibility.modified">修改日期</n-checkbox>
            <n-checkbox v-model:checked="s.columnVisibility.type">类型</n-checkbox>
            <n-checkbox v-model:checked="s.columnVisibility.size">大小</n-checkbox>
          </n-space>
        </n-form-item>
        <n-form-item label="表格边框">
          <n-space align="center" :size="10">
            <n-switch v-model:value="s.showTableBorders" size="small" />
            <span class="settings-text dim">详细信息视图中显示表格边框线</span>
          </n-space>
        </n-form-item>
        <n-form-item label="动画效果">
          <n-space align="center" :size="10">
            <n-switch v-model:value="s.animations" size="small" />
            <span class="settings-text dim">启用界面过渡与动画</span>
          </n-space>
        </n-form-item>
        <n-form-item label="高对比度">
          <n-space align="center" :size="10">
            <n-switch v-model:value="s.highContrast" size="small" />
            <span class="settings-text dim">增强边框与文字对比度</span>
          </n-space>
        </n-form-item>
      </n-form>

      <n-divider class="settings-divider" />

      <div class="settings-section-title">文件与显示</div>
      <n-form
        label-placement="left"
        label-width="110"
        label-align="left"
        size="small"
        :show-feedback="false"
        class="settings-form"
      >
        <n-form-item label="显示隐藏文件">
          <n-switch v-model:value="s.showHidden" size="small" />
        </n-form-item>
        <n-form-item label="显示文件扩展名">
          <n-switch v-model:value="s.showExtensions" size="small" />
        </n-form-item>
        <n-form-item label="侧边栏">
          <n-space :size="16">
            <n-checkbox v-model:checked="s.sidebarShowQuickAccess">快速访问</n-checkbox>
            <n-checkbox v-model:checked="s.sidebarShowLocations">位置</n-checkbox>
            <n-checkbox v-model:checked="s.sidebarShowTree">目录树</n-checkbox>
            <n-checkbox v-model:checked="s.sidebarShowDisks">磁盘</n-checkbox>
            <n-checkbox v-model:checked="s.sidebarShowRemote">远程</n-checkbox>
          </n-space>
        </n-form-item>
        <n-form-item label="快速访问">
          <n-space :size="[16, 8]" class="quick-access-checks">
            <n-checkbox
              v-for="pl in quickAccessPlaces"
              :key="pl.key"
              :checked="!s.quickAccessHidden.includes(pl.key)"
              @update:checked="(v: boolean) => setQuickAccessVisible(pl.key, v)"
            >
              {{ pl.name }}
            </n-checkbox>
          </n-space>
        </n-form-item>
        <n-form-item label="大小单位">
          <n-radio-group v-model:value="s.unit1024" size="small">
            <n-radio-button :value="true">1024 进制（KB）</n-radio-button>
            <n-radio-button :value="false">1000 进制</n-radio-button>
          </n-radio-group>
        </n-form-item>
        <n-form-item label="删除前确认">
          <n-switch v-model:value="s.deleteConfirm" size="small" />
        </n-form-item>
        <n-form-item label="冲突处理">
          <n-select
            v-model:value="s.conflictPolicy"
            class="settings-control"
            :options="conflictPolicyOptions"
          />
        </n-form-item>
        <n-form-item label="文件夹优先">
          <n-space align="center" :size="10">
            <n-switch v-model:value="s.foldersFirst" size="small" />
            <span class="settings-text dim">文件夹始终排在文件前面</span>
          </n-space>
        </n-form-item>
        <n-form-item label="拖拽移动">
          <n-space align="center" :size="10">
            <n-switch v-model:value="s.allowDragMove" size="small" />
            <span class="settings-text dim">允许拖动文件到文件夹（关闭时禁用文件拖拽，避免误移动）</span>
          </n-space>
        </n-form-item>
        <n-form-item label="回收站清理">
          <n-space align="center" :size="10">
            <n-switch v-model:value="s.trashAutoPurge" size="small" />
            <span class="settings-text dim">30 天后自动移除回收站中的项目</span>
          </n-space>
        </n-form-item>
      </n-form>

      <n-divider class="settings-divider" />

      <div class="settings-section-title">记录与隐私</div>
      <n-form
        label-placement="left"
        label-width="110"
        label-align="left"
        size="small"
        :show-feedback="false"
        class="settings-form"
      >
        <n-form-item label="最近访问">
          <n-space align="center" :size="10">
            <n-switch v-model:value="s.recentEnabled" size="small" />
            <span class="settings-text dim">记录并在侧边栏显示最近访问的位置和文件</span>
          </n-space>
        </n-form-item>
        <n-form-item label="操作历史">
          <n-space align="center" :size="10">
            <n-switch v-model:value="s.historyEnabled" size="small" />
            <span class="settings-text dim">记录并显示操作历史（关闭后隐藏入口且不记录日志，撤销/重做仍可用）</span>
          </n-space>
        </n-form-item>
      </n-form>

      <n-divider class="settings-divider" />

      <div class="settings-section-title">传输与通知</div>
      <n-form
        label-placement="left"
        label-width="110"
        label-align="left"
        size="small"
        :show-feedback="false"
        class="settings-form"
      >
        <n-form-item label="自动关闭进度面板">
          <n-switch v-model:value="s.transferAutoClose" size="small" />
        </n-form-item>
        <n-form-item label="自动关闭延时">
          <n-select
            v-model:value="s.transferAutoCloseDelay"
            class="settings-control"
            :disabled="!s.transferAutoClose"
            :options="autoCloseOptions"
          />
        </n-form-item>
        <n-form-item label="速度限制">
          <n-space align="center" :size="10">
            <n-input-number
              v-model:value="s.transferSpeedLimitMb"
              size="small"
              :min="0"
              :step="1"
              :show-button="false"
              style="width: 110px"
            />
            <span class="settings-text dim">MB/s（0 表示不限制）</span>
          </n-space>
        </n-form-item>
      </n-form>

      <n-divider class="settings-divider" />

      <div class="settings-section-title">状态栏</div>
      <n-form
        label-placement="left"
        label-width="110"
        label-align="left"
        size="small"
        :show-feedback="false"
        class="settings-form"
      >
        <n-form-item label="显示项目">
          <n-space :size="16">
            <n-checkbox v-model:checked="s.statusShowCount">项目数</n-checkbox>
            <n-checkbox v-model:checked="s.statusShowSelected">选中信息</n-checkbox>
            <n-checkbox v-model:checked="s.statusShowSelectedName">选中名称</n-checkbox>
            <n-checkbox v-model:checked="s.statusShowSize">选中大小</n-checkbox>
            <n-checkbox v-model:checked="s.statusShowVolume">磁盘容量</n-checkbox>
            <n-checkbox v-model:checked="s.statusShowCut">剪切板提示</n-checkbox>
          </n-space>
        </n-form-item>
      </n-form>

      <n-divider class="settings-divider" />

      <div class="settings-section-title">快捷键</div>
      <n-form
        label-placement="left"
        label-width="110"
        label-align="left"
        size="small"
        :show-feedback="false"
        class="settings-form"
      >
        <n-form-item label="键位方案">
          <n-space align="center" :size="10" wrap>
            <n-radio-group v-model:value="s.keymapPreset" size="small">
              <n-radio-button value="windows">Windows 风格（Ctrl）</n-radio-button>
              <n-radio-button value="mac">macOS 风格（Cmd）</n-radio-button>
            </n-radio-group>
            <n-button size="tiny" @click="ui.customShortcutsVisible = true">自定义快捷键…</n-button>
            <n-button size="tiny" @click="ui.shortcutsVisible = true">快捷键速查</n-button>
          </n-space>
        </n-form-item>
      </n-form>

      <template v-if="isMac">
      <n-divider class="settings-divider" />

      <div class="settings-section-title">权限</div>
      <n-form
        label-placement="left"
        label-width="110"
        label-align="left"
        size="small"
        :show-feedback="false"
        class="settings-form"
      >
        <n-form-item label="文件访问权限">
          <div class="settings-perm">
            <n-space align="center" :size="10">
              <n-tag size="small" :type="fda ? 'success' : 'warning'" :bordered="false">
                {{ fda ? '已授权完全磁盘访问' : '未检测到完全磁盘访问权限' }}
              </n-tag>
              <n-button size="tiny" @click="openFda">打开系统设置</n-button>
              <n-button size="tiny" :loading="fdaChecking" @click="recheckFda">
                重新检测
              </n-button>
              <n-button v-if="!fda" size="tiny" type="primary" @click="restartApplication">
                重启应用
              </n-button>
            </n-space>
            <div v-if="!fda" class="settings-perm-hint">
              在「系统设置 → 隐私与安全性 → 完全磁盘访问权限」打开本应用开关后，需要退出并重新打开应用才会生效（或直接点“重启应用”）。若列表里已有旧的“WinFile”条目，请先移除再重新添加 /Applications/WinFile.app。
            </div>
          </div>
        </n-form-item>
      </n-form>
      </template>

    </div>

    <template #footer>
      <div class="modal-footer">
        <n-button type="primary" @click="ui.settingsVisible = false">完成</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, h, ref, watch } from 'vue';
import {
  NButton,
  NCheckbox,
  NColorPicker,
  NDivider,
  NForm,
  NFormItem,
  NInputNumber,
  NModal,
  NRadioButton,
  NRadioGroup,
  NSelect,
  NSpace,
  NSwitch,
  NTag,
} from 'naive-ui';
import { api } from '../services/api';
import { useUiStore } from '../stores/ui';
import { useSettingsStore } from '../stores/settings';
import { useFsStore } from '../stores/fs';
import { restartApp } from '../lib/updater';
import { FONT_FAMILY_OPTIONS, FONT_SIZE_OPTIONS } from '../utils/font';
import { LOCALE_OPTIONS } from '../utils/i18n';
import {
  COLOR_THEME_PRESETS,
  CUSTOM_THEME_ID,
  getThemePalette,
  getThemePreset,
  resolveAccent,
} from '../utils/themes';
import { isDefaultQuickAccessPlace, placeKey } from '../utils/place';
import { isMacPlatform } from '../utils/platform';

const ui = useUiStore();
const isMac = isMacPlatform();
const settingsStore = useSettingsStore();
const primaryFs = useFsStore();
const s = computed(() => settingsStore.settings);
const quickAccessPlaces = computed(() =>
  primaryFs.sidebar.places
    .filter(isDefaultQuickAccessPlace)
    .map((pl) => ({ key: placeKey(pl), name: pl.name }))
);

function setQuickAccessVisible(key: string, visible: boolean) {
  const hidden = settingsStore.settings.quickAccessHidden;
  if (visible) {
    settingsStore.settings.quickAccessHidden = hidden.filter((k) => k !== key);
  } else if (!hidden.includes(key)) {
    settingsStore.settings.quickAccessHidden = [...hidden, key];
  }
}

const fda = ref(true);
const fdaChecking = ref(false);

const autoCloseOptions = [
  { label: '2 秒', value: 2000 },
  { label: '3 秒', value: 3000 },
  { label: '5 秒（默认）', value: 5000 },
  { label: '10 秒', value: 10000 },
  { label: '20 秒', value: 20000 },
  { label: '30 秒', value: 30000 },
  { label: '1 分钟', value: 60000 },
  { label: '2 分钟', value: 120000 },
  { label: '5 分钟', value: 300000 },
];

const localeOptions = LOCALE_OPTIONS;

function renderLocaleLabel(option: { label?: string; value?: string }) {
  const label = String(option.label ?? '');
  if (option.value === 'system') return label;
  return h('span', { 'data-no-i18n': '' }, label);
}

const themeOptions = [
  ...COLOR_THEME_PRESETS.map((preset) => ({
    label: preset.label,
    value: preset.id,
  })),
  { label: '自定义', value: CUSTOM_THEME_ID },
];

function renderThemeLabel(option: { label?: string; value?: string }) {
  const id = String(option.value ?? '');
  const isCustom = id === CUSTOM_THEME_ID;
  const preset = getThemePreset(id);
  const swatch = isCustom
    ? `linear-gradient(135deg, ${s.value.accentColor || preset.light.accent} 0 50%, ${
        preset.dark.bg
      } 50% 100%)`
    : `linear-gradient(135deg, ${preset.light.accent} 0 50%, ${preset.dark.accent} 50% 100%)`;
  return h(
    'span',
    { style: 'display:inline-flex;align-items:center;gap:8px' },
    [
      h('span', {
        style: [
          'display:inline-block',
          'width:14px',
          'height:14px',
          'border-radius:50%',
          'flex-shrink:0',
          `background:${swatch}`,
          `border:1px solid ${preset.light.borderStrong}`,
        ].join(';'),
      }),
      h('span', String(option.label ?? '')),
    ]
  );
}

function applyColorTheme(id: string) {
  s.value.colorTheme = id;
  if (id !== CUSTOM_THEME_ID) {
    s.value.accentColor = getThemePalette(id, settingsStore.isDark).accent;
  } else {
    s.value.accentColor = resolveAccent(
      CUSTOM_THEME_ID,
      s.value.accentColor,
      settingsStore.isDark
    );
  }
}
const conflictPolicyOptions = [
  { label: '每次询问', value: 'ask' },
  { label: '全部替换', value: 'replace' },
  { label: '全部跳过', value: 'skip' },
  { label: '全部保留两者（自动重命名）', value: 'keepBoth' },
];
const fontFamilyOptions = FONT_FAMILY_OPTIONS;
const fontSizeOptions = FONT_SIZE_OPTIONS;

const iconSizeOptions = [
  { label: '小图标', value: 'sm' },
  { label: '中图标', value: 'md' },
  { label: '大图标', value: 'lg' },
  { label: '超大图标', value: 'xl' },
];


watch(
  () => ui.settingsVisible,
  async (v) => {
    if (v) {
      try {
        fda.value = await api.hasFullDiskAccess();
      } catch {
        fda.value = true;
      }
    }
  }
);

async function openFda() {
  try {
    await api.openFullDiskAccessSettings();
  } catch {
    // ignore
  }
}

async function recheckFda() {
  fdaChecking.value = true;
  try {
    fda.value = await api.hasFullDiskAccess();
  } catch {
    // ignore
  } finally {
    fdaChecking.value = false;
  }
}

async function restartApplication() {
  try {
    await restartApp();
  } catch {
    // ignore
  }
}
</script>
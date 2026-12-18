<template>
  <n-config-provider
    :theme="theme"
    :theme-overrides="themeOverrides"
    :locale="zhCN"
    :date-locale="dateZhCN"
  >
    <n-global-style />
    <n-message-provider />
    <n-dialog-provider />
    <MainLayout />
  </n-config-provider>
</template>

<script setup lang="ts">
import { computed, watchEffect } from 'vue';
import {
  NConfigProvider,
  NDialogProvider,
  NGlobalStyle,
  NMessageProvider,
  darkTheme,
  dateZhCN,
  zhCN,
  type GlobalThemeOverrides,
} from 'naive-ui';
import { useSettingsStore } from './stores/settings';
import { getFontFamilyCss, getFontScale } from './utils/font';
import MainLayout from './components/MainLayout.vue';

const settingsStore = useSettingsStore();
const theme = computed(() => (settingsStore.isDark ? darkTheme : null));

// 弹窗会被 teleport 到 body 下，需把字体变量挂到根元素，保证弹窗内自定义样式同步缩放
watchEffect(() => {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  root.style.setProperty('--font-scale', String(getFontScale(settingsStore.settings.fontSize)));
  root.style.setProperty('--font-family', getFontFamilyCss(settingsStore.settings.fontFamily));
});

const themeOverrides = computed<GlobalThemeOverrides>(() => {
  const accent = settingsStore.settings.accentColor || '#0078d4';
  const scale = getFontScale(settingsStore.settings.fontSize);
  const baseFont = `${(13 * scale).toFixed(1)}px`;
  const smallFont = `${(11.5 * scale).toFixed(1)}px`;
  const fontFamily = getFontFamilyCss(settingsStore.settings.fontFamily);
  const compact = settingsStore.settings.density === 'compact';
  return {
  common: {
    primaryColor: accent,
    primaryColorHover: accent,
    primaryColorPressed: accent,
    primaryColorSuppl: accent,
    borderRadius: '4px',
    borderRadiusSmall: '3px',
    fontFamily,
    fontSize: baseFont,
    fontSizeSmall: smallFont,
    fontSizeMedium: baseFont,
    heightSmall: `${Math.round((compact ? 26 : 28) * scale)}px`,
    heightMedium: `${Math.round((compact ? 28 : 32) * scale)}px`,
  },
  DataTable: {
    thColor: settingsStore.isDark ? '#252526' : '#f3f3f3',
    thTextColor: settingsStore.isDark ? '#dcdcdc' : '#333333',
    tdColorHover: settingsStore.isDark ? '#2a2d2e' : '#eef6fd',
    borderColor: settingsStore.isDark ? '#333333' : '#e5e5e5',
    thPaddingSmall: '5px 10px',
    tdPaddingSmall: '4px 10px',
  },
  Menu: {
    itemHeight: '30px',
  },
  Tree: {
    nodeHeight: '26px',
  },
  };
});
</script>
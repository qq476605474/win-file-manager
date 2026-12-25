<template>
  <n-config-provider
    :theme="theme"
    :theme-overrides="themeOverrides"
    :locale="naiveLocale.locale"
    :date-locale="naiveLocale.date"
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
  dateDeDE,
  dateEnUS,
  dateEsES,
  dateFrFR,
  dateItIT,
  dateJaJP,
  dateKoKR,
  dateZhCN,
  dateZhTW,
  deDE,
  enUS,
  esES,
  frFR,
  itIT,
  jaJP,
  koKR,
  zhCN,
  zhTW,
  type GlobalThemeOverrides,
} from 'naive-ui';
import { useSettingsStore } from './stores/settings';
import { resolveLocale } from './utils/i18n';
import { getFontFamilyCss, getFontScale } from './utils/font';
import { getThemePalette, resolveAccent, resolveAccentHover } from './utils/themes';
import MainLayout from './components/MainLayout.vue';

const settingsStore = useSettingsStore();
const theme = computed(() => (settingsStore.isDark ? darkTheme : null));

const NAIVE_LOCALES = {
  'zh-CN': { locale: zhCN, date: dateZhCN },
  'zh-TW': { locale: zhTW, date: dateZhTW },
  'en-US': { locale: enUS, date: dateEnUS },
  fr: { locale: frFR, date: dateFrFR },
  de: { locale: deDE, date: dateDeDE },
  it: { locale: itIT, date: dateItIT },
  es: { locale: esES, date: dateEsES },
  ja: { locale: jaJP, date: dateJaJP },
  ko: { locale: koKR, date: dateKoKR },
} as const;

const naiveLocale = computed(
  () => NAIVE_LOCALES[resolveLocale(settingsStore.settings.language)]
);

const palette = computed(() =>
  getThemePalette(settingsStore.settings.colorTheme, settingsStore.isDark)
);

// 弹窗会被 teleport 到 body 下，需把字体与主题变量挂到根元素，保证弹窗与自定义样式同步
watchEffect(() => {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  const p = palette.value;
  root.style.setProperty('--font-scale', String(getFontScale(settingsStore.settings.fontSize)));
  root.style.setProperty('--font-family', getFontFamilyCss(settingsStore.settings.fontFamily));
  root.style.setProperty('--bg', p.bg);
  root.style.setProperty('--bg-subtle', p.bgSubtle);
  root.style.setProperty('--titlebar', p.titlebar);
  root.style.setProperty('--border', p.border);
  root.style.setProperty('--border-strong', p.borderStrong);
  root.style.setProperty('--text', p.text);
  root.style.setProperty('--text-dim', p.textDim);
  root.style.setProperty('--hover', p.hover);
  root.style.setProperty('--selected', p.selected);
  root.style.setProperty('--selected-strong', p.selectedStrong);
  root.style.setProperty(
    '--accent',
    resolveAccent(
      settingsStore.settings.colorTheme,
      settingsStore.settings.accentColor,
      settingsStore.isDark
    )
  );
  root.style.setProperty('--danger', p.danger);
  root.style.backgroundColor = p.bg;
  root.style.color = p.text;
});

const themeOverrides = computed<GlobalThemeOverrides>(() => {
  const p = palette.value;
  const dark = settingsStore.isDark;
  const accent = resolveAccent(
    settingsStore.settings.colorTheme,
    settingsStore.settings.accentColor,
    dark
  );
  const accentHover = resolveAccentHover(
    settingsStore.settings.colorTheme,
    settingsStore.settings.accentColor,
    dark
  );
  const scale = getFontScale(settingsStore.settings.fontSize);
  const baseFont = `${(13 * scale).toFixed(1)}px`;
  const smallFont = `${(11.5 * scale).toFixed(1)}px`;
  const fontFamily = getFontFamilyCss(settingsStore.settings.fontFamily);
  const compact = settingsStore.settings.density === 'compact';
  return {
  common: {
    primaryColor: accent,
    primaryColorHover: accentHover,
    primaryColorPressed: accentHover,
    primaryColorSuppl: accent,
    bodyColor: p.bg,
    cardColor: p.card,
    modalColor: p.card,
    popoverColor: p.card,
    tableColor: p.bg,
    inputColor: p.input,
    textColorBase: p.text,
    textColor1: p.text,
    textColor2: p.text,
    textColor3: p.textDim,
    borderColor: p.border,
    dividerColor: p.border,
    hoverColor: p.hover,
    borderRadius: '6px',
    borderRadiusSmall: '4px',
    fontFamily,
    fontSize: baseFont,
    fontSizeSmall: smallFont,
    fontSizeMedium: baseFont,
    heightSmall: `${Math.round((compact ? 26 : 28) * scale)}px`,
    heightMedium: `${Math.round((compact ? 28 : 32) * scale)}px`,
  },
  Button: {
    borderRadiusSmall: '4px',
    borderRadiusMedium: '5px',
    textColorPrimary: '#ffffff',
    textColorHoverPrimary: '#ffffff',
    textColorPressedPrimary: '#ffffff',
  },
  Card: {
    borderRadius: '10px',
    color: p.card,
    borderColor: p.border,
    titleTextColor: p.text,
  },
  Dialog: {
    borderRadius: '12px',
    color: p.card,
    titleTextColor: p.text,
  },
  DataTable: {
    thColor: p.tableHeader,
    thTextColor: p.text,
    tdColor: p.bg,
    tdColorHover: p.hover,
    borderColor: p.border,
    thPaddingSmall: '5px 10px',
    tdPaddingSmall: '4px 10px',
  },
  Dropdown: {
    color: p.card,
    optionTextColor: p.text,
    optionTextColorHover: p.text,
    optionColorHover: p.selected,
    borderRadius: '8px',
  },
  Input: {
    color: p.input,
    colorFocus: p.input,
    border: `1px solid ${p.border}`,
    borderHover: `1px solid ${p.borderStrong}`,
    borderFocus: `1px solid ${accent}`,
    borderRadius: '6px',
    textColor: p.text,
  },
  Menu: {
    itemHeight: '30px',
    color: p.card,
    itemColorHover: p.selected,
  },
  Select: {
    peers: {
      InternalSelection: {
        color: p.input,
        colorActive: p.input,
        border: `1px solid ${p.border}`,
        borderHover: `1px solid ${p.borderStrong}`,
        borderFocus: `1px solid ${accent}`,
        borderActive: `1px solid ${accent}`,
        textColor: p.text,
      },
      InternalSelectMenu: {
        color: p.card,
        optionTextColor: p.text,
        optionTextColorActive: accent,
        optionColorPending: p.selected,
        optionColorActive: p.selected,
      },
    },
  },
  Tree: {
    nodeHeight: '26px',
    nodeColorActive: p.selected,
    nodeTextColor: p.text,
  },
  };
});
</script>
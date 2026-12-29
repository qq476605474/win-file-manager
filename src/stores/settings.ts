import { defineStore } from 'pinia';
import { computed, reactive, ref, watch } from 'vue';
import type { Settings, SortKey, SortOrder } from '../types';
import { api } from '../services/api';
import { isFontFamilyKey, isFontSizeKey } from '../utils/font';
import { isLocaleValue, resolveLocale, setLocale } from '../utils/i18n';
import { CUSTOM_THEME_ID, isColorThemeValue, resolveAccent } from '../utils/themes';
import { isLocalFsPath, isRootPath } from '../utils/path';

export const DEFAULT_SETTINGS: Settings = {
  theme: 'system',
  showHidden: false,
  showExtensions: true,
  unit1024: true,
  deleteConfirm: true,
  foldersFirst: false,
  allowDragMove: false,
  showTableBorders: false,
  trashAutoPurge: false,
  viewMode: 'details',
  iconSize: 'md',
  columnVisibility: { modified: true, type: true, size: true },
  columnWidths: { name: 340, modified: 170, parent: 260, type: 140, size: 110 },
  sidebarWidth: 220,
  previewVisible: true,
  previewWidth: 320,
  transferAutoClose: true,
  transferAutoCloseDelay: 5000,
  conflictPolicy: 'ask',
  recentPaths: [],
  recentFiles: [],
  accentColor: '#2563eb',
  colorTheme: 'win11',
  density: 'normal',
  fontSize: 'medium',
  fontFamily: 'system',
  recentEnabled: true,
  historyEnabled: true,
  language: 'system',
  toolbarStyle: 'command',
  keymapPreset: 'windows',
  customShortcuts: {},
  dualPane: false,
  paneRatio: 0.5,
  secondaryPath: '',
  pinnedPaths: [],
  quickAccessHidden: [],
  sidebarShowQuickAccess: true,
  sidebarShowLocations: true,
  sidebarShowTree: true,
  sidebarShowDisks: true,
  sidebarShowRemote: true,
  treePinnedPaths: [],
  sidebarGroups: [],
  statusShowCount: true,
  statusShowSelected: true,
  statusShowSelectedName: true,
  statusShowSize: true,
  statusShowVolume: true,
  statusShowCut: true,
  animations: true,
  highContrast: false,
  transferSpeedLimitMb: 0,
  batchRenamePresets: [],
  sortByDir: {},
};

export const useSettingsStore = defineStore('settings', () => {
  const settings = reactive<Settings>(structuredClone(DEFAULT_SETTINGS));
  const loaded = ref(false);
  const systemDark = ref(
    typeof window !== 'undefined' && window.matchMedia
      ? window.matchMedia('(prefers-color-scheme: dark)').matches
      : false
  );

  if (typeof window !== 'undefined' && window.matchMedia) {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    mq.addEventListener?.('change', (e) => {
      systemDark.value = e.matches;
    });
  }

  const isDark = computed(() => {
    if (settings.theme === 'dark') return true;
    if (settings.theme === 'light') return false;
    return systemDark.value;
  });

  let saveTimer: ReturnType<typeof setTimeout> | undefined;

  function scheduleSave() {
    if (!loaded.value) return;
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      api.saveSettings(JSON.parse(JSON.stringify(settings))).catch(() => {});
    }, 250);
  }

  async function load() {
    if (loaded.value) return;
    try {
      const raw = (await api.loadSettings()) as Partial<Settings> | null;
      if (raw && typeof raw === 'object') {
        const merged: Settings = {
          ...structuredClone(DEFAULT_SETTINGS),
          ...raw,
          columnVisibility: {
            ...DEFAULT_SETTINGS.columnVisibility,
            ...(raw.columnVisibility || {}),
          },
          columnWidths: { ...DEFAULT_SETTINGS.columnWidths, ...(raw.columnWidths || {}) },
          previewVisible: raw.previewVisible !== false,
          previewWidth:
            typeof raw.previewWidth === 'number' && raw.previewWidth >= 220
              ? raw.previewWidth
              : DEFAULT_SETTINGS.previewWidth,
          foldersFirst: raw.foldersFirst === true,
          allowDragMove: raw.allowDragMove === true,
          showTableBorders: raw.showTableBorders === true,
          trashAutoPurge: raw.trashAutoPurge === true,
          transferAutoClose: raw.transferAutoClose !== false,
          transferAutoCloseDelay:
            typeof raw.transferAutoCloseDelay === 'number' && raw.transferAutoCloseDelay > 0
              ? raw.transferAutoCloseDelay
              : DEFAULT_SETTINGS.transferAutoCloseDelay,
          conflictPolicy: ['replace', 'skip', 'keepBoth'].includes(raw.conflictPolicy as string)
            ? (raw.conflictPolicy as Settings['conflictPolicy'])
            : 'ask',
          recentPaths: Array.isArray(raw.recentPaths) ? raw.recentPaths : [],
          recentFiles: Array.isArray(raw.recentFiles) ? raw.recentFiles : [],
          colorTheme: isColorThemeValue(raw.colorTheme) ? raw.colorTheme : 'win11',
          accentColor:
            typeof raw.accentColor === 'string' && /^#[0-9a-fA-F]{6}$/.test(raw.accentColor)
              ? raw.accentColor
              : DEFAULT_SETTINGS.accentColor,
          density: raw.density === 'compact' ? 'compact' : 'normal',
          fontSize: isFontSizeKey(raw.fontSize) ? raw.fontSize : 'medium',
          fontFamily: isFontFamilyKey(raw.fontFamily) ? raw.fontFamily : 'system',
          recentEnabled: raw.recentEnabled !== false,
          historyEnabled: raw.historyEnabled !== false,
          language: isLocaleValue(raw.language) ? raw.language : 'system',
          toolbarStyle: raw.toolbarStyle === 'ribbon' ? 'ribbon' : 'command',
          keymapPreset: raw.keymapPreset === 'mac' ? 'mac' : 'windows',
          customShortcuts:
            raw.customShortcuts && typeof raw.customShortcuts === 'object'
              ? { ...raw.customShortcuts }
              : {},
          dualPane: raw.dualPane === true,
          paneRatio:
            typeof raw.paneRatio === 'number' && raw.paneRatio >= 0.2 && raw.paneRatio <= 0.8
              ? raw.paneRatio
              : 0.5,
          secondaryPath: typeof raw.secondaryPath === 'string' ? raw.secondaryPath : '',
          pinnedPaths: Array.isArray(raw.pinnedPaths) ? raw.pinnedPaths : [],
          quickAccessHidden: Array.isArray(raw.quickAccessHidden)
            ? raw.quickAccessHidden.filter((k): k is string => typeof k === 'string')
            : [],
          sidebarShowQuickAccess: raw.sidebarShowQuickAccess !== false,
          sidebarShowLocations: raw.sidebarShowLocations !== false,
          sidebarShowTree: raw.sidebarShowTree !== false,
          sidebarShowDisks: raw.sidebarShowDisks !== false,
          sidebarShowRemote: raw.sidebarShowRemote !== false,
          treePinnedPaths: (() => {
            const legacyRoot =
              typeof (raw as { treeRoot?: unknown }).treeRoot === 'string'
                ? ((raw as { treeRoot?: string }).treeRoot || '').trim()
                : '';
            const list = Array.isArray(raw.treePinnedPaths)
              ? raw.treePinnedPaths.filter(
                  (p): p is string => typeof p === 'string' && isLocalFsPath(p) && !isRootPath(p)
                )
              : [];
            if (
              legacyRoot &&
              isLocalFsPath(legacyRoot) &&
              !isRootPath(legacyRoot) &&
              !legacyRoot.endsWith('://') &&
              !list.includes(legacyRoot)
            ) {
              list.push(legacyRoot);
            }
            return [...new Set(list)];
          })(),
          sidebarGroups: Array.isArray(raw.sidebarGroups)
            ? raw.sidebarGroups
                .filter(
                  (g): g is { id: string; name: string; paths: string[] } =>
                    !!g && typeof g === 'object' && typeof g.name === 'string'
                )
                .map((g) => ({
                  id: typeof g.id === 'string' && g.id ? g.id : `grp-${Math.random().toString(36).slice(2)}`,
                  name: g.name,
                  paths: Array.isArray(g.paths)
                    ? g.paths.filter((p): p is string => typeof p === 'string')
                    : [],
                }))
            : [],
          statusShowCount: raw.statusShowCount !== false,
          statusShowSelected: raw.statusShowSelected !== false,
          statusShowSelectedName: raw.statusShowSelectedName !== false,
          statusShowSize: raw.statusShowSize !== false,
          statusShowVolume: raw.statusShowVolume !== false,
          statusShowCut: raw.statusShowCut !== false,
          animations: raw.animations !== false,
          highContrast: raw.highContrast === true,
          transferSpeedLimitMb:
            typeof raw.transferSpeedLimitMb === 'number' && raw.transferSpeedLimitMb >= 0
              ? raw.transferSpeedLimitMb
              : 0,
          batchRenamePresets: Array.isArray(raw.batchRenamePresets)
            ? raw.batchRenamePresets.filter(
                (p): p is { name: string; options: any } =>
                  !!p && typeof p === 'object' && typeof p.name === 'string' && !!p.options
              )
            : [],
          sortByDir: raw.sortByDir || {},
        };
        const darkNow =
          merged.theme === 'dark' || (merged.theme === 'system' && systemDark.value);
        if (merged.colorTheme !== CUSTOM_THEME_ID) {
          merged.accentColor = resolveAccent(merged.colorTheme, merged.accentColor, darkNow);
        }
        Object.assign(settings, merged);
      }
    } catch {
      // 使用默认设置
    }
    loaded.value = true;
    if (!settings.recentEnabled) {
      settings.recentPaths = [];
      settings.recentFiles = [];
    }
    api.setHistoryRecording(settings.historyEnabled).catch(() => {});
    const applyLanguage = () => {
      const effective = resolveLocale(settings.language);
      setLocale(effective);
      api.setAppLanguage(effective).catch(() => {});
    };
    applyLanguage();
    if (typeof window !== 'undefined') {
      window.addEventListener('languagechange', () => {
        if (settings.language === 'system') applyLanguage();
      });
    }
    watch(settings, scheduleSave, { deep: true });
    // 预置配色随深浅色自动切换强调色；自定义配色保留用户颜色
    watch(isDark, (dark) => {
      if (!loaded.value) return;
      if (settings.colorTheme !== CUSTOM_THEME_ID) {
        settings.accentColor = resolveAccent(settings.colorTheme, settings.accentColor, dark);
      }
    });
    watch(
      () => settings.language,
      () => applyLanguage()
    );
    watch(
      () => settings.recentEnabled,
      (enabled) => {
        if (!enabled) {
          settings.recentPaths = [];
          settings.recentFiles = [];
        }
      }
    );
    watch(
      () => settings.historyEnabled,
      (enabled) => {
        api.setHistoryRecording(enabled).catch(() => {});
      }
    );
  }

  function getSortForDir(path: string): { key: SortKey; order: SortOrder } {
    return settings.sortByDir[path] || { key: 'name', order: 'asc' };
  }

  function setSortForDir(path: string, key: SortKey, order: SortOrder) {
    if (!path || path === 'trash://') return;
    settings.sortByDir[path] = { key, order };
  }

  return { settings, loaded, isDark, load, getSortForDir, setSortForDir };
});
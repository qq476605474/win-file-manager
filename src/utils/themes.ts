export interface ThemePalette {
  bg: string;
  bgSubtle: string;
  titlebar: string;
  border: string;
  borderStrong: string;
  text: string;
  textDim: string;
  hover: string;
  selected: string;
  selectedStrong: string;
  accent: string;
  accentHover: string;
  danger: string;
  card: string;
  input: string;
  tableHeader: string;
}

export interface ColorThemePreset {
  id: string;
  label: string;
  light: ThemePalette;
  dark: ThemePalette;
}

export const COLOR_THEME_PRESETS: ColorThemePreset[] = [
  {
    id: 'win11',
    label: '冰川蓝（默认）',
    light: {
      bg: '#fafbfd', bgSubtle: '#f2f5fa', titlebar: '#edf2f9', border: '#dfe6f0',
      borderStrong: '#c2cedf', text: '#1b2430', textDim: '#667085', hover: '#e9f1fb',
      selected: '#d9e9ff', selectedStrong: '#bfd8ff', accent: '#2563eb',
      accentHover: '#1d4ed8', danger: '#dc2626', card: '#ffffff', input: '#ffffff',
      tableHeader: '#f1f5fb',
    },
    dark: {
      bg: '#12161f', bgSubtle: '#181e2a', titlebar: '#171d28', border: '#273244',
      borderStrong: '#3a4960', text: '#e8edf5', textDim: '#94a3b8', hover: '#1e293b',
      selected: '#1d3a5f', selectedStrong: '#264c7d', accent: '#60a5fa',
      accentHover: '#93c5fd', danger: '#f87171', card: '#171d28', input: '#1b2331',
      tableHeader: '#1a2231',
    },
  },
  {
    id: 'nord',
    label: '北欧极光',
    light: {
      bg: '#f4f7fa', bgSubtle: '#e9eff5', titlebar: '#e2eaf2', border: '#d0dbe6',
      borderStrong: '#b3c3d4', text: '#2e3440', textDim: '#5e6a7c', hover: '#e3edf7',
      selected: '#cfe2f3', selectedStrong: '#b5d4ee', accent: '#5e81ac',
      accentHover: '#4c6f98', danger: '#bf616a', card: '#fbfdff', input: '#ffffff',
      tableHeader: '#e8eff6',
    },
    dark: {
      bg: '#2e3440', bgSubtle: '#353c4a', titlebar: '#2a303c', border: '#434c5e',
      borderStrong: '#5b667a', text: '#eceff4', textDim: '#b6c0cf', hover: '#3b4353',
      selected: '#3f5876', selectedStrong: '#4c6d94', accent: '#88c0d0',
      accentHover: '#8fbcbb', danger: '#bf616a', card: '#353c4a', input: '#3a4252',
      tableHeader: '#333a48',
    },
  },
  {
    id: 'sakura',
    label: '樱花粉',
    light: {
      bg: '#fffafb', bgSubtle: '#fdf1f5', titlebar: '#fbe8ef', border: '#f3d5e0',
      borderStrong: '#e4b6c9', text: '#3b2531', textDim: '#8a6475', hover: '#fbe9f0',
      selected: '#f9d8e6', selectedStrong: '#f4bfd4', accent: '#d65a8a',
      accentHover: '#bf4475', danger: '#c9365a', card: '#ffffff', input: '#ffffff',
      tableHeader: '#fceef3',
    },
    dark: {
      bg: '#1f151b', bgSubtle: '#291c24', titlebar: '#241820', border: '#422b38',
      borderStrong: '#5c3d4e', text: '#f7e9ef', textDim: '#c4a0b1', hover: '#33222c',
      selected: '#4a2a3c', selectedStrong: '#64374f', accent: '#f08bb4',
      accentHover: '#f6a6c6', danger: '#ff7a9a', card: '#291c24', input: '#30202a',
      tableHeader: '#281a22',
    },
  },
  {
    id: 'matcha',
    label: '抹茶绿',
    light: {
      bg: '#fbfdf8', bgSubtle: '#f1f7ec', titlebar: '#e9f2e2', border: '#d8e6cf',
      borderStrong: '#b8cea9', text: '#223022', textDim: '#5f735c', hover: '#e8f3e1',
      selected: '#d6ebcb', selectedStrong: '#bfe0af', accent: '#4f8a4a',
      accentHover: '#3f743b', danger: '#c94a4a', card: '#ffffff', input: '#ffffff',
      tableHeader: '#eef6ea',
    },
    dark: {
      bg: '#151d17', bgSubtle: '#1d2820', titlebar: '#19231b', border: '#2d3e31',
      borderStrong: '#435b49', text: '#e8f2e5', textDim: '#9bb09a', hover: '#253328',
      selected: '#2f4a36', selectedStrong: '#3f6248', accent: '#86c98a',
      accentHover: '#a0d9a3', danger: '#f07f7f', card: '#1d2820', input: '#222f25',
      tableHeader: '#1b261e',
    },
  },
  {
    id: 'sunset',
    label: '暖阳橙',
    light: {
      bg: '#fffcf8', bgSubtle: '#fdf4ea', titlebar: '#faecdf', border: '#f0dcc8',
      borderStrong: '#dfc0a2', text: '#33261c', textDim: '#856b57', hover: '#fbeadb',
      selected: '#f8dcc1', selectedStrong: '#f3c99f', accent: '#d97706',
      accentHover: '#b85f04', danger: '#c0392b', card: '#ffffff', input: '#fffdfa',
      tableHeader: '#fbf0e5',
    },
    dark: {
      bg: '#1c1612', bgSubtle: '#251d17', titlebar: '#211812', border: '#3b2c21',
      borderStrong: '#553f2f', text: '#f5e9dd', textDim: '#bfa58f', hover: '#2f241b',
      selected: '#4a3320', selectedStrong: '#63452b', accent: '#f59e0b',
      accentHover: '#fbbf24', danger: '#ff7b6b', card: '#251d17', input: '#2b2119',
      tableHeader: '#221a14',
    },
  },
  {
    id: 'amoled',
    label: '纯黑 AMOLED',
    light: {
      bg: '#ffffff', bgSubtle: '#f5f5f5', titlebar: '#ededed', border: '#dcdcdc',
      borderStrong: '#bdbdbd', text: '#111111', textDim: '#5c5c5c', hover: '#eeeeee',
      selected: '#dbeafe', selectedStrong: '#bfdbfe', accent: '#0a84ff',
      accentHover: '#0070e0', danger: '#e5484d', card: '#ffffff', input: '#ffffff',
      tableHeader: '#f2f2f2',
    },
    dark: {
      bg: '#000000', bgSubtle: '#0b0b0d', titlebar: '#09090b', border: '#1f1f23',
      borderStrong: '#33333a', text: '#f5f5f7', textDim: '#9a9aa5', hover: '#17171b',
      selected: '#14263d', selectedStrong: '#1b3558', accent: '#4da3ff',
      accentHover: '#7cbcff', danger: '#ff5c5c', card: '#111114', input: '#151519',
      tableHeader: '#0e0e11',
    },
  },
  {
    id: 'graphite',
    label: '石墨灰',
    light: {
      bg: '#fafafa', bgSubtle: '#f3f3f4', titlebar: '#ececee', border: '#e0e0e3',
      borderStrong: '#c4c4ca', text: '#1e1e22', textDim: '#6b6b75', hover: '#ececef',
      selected: '#e2e2e8', selectedStrong: '#cfcfd8', accent: '#52525b',
      accentHover: '#3f3f46', danger: '#dc2626', card: '#ffffff', input: '#ffffff',
      tableHeader: '#f1f1f3',
    },
    dark: {
      bg: '#17171a', bgSubtle: '#1e1e22', titlebar: '#1b1b1f', border: '#2d2d33',
      borderStrong: '#44444d', text: '#ececf0', textDim: '#a1a1ab', hover: '#26262b',
      selected: '#34343d', selectedStrong: '#464652', accent: '#a1a1aa',
      accentHover: '#c4c4cc', danger: '#f87171', card: '#1e1e22', input: '#222227',
      tableHeader: '#1c1c20',
    },
  },
  {
    id: 'ocean',
    label: '海洋青',
    light: {
      bg: '#f8fcfd', bgSubtle: '#eef7f9', titlebar: '#e4f1f5', border: '#d2e5eb',
      borderStrong: '#aecdd7', text: '#16323b', textDim: '#5b7a84', hover: '#e3f3f7',
      selected: '#ccebf3', selectedStrong: '#aedfeb', accent: '#0e8aa8',
      accentHover: '#0b718b', danger: '#d64545', card: '#ffffff', input: '#ffffff',
      tableHeader: '#eaf5f8',
    },
    dark: {
      bg: '#0e191e', bgSubtle: '#13232a', titlebar: '#112027', border: '#1f3944',
      borderStrong: '#2f5566', text: '#e4f1f5', textDim: '#8fb0ba', hover: '#17303a',
      selected: '#1b4454', selectedStrong: '#245c70', accent: '#4cc4dd',
      accentHover: '#7bd6e9', danger: '#ff7b7b', card: '#13232a', input: '#162a32',
      tableHeader: '#102027',
    },
  },
  {
    id: 'violet',
    label: '紫罗兰',
    light: {
      bg: '#fbfaff', bgSubtle: '#f4f1fc', titlebar: '#ece7fa', border: '#e1d8f4',
      borderStrong: '#c9b9e9', text: '#2a2140', textDim: '#726594', hover: '#efeafb',
      selected: '#e4d9fb', selectedStrong: '#d2c1f6', accent: '#7c5cd6',
      accentHover: '#6846c2', danger: '#d14343', card: '#ffffff', input: '#ffffff',
      tableHeader: '#f2eefc',
    },
    dark: {
      bg: '#18141f', bgSubtle: '#211b2b', titlebar: '#1d1726', border: '#342a45',
      borderStrong: '#4f3f68', text: '#efe9fc', textDim: '#a99bc6', hover: '#2c2438',
      selected: '#40305c', selectedStrong: '#55417a', accent: '#b79bf5',
      accentHover: '#cdb8f8', danger: '#ff7b9c', card: '#211b2b', input: '#261f31',
      tableHeader: '#1b1624',
    },
  },
  {
    id: 'mocha',
    label: '咖啡棕',
    light: {
      bg: '#fdfaf7', bgSubtle: '#f6f0ea', titlebar: '#f0e7dd', border: '#e7d9cb',
      borderStrong: '#cfb8a2', text: '#32261b', textDim: '#806a58', hover: '#f3e9de',
      selected: '#eeddca', selectedStrong: '#e2c9ad', accent: '#9a6b43',
      accentHover: '#7f5531', danger: '#c0392b', card: '#ffffff', input: '#fffdfb',
      tableHeader: '#f5ede4',
    },
    dark: {
      bg: '#1a1511', bgSubtle: '#231c16', titlebar: '#1f1813', border: '#382c22',
      borderStrong: '#524033', text: '#f3e9de', textDim: '#bda994', hover: '#2e241b',
      selected: '#483424', selectedStrong: '#604631', accent: '#d6a16f',
      accentHover: '#e4b88e', danger: '#ff7b6b', card: '#231c16', input: '#292019',
      tableHeader: '#1e1712',
    },
  },
  {
    id: 'mint',
    label: '薄荷',
    light: {
      bg: '#f9fdfb', bgSubtle: '#eef9f4', titlebar: '#e3f4ec', border: '#d1e9df',
      borderStrong: '#acd4c4', text: '#15342a', textDim: '#52786a', hover: '#e2f4ec',
      selected: '#c9eee0', selectedStrong: '#a9e3ce', accent: '#0f9b78',
      accentHover: '#0a7f62', danger: '#d64545', card: '#ffffff', input: '#ffffff',
      tableHeader: '#e8f6f0',
    },
    dark: {
      bg: '#0d1916', bgSubtle: '#12231e', titlebar: '#10201b', border: '#1e3a32',
      borderStrong: '#2f574b', text: '#e1f4ed', textDim: '#89b0a3', hover: '#163029',
      selected: '#1b473b', selectedStrong: '#246050', accent: '#4fd1ad',
      accentHover: '#7de0c4', danger: '#ff7b7b', card: '#12231e', input: '#152a24',
      tableHeader: '#0f1f1a',
    },
  },
  {
    id: 'crimson',
    label: '绛红',
    light: {
      bg: '#fefafb', bgSubtle: '#fbf1f3', titlebar: '#f7e7eb', border: '#f0d7dd',
      borderStrong: '#dfb3bf', text: '#351d24', textDim: '#8a5d69', hover: '#fae8ec',
      selected: '#f6d6de', selectedStrong: '#eebbc9', accent: '#c43b5a',
      accentHover: '#a62d49', danger: '#b3261e', card: '#ffffff', input: '#ffffff',
      tableHeader: '#faeff2',
    },
    dark: {
      bg: '#1d1417', bgSubtle: '#291b20', titlebar: '#23171b', border: '#42282f',
      borderStrong: '#5e3b45', text: '#f9e8ed', textDim: '#c9a0ab', hover: '#342127',
      selected: '#512b36', selectedStrong: '#6b3948', accent: '#f07e9b',
      accentHover: '#f7a1b8', danger: '#ff6b6b', card: '#291b20', input: '#302026',
      tableHeader: '#25191d',
    },
  },
];

export const CUSTOM_THEME_ID = 'custom';

export function getThemePreset(id: string): ColorThemePreset {
  return COLOR_THEME_PRESETS.find((p) => p.id === id) || COLOR_THEME_PRESETS[0];
}

export function getThemePalette(id: string, dark: boolean): ThemePalette {
  const preset = getThemePreset(id);
  return dark ? preset.dark : preset.light;
}

export function isThemeId(id: unknown): id is string {
  return typeof id === 'string' && COLOR_THEME_PRESETS.some((p) => p.id === id);
}

export function isColorThemeValue(id: unknown): id is string {
  return id === CUSTOM_THEME_ID || isThemeId(id);
}

/** 预置配色固定使用预设强调色；自定义配色才使用用户选择的主题色 */
export function resolveAccent(colorTheme: string, accentColor: string, dark: boolean): string {
  if (colorTheme === CUSTOM_THEME_ID) {
    return /^#[0-9a-fA-F]{6}$/.test(accentColor)
      ? accentColor
      : getThemePalette('win11', dark).accent;
  }
  return getThemePalette(colorTheme, dark).accent;
}


export function resolveAccentHover(colorTheme: string, accentColor: string, dark: boolean): string {
  if (colorTheme === CUSTOM_THEME_ID) {
    return resolveAccent(colorTheme, accentColor, dark);
  }
  return getThemePalette(colorTheme, dark).accentHover;
}

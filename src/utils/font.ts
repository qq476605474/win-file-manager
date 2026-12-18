export type FontFamilyKey =
  | 'system'
  | 'pingfang'
  | 'heiti'
  | 'songti'
  | 'kaiti'
  | 'yahei'
  | 'mono';

export type FontSizeKey = 'small' | 'medium' | 'large' | 'xlarge';

export const FONT_FAMILY_OPTIONS: { label: string; value: FontFamilyKey }[] = [
  { label: '系统默认', value: 'system' },
  { label: '苹方（PingFang SC）', value: 'pingfang' },
  { label: '黑体（Heiti SC）', value: 'heiti' },
  { label: '宋体（Songti SC）', value: 'songti' },
  { label: '楷体（Kaiti SC）', value: 'kaiti' },
  { label: '微软雅黑（Microsoft YaHei）', value: 'yahei' },
  { label: '等宽（SF Mono / Menlo）', value: 'mono' },
];

export const FONT_SIZE_OPTIONS: { label: string; value: FontSizeKey }[] = [
  { label: '小（90%）', value: 'small' },
  { label: '标准（100%）', value: 'medium' },
  { label: '大（115%）', value: 'large' },
  { label: '特大（130%）', value: 'xlarge' },
];

export const FONT_SIZE_SCALE: Record<FontSizeKey, number> = {
  small: 0.9,
  medium: 1,
  large: 1.15,
  xlarge: 1.3,
};

const FONT_FAMILY_MAP: Record<FontFamilyKey, string> = {
  system:
    "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', 'Helvetica Neue', Arial, sans-serif",
  pingfang:
    "'PingFang SC', 'Hiragino Sans GB', -apple-system, BlinkMacSystemFont, 'Microsoft YaHei', sans-serif",
  heiti: "'Heiti SC', 'STHeiti', 'SimHei', -apple-system, 'PingFang SC', sans-serif",
  songti: "'Songti SC', 'STSong', 'SimSun', 'Noto Serif CJK SC', Georgia, serif",
  kaiti: "'Kaiti SC', 'STKaiti', 'KaiTi', 'FangSong', serif",
  yahei:
    "'Microsoft YaHei', 'PingFang SC', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
  mono: "'SF Mono', Menlo, Monaco, Consolas, 'PingFang SC', 'Microsoft YaHei', monospace",
};

export function getFontFamilyCss(key: string | undefined): string {
  return FONT_FAMILY_MAP[(key as FontFamilyKey) || 'system'] || FONT_FAMILY_MAP.system;
}

export function getFontScale(key: string | undefined): number {
  return FONT_SIZE_SCALE[(key as FontSizeKey) || 'medium'] || 1;
}

export function isFontFamilyKey(v: unknown): v is FontFamilyKey {
  return typeof v === 'string' && v in FONT_FAMILY_MAP;
}

export function isFontSizeKey(v: unknown): v is FontSizeKey {
  return typeof v === 'string' && v in FONT_SIZE_SCALE;
}
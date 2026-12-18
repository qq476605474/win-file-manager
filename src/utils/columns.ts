export const MIN_COLUMN_WIDTHS: Record<string, number> = {
  name: 160,
  modified: 110,
  parent: 140,
  type: 90,
  size: 80,
};

/**
 * 按可用宽度把各列宽度按比例分配，保证总和恰好等于可用宽度且不低于最小宽度，
 * 避免切换侧边栏或窗口缩放后出现横向滚动、列被挤出可视区。
 */
export function fitColumnWidths(
  desired: Record<string, number>,
  available: number
): Record<string, number> {
  const keys = Object.keys(desired);
  if (!keys.length) return {};
  const minOf = (k: string) => MIN_COLUMN_WIDTHS[k] ?? 60;
  const minSum = keys.reduce((s, k) => s + minOf(k), 0);
  const target = Math.max(Math.round(available), minSum);

  const out: Record<string, number> = {};
  const fixed = new Set<string>();
  let remaining = target;

  for (let iter = 0; iter < keys.length; iter++) {
    const free = keys.filter((k) => !fixed.has(k));
    if (!free.length) break;
    const weights = free.map((k) => Math.max(desired[k] || 0, minOf(k)));
    const sumW = weights.reduce((a, b) => a + b, 0) || 1;
    let clamped = false;
    free.forEach((k, i) => {
      const v = remaining * (weights[i] / sumW);
      if (v < minOf(k) - 0.0001) {
        out[k] = minOf(k);
        fixed.add(k);
        remaining -= minOf(k);
        clamped = true;
      }
    });
    if (!clamped) {
      free.forEach((k, i) => {
        out[k] = remaining * (weights[i] / sumW);
      });
      break;
    }
  }

  // 取整并把误差补给第一列（名称列）
  const rounded: Record<string, number> = {};
  let total = 0;
  for (const k of keys) {
    rounded[k] = Math.floor(out[k] ?? 0);
    total += rounded[k];
  }
  let diff = target - total;
  const order = ['name', ...keys.filter((k) => k !== 'name')];
  let i = 0;
  while (diff > 0) {
    rounded[order[i % order.length]] += 1;
    diff--;
    i++;
  }
  return rounded;
}
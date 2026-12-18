export interface SelectionInput {
  selected: string[];
  anchor: string | null;
  targetId: string;
  orderedIds: string[];
  mode: 'single' | 'toggle' | 'range';
}

export interface SelectionResult {
  selected: string[];
  anchor: string | null;
}

export function computeSelection(input: SelectionInput): SelectionResult {
  const { selected, anchor, targetId, orderedIds, mode } = input;
  if (mode === 'single') {
    return { selected: [targetId], anchor: targetId };
  }
  if (mode === 'toggle') {
    const set = new Set(selected);
    if (set.has(targetId)) set.delete(targetId);
    else set.add(targetId);
    return { selected: orderedIds.filter((id) => set.has(id)), anchor: targetId };
  }
  // range
  const startId = anchor ?? targetId;
  const a = orderedIds.indexOf(startId);
  const b = orderedIds.indexOf(targetId);
  if (a < 0 || b < 0) return { selected: [targetId], anchor: targetId };
  const [lo, hi] = a <= b ? [a, b] : [b, a];
  const range = orderedIds.slice(lo, hi + 1);
  return { selected: range, anchor: startId };
}

export function moveFocus(
  orderedIds: string[],
  focused: string | null,
  delta: number
): string | null {
  if (orderedIds.length === 0) return null;
  if (!focused) return orderedIds[0];
  const idx = orderedIds.indexOf(focused);
  if (idx < 0) return orderedIds[0];
  const next = Math.max(0, Math.min(orderedIds.length - 1, idx + delta));
  return orderedIds[next];
}

export function selectRangeBetween(
  orderedIds: string[],
  anchor: string | null,
  target: string | null
): string[] {
  if (!target) return [];
  const startId = anchor ?? target;
  const a = orderedIds.indexOf(startId);
  const b = orderedIds.indexOf(target);
  if (a < 0 || b < 0) return target ? [target] : [];
  const [lo, hi] = a <= b ? [a, b] : [b, a];
  return orderedIds.slice(lo, hi + 1);
}
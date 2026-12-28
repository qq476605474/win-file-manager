// 文本行级差异与合并工具，供文本对比弹窗使用。
// 对比算法使用 Myers 最短编辑脚本，并对超大差异做安全回退。

export type TextEol = '\n' | '\r\n';
export interface TextMeta {
  eol: TextEol;
  trailingNewline: boolean;
}
export interface ParsedText {
  lines: string[];
  meta: TextMeta;
}

export type DiffRowType = 'equal' | 'replace' | 'delete' | 'insert';
export interface DiffRow {
  type: DiffRowType;
  leftLine: string | null;
  rightLine: string | null;
  leftNo: number | null;
  rightNo: number | null;
  leftChanged: boolean;
  rightChanged: boolean;
}
export interface DiffBlock {
  startRow: number;
  endRow: number;
  leftStart: number;
  leftEnd: number;
  rightStart: number;
  rightEnd: number;
}
export interface DiffOptions {
  ignoreTrailingWhitespace?: boolean;
  ignoreCase?: boolean;
}
export interface DiffResult {
  rows: DiffRow[];
  blocks: DiffBlock[];
  leftCount: number;
  rightCount: number;
  /** 左侧发生变化的行数 */
  changedLeft: number;
  /** 右侧发生变化的行数 */
  changedRight: number;
  identical: boolean;
}

export interface InlineSegment {
  text: string;
  hl: boolean;
}

interface EditOp {
  t: 'equal' | 'delete' | 'insert';
  a?: number;
  b?: number;
}

/** 最大编辑距离；超过后改用简单配对，避免超大差异占用过多内存与时间 */
const MAX_EDIT_DISTANCE = 1500;

export function parseTextContent(text: string): ParsedText {
  const eol: TextEol = text.includes('\r\n') ? '\r\n' : '\n';
  if (text.length === 0) {
    return { lines: [], meta: { eol, trailingNewline: false } };
  }
  const trailingNewline = /(?:\r\n|\n|\r)$/.test(text);
  const normalized = text.replace(/\r\n/g, '\n').replace(/\r/g, '\n');
  let lines = normalized.split('\n');
  if (trailingNewline) lines = lines.slice(0, -1);
  return { lines, meta: { eol, trailingNewline } };
}

export function serializeLines(lines: string[], meta: TextMeta): string {
  if (lines.length === 0) return '';
  return lines.join(meta.eol) + (meta.trailingNewline ? meta.eol : '');
}

function lineKey(line: string, opts: DiffOptions): string {
  let s = line;
  if (opts.ignoreTrailingWhitespace) s = s.replace(/\s+$/, '');
  if (opts.ignoreCase) s = s.toLowerCase();
  return s;
}

function fallbackOps(a: string[], b: string[]): EditOp[] {
  const out: EditOp[] = [];
  const common = Math.min(a.length, b.length);
  for (let i = 0; i < common; i++) {
    out.push({ t: 'delete', a: i });
    out.push({ t: 'insert', b: i });
  }
  for (let i = common; i < a.length; i++) out.push({ t: 'delete', a: i });
  for (let i = common; i < b.length; i++) out.push({ t: 'insert', b: i });
  return out;
}

function myersOps(a: string[], b: string[]): EditOp[] {
  const n = a.length;
  const m = b.length;
  if (n === 0) return b.map((_, i) => ({ t: 'insert' as const, b: i }));
  if (m === 0) return a.map((_, i) => ({ t: 'delete' as const, a: i }));

  // 先剥掉公共前后缀，绝大多数文件只改动少量行
  let prefix = 0;
  while (prefix < n && prefix < m && a[prefix] === b[prefix]) prefix++;
  let suffix = 0;
  while (
    suffix < n - prefix &&
    suffix < m - prefix &&
    a[n - 1 - suffix] === b[m - 1 - suffix]
  ) {
    suffix++;
  }

  const ops: EditOp[] = [];
  for (let i = 0; i < prefix; i++) ops.push({ t: 'equal', a: i, b: i });

  const an = n - prefix - suffix;
  const am = m - prefix - suffix;
  if (an === 0 && am === 0) {
    for (let i = 0; i < suffix; i++) {
      ops.push({ t: 'equal', a: n - suffix + i, b: m - suffix + i });
    }
    return ops;
  }
  if (an === 0) {
    for (let i = 0; i < am; i++) ops.push({ t: 'insert', b: prefix + i });
    for (let i = 0; i < suffix; i++) {
      ops.push({ t: 'equal', a: n - suffix + i, b: m - suffix + i });
    }
    return ops;
  }
  if (am === 0) {
    for (let i = 0; i < an; i++) ops.push({ t: 'delete', a: prefix + i });
    for (let i = 0; i < suffix; i++) {
      ops.push({ t: 'equal', a: n - suffix + i, b: m - suffix + i });
    }
    return ops;
  }

  const subA = a.slice(prefix, prefix + an);
  const subB = b.slice(prefix, prefix + am);
  const max = an + am;
  const offset = max;
  const v = new Int32Array(2 * max + 1);
  // trace[d] 保存完成第 d 轮后的有效 k 区间 [-(d), d] 的 v 快照
  const trace: Int32Array[] = [];
  let finalD = -1;

  for (let d = 0; d <= max; d++) {
    for (let k = -d; k <= d; k += 2) {
      let x: number;
      if (k === -d || (k !== d && v[offset + k - 1] < v[offset + k + 1])) {
        x = v[offset + k + 1];
      } else {
        x = v[offset + k - 1] + 1;
      }
      let y = x - k;
      while (x < an && y < am && subA[x] === subB[y]) {
        x++;
        y++;
      }
      v[offset + k] = x;
      if (x >= an && y >= am) {
        finalD = d;
        break;
      }
    }
    if (finalD >= 0) break;
    if (d >= MAX_EDIT_DISTANCE) {
      finalD = -1;
      break;
    }
    const snap = new Int32Array(2 * d + 1);
    for (let k = -d; k <= d; k += 2) snap[k + d] = v[offset + k];
    trace.push(snap);
  }

  if (finalD < 0) {
    const mid = fallbackOps(subA, subB);
    for (const op of mid) {
      if (op.t === 'equal') {
        // fallbackOps 不会产生 equal
        ops.push(op);
      } else if (op.t === 'delete') {
        ops.push({ t: 'delete', a: prefix + (op.a as number) });
      } else {
        ops.push({ t: 'insert', b: prefix + (op.b as number) });
      }
    }
  } else {
    const subOps: EditOp[] = [];
    let x = an;
    let y = am;
    for (let dd = finalD; dd >= 1; dd--) {
      const snap = trace[dd - 1];
      const prevD = dd - 1;
      const get = (k: number) => snap[k + prevD];
      const k = x - y;
      let prevK: number;
      if (k === -dd || (k !== dd && get(k - 1) < get(k + 1))) {
        prevK = k + 1;
      } else {
        prevK = k - 1;
      }
      const prevX = get(prevK);
      const prevY = prevX - prevK;
      while (x > prevX && y > prevY) {
        x--;
        y--;
        subOps.push({ t: 'equal', a: x, b: y });
      }
      if (x === prevX) {
        y--;
        subOps.push({ t: 'insert', b: y });
      } else {
        x--;
        subOps.push({ t: 'delete', a: x });
      }
    }
    while (x > 0 && y > 0) {
      x--;
      y--;
      subOps.push({ t: 'equal', a: x, b: y });
    }
    while (x > 0) {
      x--;
      subOps.push({ t: 'delete', a: x });
    }
    while (y > 0) {
      y--;
      subOps.push({ t: 'insert', b: y });
    }
    subOps.reverse();
    for (const op of subOps) {
      if (op.t === 'equal') {
        ops.push({ t: 'equal', a: prefix + (op.a as number), b: prefix + (op.b as number) });
      } else if (op.t === 'delete') {
        ops.push({ t: 'delete', a: prefix + (op.a as number) });
      } else {
        ops.push({ t: 'insert', b: prefix + (op.b as number) });
      }
    }
  }

  for (let i = 0; i < suffix; i++) {
    ops.push({ t: 'equal', a: n - suffix + i, b: m - suffix + i });
  }
  return ops;
}

export function diffLines(
  left: string[],
  right: string[],
  options: DiffOptions = {}
): DiffResult {
  const aKeys = left.map((l) => lineKey(l, options));
  const bKeys = right.map((l) => lineKey(l, options));
  const ops = myersOps(aKeys, bKeys);

  const rows: DiffRow[] = [];
  let i = 0;
  while (i < ops.length) {
    const op = ops[i];
    if (op.t === 'equal') {
      const a = op.a as number;
      const b = op.b as number;
      rows.push({
        type: 'equal',
        leftLine: left[a],
        rightLine: right[b],
        leftNo: a + 1,
        rightNo: b + 1,
        leftChanged: false,
        rightChanged: false,
      });
      i++;
      continue;
    }
    const dels: number[] = [];
    const ins: number[] = [];
    while (i < ops.length && ops[i].t !== 'equal') {
      if (ops[i].t === 'delete') dels.push(ops[i].a as number);
      else ins.push(ops[i].b as number);
      i++;
    }
    const pairs = Math.min(dels.length, ins.length);
    for (let p = 0; p < pairs; p++) {
      const l = dels[p];
      const r = ins[p];
      rows.push({
        type: 'replace',
        leftLine: left[l],
        rightLine: right[r],
        leftNo: l + 1,
        rightNo: r + 1,
        leftChanged: true,
        rightChanged: true,
      });
    }
    for (let p = pairs; p < dels.length; p++) {
      const l = dels[p];
      rows.push({
        type: 'delete',
        leftLine: left[l],
        rightLine: null,
        leftNo: l + 1,
        rightNo: null,
        leftChanged: true,
        rightChanged: false,
      });
    }
    for (let p = pairs; p < ins.length; p++) {
      const r = ins[p];
      rows.push({
        type: 'insert',
        leftLine: null,
        rightLine: right[r],
        leftNo: null,
        rightNo: r + 1,
        leftChanged: false,
        rightChanged: true,
      });
    }
  }

  const blocks: DiffBlock[] = [];
  let leftCount = 0;
  let rightCount = 0;
  let rIdx = 0;
  while (rIdx < rows.length) {
    const row = rows[rIdx];
    if (row.type === 'equal') {
      if (row.leftLine !== null) leftCount++;
      if (row.rightLine !== null) rightCount++;
      rIdx++;
      continue;
    }
    const startRow = rIdx;
    const leftStart = leftCount;
    const rightStart = rightCount;
    while (rIdx < rows.length && rows[rIdx].type !== 'equal') {
      if (rows[rIdx].leftLine !== null) leftCount++;
      if (rows[rIdx].rightLine !== null) rightCount++;
      rIdx++;
    }
    blocks.push({
      startRow,
      endRow: rIdx,
      leftStart,
      leftEnd: leftCount,
      rightStart,
      rightEnd: rightCount,
    });
  }

  let changedLeft = 0;
  let changedRight = 0;
  for (const row of rows) {
    if (row.leftChanged) changedLeft++;
    if (row.rightChanged) changedRight++;
  }

  return {
    rows,
    blocks,
    leftCount: left.length,
    rightCount: right.length,
    changedLeft,
    changedRight,
    identical: blocks.length === 0,
  };
}

export function mergeBlock(
  left: string[],
  right: string[],
  block: DiffBlock,
  direction: 'toRight' | 'toLeft'
): { left: string[]; right: string[] } {
  const l = left.slice();
  const r = right.slice();
  if (direction === 'toRight') {
    const src = l.slice(block.leftStart, block.leftEnd);
    r.splice(block.rightStart, block.rightEnd - block.rightStart, ...src);
  } else {
    const src = r.slice(block.rightStart, block.rightEnd);
    l.splice(block.leftStart, block.leftEnd - block.leftStart, ...src);
  }
  return { left: l, right: r };
}

/** 为成对的替换行计算字符级差异片段（公共前后缀之外高亮） */
export function inlineDiffSegments(
  a: string,
  b: string
): { left: InlineSegment[]; right: InlineSegment[] } {
  if (a === b) {
    return {
      left: a ? [{ text: a, hl: false }] : [],
      right: b ? [{ text: b, hl: false }] : [],
    };
  }
  let p = 0;
  const maxP = Math.min(a.length, b.length);
  while (p < maxP && a.charCodeAt(p) === b.charCodeAt(p)) p++;
  let s = 0;
  const maxS = Math.min(a.length - p, b.length - p);
  while (
    s < maxS &&
    a.charCodeAt(a.length - 1 - s) === b.charCodeAt(b.length - 1 - s)
  ) {
    s++;
  }

  const build = (line: string): InlineSegment[] => {
    const segs: InlineSegment[] = [];
    if (p > 0) segs.push({ text: line.slice(0, p), hl: false });
    const mid = line.slice(p, line.length - s);
    if (mid) segs.push({ text: mid, hl: true });
    if (s > 0) segs.push({ text: line.slice(line.length - s), hl: false });
    return segs;
  };
  return { left: build(a), right: build(b) };
}

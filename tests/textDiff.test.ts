import { describe, expect, it } from 'vitest';
import {
  diffLines,
  inlineDiffSegments,
  mergeBlock,
  parseTextContent,
  serializeLines,
  type DiffRow,
} from '../src/utils/textDiff';

function reconstruct(rows: DiffRow[]) {
  const left: string[] = [];
  const right: string[] = [];
  for (const r of rows) {
    if (r.leftLine !== null) left.push(r.leftLine);
    if (r.rightLine !== null) right.push(r.rightLine);
  }
  return { left, right };
}

describe('textDiff', () => {
  it('parses and serializes line endings', () => {
    const p1 = parseTextContent('a\nb\n');
    expect(p1.lines).toEqual(['a', 'b']);
    expect(p1.meta).toEqual({ eol: '\n', trailingNewline: true });
    expect(serializeLines(p1.lines, p1.meta)).toBe('a\nb\n');

    const p2 = parseTextContent('a\r\nb');
    expect(p2.lines).toEqual(['a', 'b']);
    expect(p2.meta).toEqual({ eol: '\r\n', trailingNewline: false });
    expect(serializeLines(p2.lines, p2.meta)).toBe('a\r\nb');

    const p3 = parseTextContent('');
    expect(p3.lines).toEqual([]);
    expect(serializeLines(p3.lines, p3.meta)).toBe('');

    const p4 = parseTextContent('\n');
    expect(p4.lines).toEqual(['']);
    expect(serializeLines(p4.lines, p4.meta)).toBe('\n');
  });

  it('detects equal, replace, delete, insert rows', () => {
    const res = diffLines(
      ['same', 'old1', 'old2', 'leftonly'],
      ['same', 'new1', 'new2', 'rightonly']
    );
    expect(res.identical).toBe(false);
    expect(res.rows.map((r) => r.type)).toEqual([
      'equal',
      'replace',
      'replace',
      'replace',
    ]);
    const rec = reconstruct(res.rows);
    expect(rec.left).toEqual(['same', 'old1', 'old2', 'leftonly']);
    expect(rec.right).toEqual(['same', 'new1', 'new2', 'rightonly']);
    expect(res.blocks).toHaveLength(1);
    expect(res.blocks[0]).toMatchObject({
      startRow: 1,
      endRow: 4,
      leftStart: 1,
      leftEnd: 4,
      rightStart: 1,
      rightEnd: 4,
    });
  });

  it('handles pure insert/delete', () => {
    const del = diffLines(['a', 'b', 'c'], ['a', 'c']);
    expect(del.rows.map((r) => r.type)).toEqual(['equal', 'delete', 'equal']);
    expect(reconstruct(del.rows).left).toEqual(['a', 'b', 'c']);
    expect(reconstruct(del.rows).right).toEqual(['a', 'c']);

    const ins = diffLines(['a', 'c'], ['a', 'b', 'c']);
    expect(ins.rows.map((r) => r.type)).toEqual(['equal', 'insert', 'equal']);
    expect(reconstruct(ins.rows).left).toEqual(['a', 'c']);
    expect(reconstruct(ins.rows).right).toEqual(['a', 'b', 'c']);
  });

  it('reconstructs sequences for many patterns', () => {
    const cases: [string[], string[]][] = [
      [[], []],
      [[], ['x', 'y']],
      [['x', 'y'], []],
      [['a', 'b', 'c'], ['a', 'b', 'c']],
      [['a', 'b', 'c'], ['c', 'b', 'a']],
      [['1', '2', '3', '4', '5'], ['2', '4', '6']],
      [['line1', 'line2', 'line3', 'line4', 'line5'], ['line0', 'line1', 'line3', 'line3b', 'line5', 'line6']],
      [['x'], ['y']],
      [['a', 'x', 'b'], ['a', 'y', 'z', 'b']],
    ];
    for (const [l, r] of cases) {
      const res = diffLines(l, r);
      const rec = reconstruct(res.rows);
      expect(rec.left).toEqual(l);
      expect(rec.right).toEqual(r);
      // 行号连续
      let ln = 0;
      let rn = 0;
      for (const row of res.rows) {
        if (row.leftLine !== null) expect(row.leftNo).toBe(++ln);
        if (row.rightLine !== null) expect(row.rightNo).toBe(++rn);
      }
      // 块索引正确
      for (const b of res.blocks) {
        expect(b.startRow).toBeLessThan(b.endRow);
        expect(b.leftStart).toBeLessThanOrEqual(b.leftEnd);
        expect(b.rightStart).toBeLessThanOrEqual(b.rightEnd);
        expect(b.leftEnd - b.leftStart + (b.rightEnd - b.rightStart)).toBeGreaterThan(0);
        expect(b.leftEnd).toBeLessThanOrEqual(l.length);
        expect(b.rightEnd).toBeLessThanOrEqual(r.length);
      }
    }
  });

  it('random sequences always reconstruct', () => {
    let seed = 42;
    const rnd = () => {
      seed = (seed * 1103515245 + 12345) & 0x7fffffff;
      return seed;
    };
    const symbols = ['a', 'b', 'c', 'd', 'e', 'f'];
    for (let t = 0; t < 120; t++) {
      const n = rnd() % 30;
      const m = rnd() % 30;
      const l = Array.from({ length: n }, () => symbols[rnd() % symbols.length]);
      const r = Array.from({ length: m }, () => symbols[rnd() % symbols.length]);
      const res = diffLines(l, r);
      const rec = reconstruct(res.rows);
      expect(rec.left).toEqual(l);
      expect(rec.right).toEqual(r);
      // 最少修改数校验：equal 行数应达到 LCS 长度
      const dp = Array.from({ length: n + 1 }, () => new Array<number>(m + 1).fill(0));
      for (let i = 1; i <= n; i++) {
        for (let j = 1; j <= m; j++) {
          dp[i][j] =
            l[i - 1] === r[j - 1]
              ? dp[i - 1][j - 1] + 1
              : Math.max(dp[i - 1][j], dp[i][j - 1]);
        }
      }
      const equalRows = res.rows.filter((x) => x.type === 'equal').length;
      expect(equalRows).toBe(dp[n][m]);
    }
  });

  it('falls back safely when edit distance is huge', () => {
    const left = Array.from({ length: 1600 }, (_, i) => `L${i}`);
    const right = Array.from({ length: 1600 }, (_, i) => `R${i}`);
    const res = diffLines(left, right);
    const rec = reconstruct(res.rows);
    expect(rec.left).toEqual(left);
    expect(rec.right).toEqual(right);
    expect(res.blocks).toHaveLength(1);
  });

  it('ignore options change comparison key', () => {
    const res = diffLines(['a  ', 'B'], ['a', 'b'], {
      ignoreTrailingWhitespace: true,
      ignoreCase: true,
    });
    expect(res.identical).toBe(true);
  });

  it('merges blocks in both directions and all-at-once', () => {
    const left = ['same', 'L1', 'L2', 'tail'];
    const right = ['same', 'R1', 'tail', 'extra'];
    const res = diffLines(left, right);
    expect(res.blocks).toHaveLength(2);
    // 左侧合并到右侧（逐块）
    let l = left.slice();
    let r = right.slice();
    let cur = diffLines(l, r);
    let merged = mergeBlock(l, r, cur.blocks[0], 'toRight');
    l = merged.left;
    r = merged.right;
    expect(r).toEqual(['same', 'L1', 'L2', 'tail', 'extra']);
    cur = diffLines(l, r);
    merged = mergeBlock(l, r, cur.blocks[cur.blocks.length - 1], 'toRight');
    l = merged.left;
    r = merged.right;
    expect(l).toEqual(r);
    expect(diffLines(l, r).identical).toBe(true);

    // 右侧合并到左侧（逐块）
    l = left.slice();
    r = right.slice();
    cur = diffLines(l, r);
    merged = mergeBlock(l, r, cur.blocks[0], 'toLeft');
    l = merged.left;
    r = merged.right;
    expect(l).toEqual(['same', 'R1', 'tail']);
    cur = diffLines(l, r);
    merged = mergeBlock(l, r, cur.blocks[0], 'toLeft');
    l = merged.left;
    r = merged.right;
    expect(l).toEqual(r);
  });

  it('inline diff highlights middle difference', () => {
    const seg = inlineDiffSegments('hello world', 'hello brave world');
    expect(seg.left.map((s) => s.text).join('')).toBe('hello world');
    expect(seg.right.map((s) => s.text).join('')).toBe('hello brave world');
    // 左侧内容全部是公共前后缀，无额外高亮；右侧高亮插入部分
    expect(seg.left.some((s) => s.hl)).toBe(false);
    expect(seg.right.find((s) => s.hl)?.text).toBe('brave ');
  });
});

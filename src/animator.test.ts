import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import script from '../protocol/fixtures/script.json';
import playing from '../protocol/fixtures/snapshot-playing.json';
import type { Board, MoveScript, Snapshot, Step } from './api';
import { playScript, type ScoreStep } from './animator';
import { mountBoard, renderBoard, unmountBoard } from './board';
import { EASE_REVEAL, EASE_STEALTH, type MotionMode } from './motion';
import { animatedProperties, easingsUsed, stubAnimate } from './test-support/waapi';

const fixture = script as unknown as MoveScript;
const playingBoard = (playing as unknown as Snapshot).board;

let stub: ReturnType<typeof stubAnimate>;

beforeEach(() => {
  mountBoard(document.body);
  stub = stubAnimate();
});

afterEach(() => {
  unmountBoard();
  stub.restore();
});

function stonesHtml(): string {
  return document.querySelector('.jt-stones')?.innerHTML ?? '';
}

describe('playScript fixture playback', () => {
  for (const motion of ['full', 'reduced'] as MotionMode[]) {
    it(`plays every step kind and lands on the snapshot (${motion})`, async () => {
      renderBoard(playingBoard);
      const kinds = new Set<string>();
      await playScript(fixture, { motion, onStep: (s) => kinds.add(s.kind) });
      expect(kinds.size).toBe(11);
      const html = stonesHtml();
      renderBoard(fixture.snapshot.board);
      expect(stonesHtml()).toBe(html);
      for (const easing of easingsUsed(stub.calls)) expect([EASE_STEALTH, EASE_REVEAL]).toContain(easing);
      const props = animatedProperties(stub.calls);
      if (motion === 'reduced') {
        expect(props).not.toContain('translate');
        expect(props).not.toContain('transform');
      } else {
        expect(props).toContain('translate');
      }
    });
  }
});

describe('playScript details', () => {
  it('reports score steps in order', async () => {
    renderBoard(playingBoard);
    const takes: number[] = [];
    await playScript(fixture, { motion: 'full', onScore: (s: ScoreStep) => takes.push(s.take) });
    expect(takes).toEqual([4200, 4400]);
  });

  it('travels a swap from the old offset to zero', async () => {
    renderBoard(playingBoard);
    const rows = playingBoard.rows.map((r) => [...r]);
    const first = rows[0]!;
    [first[0], first[1]] = [first[1]!, first[0]!];
    const swapped: Board = { rows };
    const one: MoveScript = {
      lead: [{ kind: 'swap', a: { col: 0, row: 0 }, b: { col: 1, row: 0 } }],
      waves: [],
      tail: [],
      snapshot: { ...(playing as unknown as Snapshot), board: swapped },
    };
    await playScript(one, { motion: 'full' });
    const frames = stub.calls
      .map((c) => c.keyframes)
      .filter((k): k is Keyframe[] => Array.isArray(k))
      .filter((k) => k.some((f) => 'translate' in f));
    expect(frames.length).toBe(2);
    const starts = frames.map((k) => k[0]!.translate).sort();
    expect(starts).toEqual(['-100% 0%', '100% 0%']);
    for (const k of frames) expect(k[k.length - 1]!.translate).toBe('0 0');
  });

  it('tolerates steps naming empty cells and leaves no flares', async () => {
    renderBoard({ rows: playingBoard.rows.map((r) => r.map(() => null)) });
    const c = (col: number, row: number) => ({ col, row });
    const steps: Step[] = [
      { kind: 'swap', a: c(0, 0), b: c(1, 0) },
      { kind: 'clear', cause: 'unlock', cells: [c(2, 2), c(3, 3)] },
      { kind: 'detonate', cell: c(7, 7) },
      { kind: 'unlock', cell: c(4, 4), color: 'ruby' },
      { kind: 'create', cell: c(5, 5), special: { kind: 'masterKey' } },
      { kind: 'fall', moves: [{ from: c(6, 6), to: c(6, 7) }] },
      { kind: 'spawn', cells: [c(1, 1)], colors: ['topaz'] },
    ];
    for (const motion of ['full', 'reduced'] as MotionMode[]) {
      const s: MoveScript = { lead: steps, waves: [], tail: [], snapshot: fixture.snapshot };
      await expect(playScript(s, { motion })).resolves.toBeUndefined();
      expect(document.querySelectorAll('.jt-overlay .jt-flare').length).toBe(0);
    }
  });
});

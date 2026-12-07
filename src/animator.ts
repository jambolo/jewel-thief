import type { Cell, Color, MoveScript, Step } from './api';
import { createStone, flare, moveStone, removeStone, renderBoard, stoneAt } from './board';
import { DURATION, EASE_REVEAL, EASE_STEALTH, play, type MotionMode } from './motion';

export type ScoreStep = Extract<Step, { kind: 'score' }>;
export type PlayOptions = { motion: MotionMode; onStep?: (step: Step) => void; onScore?: (step: ScoreStep) => void };

const FALLBACK_GLOW = 'rgb(236 232 225 / 0.3)';
const UNLOCK_STAGGER = 40;

function glow(color?: Color): string {
  if (!color) return FALLBACK_GLOW;
  const value = getComputedStyle(document.documentElement)
    .getPropertyValue('--jt-glow-' + color)
    .trim();
  return value || FALLBACK_GLOW;
}

function flareFilter(color?: Color): string {
  return `brightness(1.6) drop-shadow(0 0 8px ${glow(color)})`;
}

function present(els: (HTMLElement | null)[]): HTMLElement[] {
  return els.filter((el): el is HTMLElement => el !== null);
}

// FLIP travel: the element already has its new position; slide the translate offset back to zero.
function travel(el: HTMLElement, from: Cell, to: Cell): Promise<void> {
  const offset = `${(from.col - to.col) * 100}% ${(from.row - to.row) * 100}%`;
  return play(el, [{ translate: offset }, { translate: '0 0' }], { duration: DURATION.base, easing: EASE_STEALTH });
}

async function playSwap(a: Cell, b: Cell, motion: MotionMode): Promise<void> {
  const elA = stoneAt(a);
  const elB = stoneAt(b);
  if (elA) moveStone(elA, b);
  if (elB) moveStone(elB, a);
  if (motion === 'reduced') return;
  const runs: Promise<void>[] = [];
  if (elA) runs.push(travel(elA, a, b));
  if (elB) runs.push(travel(elB, b, a));
  await Promise.all(runs);
}

async function playClear(cells: Cell[], cause: string, motion: MotionMode): Promise<void> {
  const runs = cells.map(async (cell) => {
    const el = stoneAt(cell);
    if (!el) return;
    if (motion === 'reduced') {
      await play(el, [{ opacity: 1 }, { opacity: 0 }], { duration: DURATION.quick, fill: 'both' });
    } else {
      const filter = flareFilter();
      await play(
        el,
        [
          { opacity: 1, filter: 'none' },
          { opacity: 1, filter, offset: 0.4 },
          { opacity: 0, filter },
        ],
        {
          duration: DURATION.base,
          delay: cause === 'unlock' ? cell.row * UNLOCK_STAGGER : 0,
          fill: 'both',
        },
      );
    }
    removeStone(el);
  });
  await Promise.all(runs);
}

async function playDetonate(cell: Cell, motion: MotionMode): Promise<void> {
  const cells: Cell[] = [];
  for (let row = Math.max(0, cell.row - 1); row <= Math.min(7, cell.row + 1); row++) {
    for (let col = Math.max(0, cell.col - 1); col <= Math.min(7, cell.col + 1); col++) cells.push({ col, row });
  }
  const els = flare(cells);
  try {
    if (motion === 'reduced') {
      await Promise.all(els.map((el) => play(el, [{ opacity: 0 }, { opacity: 1 }, { opacity: 0 }], { duration: DURATION.quick })));
    } else {
      const filter = 'brightness(1.8)';
      await Promise.all(
        els.map((el) =>
          play(
            el,
            [
              { opacity: 0, filter: 'none' },
              { opacity: 1, filter, offset: 0.4 },
              { opacity: 0, filter: 'none' },
            ],
            {
              duration: DURATION.slow,
              easing: EASE_REVEAL,
            },
          ),
        ),
      );
    }
  } finally {
    for (const el of els) el.remove();
  }
}

async function playUnlock(cell: Cell, color: Color, motion: MotionMode): Promise<void> {
  const el = stoneAt(cell);
  if (!el) return;
  if (motion === 'reduced') {
    await play(el, [{ opacity: 1 }, { opacity: 0.5 }, { opacity: 1 }], { duration: DURATION.quick });
    return;
  }
  const filter = flareFilter(color);
  await play(el, [{ filter: 'none' }, { filter, offset: 0.4 }, { filter: 'none' }], { duration: DURATION.base });
}

async function playCreate(cell: Cell, special: Extract<Step, { kind: 'create' }>['special']): Promise<void> {
  const old = stoneAt(cell);
  const el = createStone(special, cell);
  const runs = [play(el, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.base, fill: 'both' })];
  if (old) runs.push(play(old, [{ opacity: 1 }, { opacity: 0 }], { duration: DURATION.base, fill: 'both' }));
  await Promise.all(runs);
  if (old) removeStone(old);
}

async function playFall(moves: { from: Cell; to: Cell }[], motion: MotionMode): Promise<void> {
  const movers = moves.map((m) => stoneAt(m.from));
  const moverSet = new Set(present(movers));
  for (const m of moves) {
    const occupant = stoneAt(m.to);
    if (occupant && !moverSet.has(occupant)) removeStone(occupant);
  }
  moves.forEach((m, i) => {
    const el = movers[i];
    if (el) moveStone(el, m.to);
  });
  if (motion === 'reduced') return;
  await Promise.all(
    moves.flatMap((m, i) => {
      const el = movers[i];
      return el ? [travel(el, m.from, m.to)] : [];
    }),
  );
}

async function playSpawn(cells: Cell[], colors: Color[], motion: MotionMode): Promise<void> {
  const runs: Promise<void>[] = [];
  cells.forEach((cell, i) => {
    const existing = stoneAt(cell);
    if (existing) removeStone(existing);
    const color = colors[i];
    if (!color) return;
    const el = createStone({ color, kind: 'plain' }, cell);
    if (motion === 'reduced') {
      runs.push(play(el, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.quick, fill: 'both' }));
    } else {
      const start = `0 -${(cell.row + 1) * 100}%`;
      runs.push(
        play(
          el,
          [
            { translate: start, opacity: 0 },
            { translate: '0 0', opacity: 1 },
          ],
          {
            duration: DURATION.base,
            fill: 'both',
          },
        ),
      );
    }
  });
  await Promise.all(runs);
}

async function playStep(step: Step, opts: PlayOptions): Promise<void> {
  switch (step.kind) {
    case 'swap':
    case 'revert':
      return playSwap(step.a, step.b, opts.motion);
    case 'clear':
      return playClear(step.cells, step.cause, opts.motion);
    case 'detonate':
      return playDetonate(step.cell, opts.motion);
    case 'unlock':
      return playUnlock(step.cell, step.color, opts.motion);
    case 'create':
      return playCreate(step.cell, step.special);
    case 'fall':
      return playFall(step.moves, opts.motion);
    case 'spawn':
      return playSpawn(step.cells, step.colors, opts.motion);
    case 'score':
      opts.onScore?.(step);
      return;
    default:
      return;
  }
}

export async function playScript(script: MoveScript, opts: PlayOptions): Promise<void> {
  const steps: Step[] = [...script.lead, ...script.waves.flatMap((w) => w.steps), ...script.tail];
  for (const step of steps) {
    opts.onStep?.(step);
    await playStep(step, opts);
  }
  renderBoard(script.snapshot.board);
}

import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Snapshot, SwapResult } from './api';
import { launch, requestSwap, settled, shutdown } from './app';
import narration from './content/narration.json';
import { clickAction, toBoard } from './test-support/flow';
import { fixtureFor, installIpc, resetIpc } from './test-support/ipc';

const root = document.createElement('div');
document.body.append(root);

afterEach(() => {
  shutdown();
  resetIpc();
  root.replaceChildren();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

function noBang(): void {
  expect(root.textContent).not.toContain('!');
}

function screen(name: string): HTMLElement | null {
  return root.querySelector<HTMLElement>(`section[data-screen="${name}"]`);
}

function playingSwap(chain4: boolean): () => unknown {
  return () => {
    const r = fixtureFor('swap') as SwapResult;
    r.script.snapshot = fixtureFor('new_game') as Snapshot;
    r.highScoreRank = null;
    if (chain4) for (const w of r.script.waves) for (const s of w.steps) if (s.kind === 'score') s.chain = 4;
    return r;
  };
}

async function toNoWayIn() {
  const calls = installIpc();
  await launch(root);
  await toBoard(root);
  await requestSwap({ col: 2, row: 3 }, { col: 3, row: 3 });
  await settled();
  return calls;
}

describe('end of run flow', () => {
  it('swap to game over shows No way in after flushing play time', async () => {
    vi.useFakeTimers();
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    await vi.advanceTimersByTimeAsync(4500);
    await requestSwap({ col: 2, row: 3 }, { col: 3, row: 3 });
    await vi.advanceTimersByTimeAsync(0);
    await settled();
    const rec = calls.map((c) => c.cmd).lastIndexOf('record_play_time');
    const snap = calls.map((c) => c.cmd).lastIndexOf('snapshot');
    expect(calls[rec]!.args).toEqual({ seconds: 4 });
    expect(rec).toBeLessThan(snap);
    const section = screen('noWayIn')!;
    expect(section).not.toBeNull();
    expect(section.querySelector('h1')!.textContent).toBe('No way in');
    expect(narration.noWayIn).toContain(section.querySelector('p[data-no-way-in-line]')!.textContent);
    const stats = [...section.querySelectorAll('dd[data-stat]')].map((d) => d.textContent);
    expect(stats).toEqual(['4,200', '2', '96', '4', '2', '1', '2:03']);
    expect(root.querySelector('section.jt-game')).toBeNull();
    noBang();
  });

  it('high scores exit highlights the rank row and goes back to title', async () => {
    const calls = await toNoWayIn();
    clickAction(root, 'high-scores');
    await settled();
    expect(calls.some((c) => c.cmd === 'high_scores')).toBe(true);
    expect(screen('highScores')).not.toBeNull();
    const current = root.querySelectorAll('tr[aria-current="true"]');
    expect(current).toHaveLength(1);
    expect(root.querySelectorAll('tbody tr')[2]).toBe(current[0]);
    noBang();
    clickAction(root, 'back');
    await settled();
    expect(screen('title')).not.toBeNull();
  });

  it('take a job starts a new game without confirmation', async () => {
    const calls = await toNoWayIn();
    const before = calls.filter((c) => c.cmd === 'new_game').length;
    clickAction(root, 'take-a-job');
    await settled();
    expect(calls.filter((c) => c.cmd === 'new_game').length).toBe(before + 1);
    expect(root.querySelector('[data-confirm]')).toBeNull();
    expect(screen('jobIntro')).not.toBeNull();
    noBang();
  });

  it('title exit resumes the game and shows the title', async () => {
    const calls = await toNoWayIn();
    const before = calls.filter((c) => c.cmd === 'resume_game').length;
    clickAction(root, 'title');
    await settled();
    expect(calls.filter((c) => c.cmd === 'resume_game').length).toBe(before + 1);
    expect(screen('title')).not.toBeNull();
    noBang();
  });

  it('big chain overlay shows for 2400 ms inside the board', async () => {
    vi.useFakeTimers();
    installIpc({ swap: playingSwap(true) });
    await launch(root);
    await toBoard(root);
    await requestSwap({ col: 2, row: 3 }, { col: 3, row: 3 });
    await vi.advanceTimersByTimeAsync(0);
    const overlays = root.querySelectorAll('.jt-board [data-big-chain]');
    expect(overlays).toHaveLength(1);
    expect(root.querySelectorAll('[data-big-chain]')).toHaveLength(1);
    const el = overlays[0]!;
    expect(narration.bigChain).toContain(el.textContent);
    expect(el.getAttribute('aria-live')).toBe('polite');
    await vi.advanceTimersByTimeAsync(2399);
    expect(root.querySelector('[data-big-chain]')).not.toBeNull();
    await vi.advanceTimersByTimeAsync(1);
    expect(root.querySelector('[data-big-chain]')).toBeNull();
    expect(root.querySelector('section.jt-game')).not.toBeNull();
    noBang();
  });

  it('no big chain overlay below chain 4', async () => {
    vi.useFakeTimers();
    installIpc({ swap: playingSwap(false) });
    await launch(root);
    await toBoard(root);
    await requestSwap({ col: 2, row: 3 }, { col: 3, row: 3 });
    await vi.advanceTimersByTimeAsync(0);
    await settled();
    expect(root.querySelector('[data-big-chain]')).toBeNull();
    noBang();
  });

  it('title line rotates every 6000 ms', async () => {
    vi.useFakeTimers();
    installIpc();
    await launch(root);
    const line = () => root.querySelector('p[data-title-line]')!.textContent;
    expect(line()).toBe(narration.title[0]);
    await vi.advanceTimersByTimeAsync(6000);
    expect(line()).toBe(narration.title[1]);
    await vi.advanceTimersByTimeAsync(6000);
    expect(line()).toBe(narration.title[2]);
    noBang();
  });

  it('procedural job text is stable across relaunches', async () => {
    const j14 = { ...(fixtureFor('new_game') as Snapshot), job: 14 };
    installIpc({ resume_game: () => null, new_game: () => structuredClone(j14) });
    await launch(root);
    clickAction(root, 'take-a-job');
    await settled();
    const text = () => ({
      heading: root.querySelector('h1[data-job-heading]')!.textContent!,
      intro: root.querySelector('p[data-job-intro]')!.textContent!,
    });
    const first = text();
    expect(first.heading.startsWith('Job 14. ')).toBe(true);
    expect(first.heading.endsWith('.')).toBe(true);
    expect(first.intro.endsWith('.')).toBe(true);
    noBang();
    shutdown();
    resetIpc();
    root.replaceChildren();
    installIpc({ resume_game: () => structuredClone(j14) });
    await launch(root);
    clickAction(root, 'continue');
    await settled();
    expect(text()).toEqual(first);
    noBang();
  });
});

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { launch, requestSwap, settled, shutdown } from './app';
import { toBoard } from './test-support/flow';
import { fixtureFor, installIpc, resetIpc, type IpcCall } from './test-support/ipc';

let root: HTMLElement;
const seen: number[] = [];

function setVisibility(state: 'visible' | 'hidden'): void {
  Object.defineProperty(document, 'visibilityState', { value: state, configurable: true });
}

function hide(): void {
  setVisibility('hidden');
  document.dispatchEvent(new Event('visibilitychange'));
}

function ptr(type: string, x = 0, y = 0): Event {
  const init = { bubbles: true, clientX: x, clientY: y, pointerId: 1 };
  return typeof PointerEvent === 'undefined' ? new MouseEvent(type, init) : new PointerEvent(type, init);
}

function board(): HTMLElement {
  return root.querySelector<HTMLElement>('.jt-board')!;
}

function stone(col: number, row: number): HTMLElement {
  return root.querySelector<HTMLElement>(`.jt-stone[data-col="${col}"][data-row="${row}"]`)!;
}

function click(col: number, row: number): void {
  stone(col, row).dispatchEvent(ptr('pointerdown', 100, 100));
  board().dispatchEvent(ptr('pointerup', 100, 100));
}

function key(k: string): void {
  board().dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true }));
}

function swaps(calls: IpcCall[]): IpcCall[] {
  return calls.filter((c) => c.cmd === 'swap');
}

function playTimes(calls: IpcCall[]): IpcCall[] {
  return calls.filter((c) => c.cmd === 'record_play_time');
}

function collect(calls: IpcCall[]): void {
  for (const c of playTimes(calls)) seen.push((c.args as { seconds: number }).seconds);
}

beforeEach(() => {
  root = document.createElement('div');
  document.body.appendChild(root);
});

afterEach(() => {
  shutdown();
  resetIpc();
  root.remove();
  vi.useRealTimers();
  vi.restoreAllMocks();
  setVisibility('visible');
});

describe('input through the controller', () => {
  it('click-click swaps adjacent stones', async () => {
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    click(2, 3);
    click(3, 3);
    await settled();
    const s = swaps(calls);
    expect(s).toHaveLength(1);
    expect(s[0].args).toEqual({ a: { col: 2, row: 3 }, b: { col: 3, row: 3 } });
  });

  it('drag swaps with the neighbor', async () => {
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    stone(2, 3).dispatchEvent(ptr('pointerdown', 100, 100));
    board().dispatchEvent(ptr('pointermove', 120, 102));
    await settled();
    const s = swaps(calls);
    expect(s).toHaveLength(1);
    expect(s[0].args).toEqual({ a: { col: 2, row: 3 }, b: { col: 3, row: 3 } });
  });

  it('keyboard Enter then ArrowRight swaps', async () => {
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    board().focus();
    key('Enter');
    key('ArrowRight');
    await settled();
    const s = swaps(calls);
    expect(s).toHaveLength(1);
    expect(s[0].args).toEqual({ a: { col: 0, row: 0 }, b: { col: 1, row: 0 } });
  });

  it('ignores input while a call is pending', async () => {
    let release: () => void = () => {};
    const calls = installIpc({
      swap: () =>
        new Promise((res) => {
          release = () => res(fixtureFor('swap'));
        }),
    });
    await launch(root);
    await toBoard(root);
    click(2, 3);
    click(3, 3);
    click(5, 5);
    click(6, 5);
    key('Enter');
    key('ArrowRight');
    expect(swaps(calls)).toHaveLength(1);
    release();
    await settled();
    expect(swaps(calls)).toHaveLength(1);
  });

  it('Escape cancels the selection', async () => {
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    click(2, 3);
    key('Escape');
    click(3, 3);
    await settled();
    expect(swaps(calls)).toHaveLength(0);
    const sel = root.querySelector<HTMLElement>('.jt-overlay .jt-selection')!;
    expect(sel.getAttribute('data-col')).toBe('3');
    expect(sel.getAttribute('data-row')).toBe('3');
  });
});

describe('idle tip-off', () => {
  it('fires once after 16000 ms when on', async () => {
    vi.useFakeTimers();
    const calls = installIpc({ get_settings: () => ({ motion: 'reduced', idleTipOff: 'on' }) });
    await launch(root);
    await toBoard(root);
    await vi.advanceTimersByTimeAsync(15999);
    expect(calls.filter((c) => c.cmd === 'idle_hint')).toHaveLength(0);
    await vi.advanceTimersByTimeAsync(1);
    expect(calls.filter((c) => c.cmd === 'idle_hint')).toHaveLength(1);
    expect(root.querySelector('.jt-overlay .jt-hint[data-col="2"][data-row="3"]')).not.toBeNull();
    expect(root.querySelector('.jt-overlay .jt-hint[data-col="3"][data-row="3"]')).not.toBeNull();
    await vi.advanceTimersByTimeAsync(40000);
    expect(calls.filter((c) => c.cmd === 'idle_hint')).toHaveLength(1);
  });

  it('never fires when off', async () => {
    vi.useFakeTimers();
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    await vi.advanceTimersByTimeAsync(20000);
    expect(calls.filter((c) => c.cmd === 'idle_hint')).toHaveLength(0);
  });
});

describe('play clock', () => {
  it('sends 30 seconds periodically', async () => {
    vi.useFakeTimers();
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    await vi.advanceTimersByTimeAsync(30000);
    const p = playTimes(calls);
    expect(p.some((c) => (c.args as { seconds: number }).seconds === 30)).toBe(true);
    collect(calls);
  });

  it('pauses while hidden', async () => {
    vi.useFakeTimers();
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    await vi.advanceTimersByTimeAsync(2000);
    hide();
    await vi.advanceTimersByTimeAsync(0);
    const p = playTimes(calls);
    expect(p.length).toBeGreaterThan(0);
    expect(p[p.length - 1].args).toEqual({ seconds: 2 });
    const count = p.length;
    await vi.advanceTimersByTimeAsync(60000);
    expect(playTimes(calls)).toHaveLength(count);
    collect(calls);
  });

  it('flushes on game over', async () => {
    vi.useFakeTimers();
    const calls = installIpc();
    await launch(root);
    await toBoard(root);
    await vi.advanceTimersByTimeAsync(4500);
    await requestSwap({ col: 2, row: 3 }, { col: 3, row: 3 });
    const p = playTimes(calls);
    expect(p[p.length - 1].args).toEqual({ seconds: 4 });
    expect(root.textContent).toContain('No way in');
    expect(root.querySelector('[data-screen="noWayIn"]')).not.toBeNull();
    const cmds = calls.map((c) => c.cmd);
    expect(cmds.lastIndexOf('record_play_time')).toBeLessThan(cmds.lastIndexOf('snapshot'));
    collect(calls);
  });

  it('only sends positive integers', () => {
    expect(seen.length).toBeGreaterThan(0);
    for (const s of seen) {
      expect(Number.isInteger(s)).toBe(true);
      expect(s).toBeGreaterThan(0);
    }
  });
});

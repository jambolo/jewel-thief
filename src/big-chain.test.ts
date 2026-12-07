import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { BIG_CHAIN_MS, clearBigChain, showBigChain } from './big-chain';
import { stubAnimate } from './test-support/waapi';

describe('big chain overlay', () => {
  let board: HTMLElement;

  beforeEach(() => {
    vi.useFakeTimers();
    board = document.createElement('div');
    document.body.appendChild(board);
  });

  afterEach(() => {
    clearBigChain();
    vi.useRealTimers();
    board.remove();
  });

  it('shows one live overlay and removes it after 2400 ms', () => {
    showBigChain(board, 'Careless. Lovely.', 'reduced');
    const els = board.querySelectorAll('[data-big-chain]');
    expect(els).toHaveLength(1);
    expect(els[0]?.getAttribute('aria-live')).toBe('polite');
    expect(els[0]?.textContent).toBe('Careless. Lovely.');
    vi.advanceTimersByTime(BIG_CHAIN_MS - 1);
    expect(board.querySelectorAll('[data-big-chain]')).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(board.querySelectorAll('[data-big-chain]')).toHaveLength(0);
  });

  it('replaces a previous overlay and restarts the timer', () => {
    showBigChain(board, 'First.', 'reduced');
    vi.advanceTimersByTime(1000);
    showBigChain(board, 'Second.', 'reduced');
    const els = board.querySelectorAll('[data-big-chain]');
    expect(els).toHaveLength(1);
    expect(els[0]?.textContent).toBe('Second.');
    vi.advanceTimersByTime(BIG_CHAIN_MS - 1);
    expect(board.querySelectorAll('[data-big-chain]')).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(board.querySelectorAll('[data-big-chain]')).toHaveLength(0);
  });

  it('clearBigChain removes immediately and leaves no timers', () => {
    showBigChain(board, 'Gone.', 'reduced');
    clearBigChain();
    expect(board.querySelectorAll('[data-big-chain]')).toHaveLength(0);
    expect(vi.getTimerCount()).toBe(0);
    clearBigChain();
  });

  it('fades in with full motion', () => {
    const stub = stubAnimate();
    try {
      showBigChain(board, 'Line.', 'full');
      const overlay = board.querySelector('[data-big-chain]');
      const call = stub.calls.find((c) => c.el === overlay);
      expect(call).toBeDefined();
      expect(call?.keyframes).toEqual([{ opacity: 0 }, { opacity: 1 }]);
    } finally {
      stub.restore();
    }
  });

  it('does not animate with reduced motion', () => {
    const stub = stubAnimate();
    try {
      showBigChain(board, 'Line.', 'reduced');
      expect(stub.calls).toHaveLength(0);
    } finally {
      stub.restore();
    }
  });

  it('returns undefined, not a promise', () => {
    expect(showBigChain(board, 'Line.', 'reduced')).toBeUndefined();
  });
});

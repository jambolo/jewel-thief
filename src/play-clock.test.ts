import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createPlayClock, type PlayClock } from './play-clock';

function setVisibility(state: 'visible' | 'hidden'): void {
  Object.defineProperty(document, 'visibilityState', { value: state, configurable: true });
  document.dispatchEvent(new Event('visibilitychange'));
}

describe('play clock', () => {
  const send = vi.fn<(seconds: number) => void>();
  let clock: PlayClock;

  beforeEach(() => {
    vi.useFakeTimers();
    send.mockClear();
    clock = createPlayClock(send);
  });
  afterEach(() => {
    clock.dispose();
    setVisibility('visible');
    vi.useRealTimers();
  });

  it('flushes on the interval', () => {
    clock.setPlaying(true);
    vi.advanceTimersByTime(30000);
    expect(send).toHaveBeenCalledTimes(1);
    expect(send).toHaveBeenCalledWith(30);
  });

  it('carries the remainder and never sends 0', () => {
    clock.setPlaying(true);
    vi.advanceTimersByTime(2500);
    expect(clock.flush()).toBe(2);
    expect(send).toHaveBeenLastCalledWith(2);
    vi.advanceTimersByTime(600);
    expect(clock.flush()).toBe(1);
    expect(clock.flush()).toBe(0);
    expect(send).toHaveBeenCalledTimes(2);
  });

  it('does not accumulate when not playing', () => {
    vi.advanceTimersByTime(60000);
    expect(send).not.toHaveBeenCalled();
  });

  it('pauses while hidden and flushes on hide', () => {
    clock.setPlaying(true);
    vi.advanceTimersByTime(2000);
    setVisibility('hidden');
    expect(send).toHaveBeenCalledWith(2);
    const calls = send.mock.calls.length;
    vi.advanceTimersByTime(60000);
    expect(send).toHaveBeenCalledTimes(calls);
    setVisibility('visible');
    vi.advanceTimersByTime(3000);
    expect(clock.flush()).toBe(3);
  });

  it('stops accumulating when playing is set false', () => {
    clock.setPlaying(true);
    vi.advanceTimersByTime(4000);
    clock.setPlaying(false);
    vi.advanceTimersByTime(10000);
    expect(clock.flush()).toBe(4);
  });

  it('only sends positive integers', () => {
    clock.setPlaying(true);
    vi.advanceTimersByTime(1234);
    clock.flush();
    vi.advanceTimersByTime(30000);
    clock.flush();
    expect(send).toHaveBeenCalled();
    for (const [v] of send.mock.calls) {
      expect(Number.isInteger(v) && v > 0).toBe(true);
    }
  });

  it('dispose stops the interval', () => {
    clock.setPlaying(true);
    clock.dispose();
    vi.advanceTimersByTime(60000);
    expect(send).not.toHaveBeenCalled();
  });
});

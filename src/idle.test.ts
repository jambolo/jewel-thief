import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createIdleTimer, IDLE_TIP_OFF_MS } from './idle';

describe('idle timer', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it('has the expected default delay', () => {
    expect(IDLE_TIP_OFF_MS).toBe(16000);
  });

  it('fires once after the delay', () => {
    const onIdle = vi.fn();
    createIdleTimer(onIdle).arm();
    vi.advanceTimersByTime(15999);
    expect(onIdle).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(onIdle).toHaveBeenCalledTimes(1);
    vi.advanceTimersByTime(60000);
    expect(onIdle).toHaveBeenCalledTimes(1);
  });

  it('re-arming restarts the delay', () => {
    const onIdle = vi.fn();
    const timer = createIdleTimer(onIdle);
    timer.arm();
    vi.advanceTimersByTime(10000);
    timer.arm();
    vi.advanceTimersByTime(15999);
    expect(onIdle).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(onIdle).toHaveBeenCalledTimes(1);
  });

  it('stop cancels the timer', () => {
    const onIdle = vi.fn();
    const timer = createIdleTimer(onIdle);
    timer.arm();
    timer.stop();
    vi.advanceTimersByTime(20000);
    expect(onIdle).not.toHaveBeenCalled();
  });
});

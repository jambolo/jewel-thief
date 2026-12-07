import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { stubAnimate } from './test-support/waapi';
import { TITLE_LINE_MS, titleScreen, type TitleParams } from './title-screen';

let root: HTMLElement;

function params(over: Partial<TitleParams> = {}): TitleParams {
  return {
    lines: ['Line one', 'Line two'],
    hasSave: false,
    motion: 'reduced',
    onTakeAJob: vi.fn(),
    onContinue: vi.fn(),
    onHighScores: vi.fn(),
    onSettings: vi.fn(),
    ...over,
  };
}

function btn(action: string): HTMLButtonElement | null {
  return root.querySelector<HTMLButtonElement>(`button[data-action="${action}"]`);
}

function line(): string {
  return root.querySelector('[data-title-line]')?.textContent ?? '';
}

beforeEach(() => {
  root = document.createElement('div');
  document.body.append(root);
});

afterEach(() => {
  titleScreen.unmount();
  root.remove();
  vi.useRealTimers();
});

describe('title screen', () => {
  it('renders the section and lockup', () => {
    titleScreen.mount(root, params());
    expect(root.querySelector('section[data-screen="title"]')).not.toBeNull();
    expect(root.querySelector('img.jt-lockup')?.getAttribute('alt')).toBe('Jewel Thief');
  });

  it('rotates lines and wraps', () => {
    vi.useFakeTimers();
    titleScreen.mount(root, params());
    expect(line()).toBe('Line one');
    vi.advanceTimersByTime(TITLE_LINE_MS);
    expect(line()).toBe('Line two');
    vi.advanceTimersByTime(TITLE_LINE_MS);
    expect(line()).toBe('Line one');
  });

  it('clears the timer on unmount', () => {
    vi.useFakeTimers();
    titleScreen.mount(root, params());
    // jsdom's focus() schedules its own zero-delay timers; let them run so only the rotation timer remains.
    vi.advanceTimersByTime(0);
    expect(vi.getTimerCount()).toBe(1);
    titleScreen.unmount();
    expect(vi.getTimerCount()).toBe(0);
  });

  it('without a save: no continue, take a job fires directly', () => {
    const p = params();
    titleScreen.mount(root, p);
    expect(btn('continue')).toBeNull();
    btn('take-a-job')!.click();
    expect(p.onTakeAJob).toHaveBeenCalledTimes(1);
    expect(root.querySelector('[data-confirm]')).toBeNull();
  });

  it('with a save: continue works and take a job asks to confirm', () => {
    const p = params({ hasSave: true });
    titleScreen.mount(root, p);
    btn('continue')!.click();
    expect(p.onContinue).toHaveBeenCalledTimes(1);
    btn('take-a-job')!.click();
    expect(root.querySelector('[data-confirm-prompt]')?.textContent).toBe('Taking a job replaces your saved game.');
    expect(p.onTakeAJob).not.toHaveBeenCalled();
    btn('cancel')!.click();
    expect(root.querySelector('[data-confirm]')).toBeNull();
    expect(document.activeElement).toBe(btn('take-a-job'));
    btn('take-a-job')!.click();
    btn('confirm-take-a-job')!.click();
    expect(p.onTakeAJob).toHaveBeenCalledTimes(1);
  });

  it('high scores and settings call back', () => {
    const p = params();
    titleScreen.mount(root, p);
    btn('high-scores')!.click();
    btn('settings')!.click();
    expect(p.onHighScores).toHaveBeenCalledTimes(1);
    expect(p.onSettings).toHaveBeenCalledTimes(1);
  });

  it('focuses take a job, labels exact, no exclamation marks', () => {
    titleScreen.mount(root, params({ hasSave: true }));
    expect(document.activeElement).toBe(btn('take-a-job'));
    expect(btn('take-a-job')!.textContent).toBe('Take a job');
    expect(btn('continue')!.textContent).toBe('Continue');
    expect(btn('high-scores')!.textContent).toBe('High scores');
    expect(btn('settings')!.textContent).toBe('Settings');
    expect(root.textContent).not.toContain('!');
  });

  it('reveals in full motion only', () => {
    const stub = stubAnimate();
    try {
      titleScreen.mount(root, params({ motion: 'full' }));
      const section = root.querySelector('section')!;
      const hit = stub.calls.filter((c) => c.el === section);
      expect(hit.length).toBeGreaterThanOrEqual(1);
      expect(hit[0]!.keyframes).toEqual([{ opacity: 0 }, { opacity: 1 }]);
      titleScreen.unmount();
      root.replaceChildren();
      stub.calls.length = 0;
      titleScreen.mount(root, params({ motion: 'reduced' }));
      expect(stub.calls).toHaveLength(0);
    } finally {
      stub.restore();
    }
  });
});

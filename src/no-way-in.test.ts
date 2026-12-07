import { afterEach, describe, expect, it, vi } from 'vitest';
import { formatPlayTime, noWayInScreen, type NoWayInParams } from './no-way-in';
import { stubAnimate } from './test-support/waapi';

const stats = {
  moves: 12,
  take: 4200,
  jobsCompleted: 2,
  stonesTaken: 96,
  longestChain: 4,
  chargedMade: 2,
  keysMade: 1,
  timePlayedMs: 123456,
};

const root = document.createElement('div');
document.body.append(root);

function params(over: Partial<NoWayInParams> = {}): NoWayInParams {
  return {
    line: 'Nothing moves. Time to walk away.',
    stats,
    motion: 'reduced',
    onTakeAJob: vi.fn(),
    onHighScores: vi.fn(),
    onTitle: vi.fn(),
    ...over,
  };
}

afterEach(() => {
  noWayInScreen.unmount();
  root.replaceChildren();
});

describe('formatPlayTime', () => {
  it.each([
    [123456, '2:03'],
    [0, '0:00'],
    [59999, '0:59'],
    [3599000, '59:59'],
    [3600000, '1:00:00'],
    [3723000, '1:02:03'],
  ])('%i -> %s', (ms, out) => {
    expect(formatPlayTime(ms)).toBe(out);
  });
});

describe('noWayInScreen', () => {
  it('renders structure', () => {
    noWayInScreen.mount(root, params());
    expect(root.querySelector('section[data-screen="noWayIn"]')).not.toBeNull();
    expect(root.querySelector('h1')?.textContent).toBe('No way in');
    expect(root.querySelector('[data-no-way-in-line]')?.textContent).toBe('Nothing moves. Time to walk away.');
    expect([...root.querySelectorAll('dt')].map((e) => e.textContent)).toEqual([
      'Take',
      'Jobs completed',
      'Stones taken',
      'Longest chain',
      'Charged stones made',
      'Master keys made',
      'Time played',
    ]);
    expect([...root.querySelectorAll('dd[data-stat]')].map((e) => e.textContent)).toEqual([
      '4,200',
      '2',
      '96',
      '4',
      '2',
      '1',
      '2:03',
    ]);
    expect([...root.querySelectorAll('button')].map((e) => e.textContent)).toEqual(['Take a job', 'High scores', 'Title']);
    expect(root.textContent).not.toContain('!');
  });

  it('formats large take', () => {
    noWayInScreen.mount(root, params({ stats: { ...stats, take: 12345678 } }));
    expect(root.querySelector('dd[data-stat="take"]')?.textContent).toBe('12,345,678');
  });

  it('wires buttons and focus', () => {
    const p = params();
    noWayInScreen.mount(root, p);
    const get = (a: string): HTMLButtonElement => root.querySelector<HTMLButtonElement>(`button[data-action="${a}"]`)!;
    expect(document.activeElement).toBe(get('take-a-job'));
    get('take-a-job').click();
    get('high-scores').click();
    get('title').click();
    expect(p.onTakeAJob).toHaveBeenCalledTimes(1);
    expect(p.onHighScores).toHaveBeenCalledTimes(1);
    expect(p.onTitle).toHaveBeenCalledTimes(1);
  });

  it('reveals in full motion', () => {
    const stub = stubAnimate();
    try {
      noWayInScreen.mount(root, params({ motion: 'full' }));
      const section = root.querySelector('section');
      expect(stub.calls).toHaveLength(1);
      expect(stub.calls[0]?.el).toBe(section);
      expect(stub.calls[0]?.keyframes).toEqual([{ opacity: 0 }, { opacity: 1 }]);
    } finally {
      stub.restore();
    }
  });

  it('does not animate in reduced motion', () => {
    const stub = stubAnimate();
    try {
      noWayInScreen.mount(root, params({ motion: 'reduced' }));
      expect(stub.calls).toHaveLength(0);
    } finally {
      stub.restore();
    }
  });
});

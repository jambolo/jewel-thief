import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { formatScoreDate, highScoresScreen, type HighScoresParams } from './high-scores';
import { stubAnimate } from './test-support/waapi';

const D = '2026-12-06T12:00:00Z';
const sample = [
  { take: 9000, jobsCompleted: 5, date: D },
  { take: 4200, jobsCompleted: 2, date: D },
  { take: 800, jobsCompleted: 1, date: D },
];

let root: HTMLElement;

beforeEach(() => {
  root = document.createElement('div');
  document.body.append(root);
});

afterEach(() => {
  highScoresScreen.unmount();
  root.remove();
});

function mount(over: Partial<HighScoresParams> = {}): HighScoresParams {
  const p: HighScoresParams = {
    scores: sample,
    highlight: null,
    emptyLine: 'No scores yet.',
    motion: 'reduced',
    onBack: vi.fn(),
    ...over,
  };
  highScoresScreen.mount(root, p);
  return p;
}

const rows = () => [...root.querySelectorAll('tbody tr')];

describe('high scores screen', () => {
  it('formats dates', () => {
    expect(formatScoreDate(D)).toBe('6 Dec 2026');
  });

  it('renders section, heading, headers and rows', () => {
    mount();
    expect(root.querySelector('section[data-screen="highScores"]')).not.toBeNull();
    expect(root.querySelector('h1')?.textContent).toBe('High scores');
    expect([...root.querySelectorAll('thead th')].map((e) => e.textContent)).toEqual(['#', 'Take', 'Jobs', 'Date']);
    const texts = rows().map((r) => [...r.querySelectorAll('td')].map((e) => e.textContent));
    expect(texts).toEqual([
      ['1', '9,000', '5', '6 Dec 2026'],
      ['2', '4,200', '2', '6 Dec 2026'],
      ['3', '800', '1', '6 Dec 2026'],
    ]);
  });

  it('highlights the given row only', () => {
    mount({ highlight: 2 });
    const r = rows();
    expect(r.map((e) => e.getAttribute('aria-current'))).toEqual([null, null, 'true']);
    expect(r[2]?.classList.contains('jt-highlight')).toBe(true);
    expect(root.querySelectorAll('[aria-current]')).toHaveLength(1);
  });

  it('has no highlight when null', () => {
    mount();
    expect(root.querySelector('[aria-current]')).toBeNull();
  });

  it('shows at most 10 rows', () => {
    mount({ scores: Array.from({ length: 12 }, (_, i) => ({ take: 100 - i, jobsCompleted: 1, date: D })) });
    expect(rows()).toHaveLength(10);
  });

  it('shows the empty line without a table', () => {
    mount({ scores: [] });
    expect(root.querySelector('table')).toBeNull();
    expect(root.querySelector('[data-high-scores-empty]')?.textContent).toBe('No scores yet.');
  });

  it('Back is focused and calls onBack once', () => {
    const p = mount();
    const back = root.querySelector<HTMLButtonElement>('button[data-action="back"]');
    expect(back?.textContent).toBe('Back');
    expect(document.activeElement).toBe(back);
    back?.click();
    expect(p.onBack).toHaveBeenCalledTimes(1);
  });

  it('has no exclamation marks', () => {
    mount();
    expect(root.textContent).not.toContain('!');
  });

  it('reveals in full motion', () => {
    const stub = stubAnimate();
    try {
      mount({ motion: 'full' });
      const section = root.querySelector('section');
      const call = stub.calls.find((c) => c.el === section);
      expect(call?.keyframes).toEqual([{ opacity: 0 }, { opacity: 1 }]);
    } finally {
      stub.restore();
    }
  });

  it('does not animate in reduced motion', () => {
    const stub = stubAnimate();
    try {
      mount({ motion: 'reduced' });
      expect(stub.calls).toHaveLength(0);
    } finally {
      stub.restore();
    }
  });
});

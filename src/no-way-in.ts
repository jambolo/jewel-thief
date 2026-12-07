import type { Stats } from './api';
import { DURATION, EASE_REVEAL, play, type MotionMode } from './motion';
import type { Screen } from './screens';
import './no-way-in.css';

export type NoWayInParams = {
  line: string;
  stats: Stats;
  motion: MotionMode;
  onTakeAJob: () => void;
  onHighScores: () => void;
  onTitle: () => void;
};

export function formatPlayTime(ms: number): string {
  const s = Math.floor(ms / 1000);
  const pad = (n: number): string => String(n).padStart(2, '0');
  if (s < 3600) {
    return `${Math.floor(s / 60)}:${pad(s % 60)}`;
  }
  return `${Math.floor(s / 3600)}:${pad(Math.floor((s % 3600) / 60))}:${pad(s % 60)}`;
}

let current: HTMLElement | null = null;

export const noWayInScreen: Screen = {
  mount(root: HTMLElement, params: unknown): void {
    const p = params as NoWayInParams;
    const section = document.createElement('section');
    section.className = 'jt-screen jt-no-way-in';
    section.dataset.screen = 'noWayIn';

    const h = document.createElement('h1');
    h.className = 'jt-heading';
    h.textContent = 'No way in';

    const line = document.createElement('p');
    line.className = 'jt-narration';
    line.setAttribute('data-no-way-in-line', '');
    line.textContent = p.line;

    const dl = document.createElement('dl');
    dl.className = 'jt-stats';
    const rows: [string, string, string][] = [
      ['Take', 'take', p.stats.take.toLocaleString('en-US')],
      ['Jobs completed', 'jobsCompleted', p.stats.jobsCompleted.toLocaleString('en-US')],
      ['Stones taken', 'stonesTaken', p.stats.stonesTaken.toLocaleString('en-US')],
      ['Longest chain', 'longestChain', p.stats.longestChain.toLocaleString('en-US')],
      ['Charged stones made', 'chargedMade', p.stats.chargedMade.toLocaleString('en-US')],
      ['Master keys made', 'keysMade', p.stats.keysMade.toLocaleString('en-US')],
      ['Time played', 'timePlayed', formatPlayTime(p.stats.timePlayedMs)],
    ];
    for (const [label, key, value] of rows) {
      const div = document.createElement('div');
      const dt = document.createElement('dt');
      dt.className = 'jt-label';
      dt.textContent = label;
      const dd = document.createElement('dd');
      dd.className = 'jt-number';
      dd.setAttribute('data-stat', key);
      dd.textContent = value;
      div.append(dt, dd);
      dl.append(div);
    }

    const actions = document.createElement('div');
    actions.className = 'jt-actions';
    const buttons: [string, string, () => void][] = [
      ['take-a-job', 'Take a job', p.onTakeAJob],
      ['high-scores', 'High scores', p.onHighScores],
      ['title', 'Title', p.onTitle],
    ];
    const made: HTMLButtonElement[] = [];
    for (const [action, label, handler] of buttons) {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'jt-button';
      b.dataset.action = action;
      b.textContent = label;
      b.addEventListener('click', () => handler());
      actions.append(b);
      made.push(b);
    }

    section.append(h, line, dl, actions);
    root.append(section);
    current = section;
    if (p.motion === 'full') void play(section, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.slow, easing: EASE_REVEAL });
    made[0]?.focus();
  },
  unmount(): void {
    current?.remove();
    current = null;
  },
};

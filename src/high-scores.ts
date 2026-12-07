import './high-scores.css';
import type { ScoreEntry } from './api';
import { DURATION, EASE_REVEAL, play, type MotionMode } from './motion';
import type { Screen } from './screens';

export type HighScoresParams = {
  scores: ScoreEntry[];
  highlight: number | null;
  emptyLine: string;
  motion: MotionMode;
  onBack: () => void;
};

export function formatScoreDate(iso: string): string {
  return new Date(iso).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' });
}

function cell(tag: 'td' | 'th', text: string, numeric: boolean): HTMLElement {
  const el = document.createElement(tag);
  el.textContent = text;
  if (numeric) el.className = 'jt-number';
  return el;
}

function buildTable(scores: ScoreEntry[], highlight: number | null): HTMLTableElement {
  const table = document.createElement('table');
  table.className = 'jt-scores';
  const thead = table.createTHead();
  const headRow = thead.insertRow();
  for (const label of ['#', 'Take', 'Jobs', 'Date']) headRow.append(cell('th', label, false));
  const tbody = table.createTBody();
  scores.slice(0, 10).forEach((entry, i) => {
    const tr = tbody.insertRow();
    if (highlight !== null && i === highlight) {
      tr.setAttribute('aria-current', 'true');
      tr.className = 'jt-highlight';
    }
    tr.append(
      cell('td', String(i + 1), true),
      cell('td', entry.take.toLocaleString('en-US'), true),
      cell('td', entry.jobsCompleted.toLocaleString('en-US'), true),
      cell('td', formatScoreDate(entry.date), false),
    );
  });
  return table;
}

let section: HTMLElement | null = null;

export const highScoresScreen: Screen = {
  mount(root, params) {
    const p = params as HighScoresParams;
    const el = document.createElement('section');
    el.className = 'jt-screen jt-high-scores';
    el.setAttribute('data-screen', 'highScores');

    const h1 = document.createElement('h1');
    h1.className = 'jt-heading';
    h1.textContent = 'High scores';
    el.append(h1);

    if (p.scores.length > 0) {
      el.append(buildTable(p.scores, p.highlight));
    } else {
      const empty = document.createElement('p');
      empty.className = 'jt-narration';
      empty.setAttribute('data-high-scores-empty', '');
      empty.textContent = p.emptyLine;
      el.append(empty);
    }

    const actions = document.createElement('div');
    actions.className = 'jt-actions';
    const back = document.createElement('button');
    back.type = 'button';
    back.className = 'jt-button';
    back.setAttribute('data-action', 'back');
    back.textContent = 'Back';
    back.addEventListener('click', () => p.onBack());
    actions.append(back);
    el.append(actions);

    root.append(el);
    section = el;
    if (p.motion === 'full') void play(el, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.slow, easing: EASE_REVEAL });
    back.focus();
  },
  unmount() {
    section?.remove();
    section = null;
  },
};

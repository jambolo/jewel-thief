import lockupUrl from './assets/lockup-pearl.svg';
import { DURATION, EASE_REVEAL, play, type MotionMode } from './motion';
import type { Screen } from './screens';
import './title-screen.css';

export type TitleParams = {
  lines: string[];
  hasSave: boolean;
  motion: MotionMode;
  onTakeAJob: () => void;
  onContinue: () => void;
  onHighScores: () => void;
  onSettings: () => void;
};

export const TITLE_LINE_MS = 6000;

let timer: ReturnType<typeof setInterval> | undefined;

function button(action: string, label: string): HTMLButtonElement {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = 'jt-button';
  b.dataset.action = action;
  b.textContent = label;
  return b;
}

export const titleScreen: Screen = {
  mount(root, params) {
    const p = params as TitleParams;
    const section = document.createElement('section');
    section.className = 'jt-screen jt-title';
    section.dataset.screen = 'title';

    const img = document.createElement('img');
    img.className = 'jt-lockup';
    img.src = lockupUrl;
    img.alt = 'Jewel Thief';

    const line = document.createElement('p');
    line.className = 'jt-narration';
    line.dataset.titleLine = '';
    line.setAttribute('aria-live', 'polite');
    line.textContent = p.lines[0] ?? '';

    const actions = document.createElement('div');
    actions.className = 'jt-actions';
    const take = button('take-a-job', 'Take a job');
    actions.append(take);
    if (p.hasSave) actions.append(button('continue', 'Continue'));
    actions.append(button('high-scores', 'High scores'), button('settings', 'Settings'));

    section.append(img, line, actions);
    root.append(section);
    if (p.motion === 'full') void play(section, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.slow, easing: EASE_REVEAL });
    take.focus();

    let index = 0;
    if (timer !== undefined) clearInterval(timer);
    timer = setInterval(() => {
      index = (index + 1) % Math.max(p.lines.length, 1);
      line.textContent = p.lines[index] ?? '';
      if (p.motion === 'full') void play(line, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.slow, easing: EASE_REVEAL });
    }, TITLE_LINE_MS);

    section.addEventListener('click', (e) => {
      const target = e.target instanceof Element ? e.target.closest<HTMLButtonElement>('button[data-action]') : null;
      if (!target) return;
      switch (target.dataset.action) {
        case 'take-a-job': {
          if (!p.hasSave) {
            p.onTakeAJob();
            return;
          }
          if (section.querySelector('[data-confirm]')) return;
          const box = document.createElement('div');
          box.className = 'jt-confirm';
          box.dataset.confirm = '';
          box.setAttribute('role', 'group');
          const prompt = document.createElement('p');
          prompt.dataset.confirmPrompt = '';
          prompt.textContent = 'Taking a job replaces your saved game.';
          const ok = button('confirm-take-a-job', 'Take a job');
          const cancel = button('cancel', 'Cancel');
          box.append(prompt, ok, cancel);
          section.append(box);
          cancel.focus();
          return;
        }
        case 'confirm-take-a-job':
          p.onTakeAJob();
          return;
        case 'cancel':
          section.querySelector('[data-confirm]')?.remove();
          take.focus();
          return;
        case 'continue':
          p.onContinue();
          return;
        case 'high-scores':
          p.onHighScores();
          return;
        case 'settings':
          p.onSettings();
          return;
      }
    });
  },
  unmount() {
    if (timer !== undefined) clearInterval(timer);
    timer = undefined;
  },
};

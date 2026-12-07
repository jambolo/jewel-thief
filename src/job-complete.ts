import { DURATION, EASE_REVEAL, play, type MotionMode } from './motion';
import type { Screen } from './screens';

export type JobCompleteParams = { line: string; take: number; motion: MotionMode; onNextJob: () => void };

export const jobCompleteScreen: Screen = {
  mount(root: HTMLElement, params: unknown): void {
    const p = params as JobCompleteParams;
    const section = document.createElement('section');
    section.className = 'jt-screen jt-job-complete';
    section.dataset.screen = 'jobComplete';

    const line = document.createElement('p');
    line.className = 'jt-narration';
    line.setAttribute('data-job-complete-line', '');
    line.textContent = p.line;

    const take = document.createElement('p');
    take.className = 'jt-take';
    const label = document.createElement('span');
    label.className = 'jt-label';
    label.textContent = 'Take';
    const number = document.createElement('span');
    number.className = 'jt-number';
    number.dataset.value = 'take';
    number.textContent = p.take.toLocaleString('en-US');
    take.append(label, number);

    const actions = document.createElement('div');
    actions.className = 'jt-actions';
    const next = document.createElement('button');
    next.type = 'button';
    next.className = 'jt-button';
    next.dataset.action = 'next-job';
    next.textContent = 'Next job';
    next.addEventListener('click', () => p.onNextJob());
    actions.append(next);

    section.append(line, take, actions);
    root.append(section);
    if (p.motion === 'full') void play(section, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.slow, easing: EASE_REVEAL });
    next.focus();
  },
  unmount(): void {},
};

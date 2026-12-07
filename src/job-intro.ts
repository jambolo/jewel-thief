import { DURATION, EASE_REVEAL, play, type MotionMode } from './motion';
import type { Screen } from './screens';

export type JobIntroParams = { job: number; title: string; intro: string; motion: MotionMode; onStart: () => void };

export const jobIntroScreen: Screen = {
  mount(root: HTMLElement, params: unknown): void {
    const p = params as JobIntroParams;
    const section = document.createElement('section');
    section.className = 'jt-screen jt-job-intro';
    section.dataset.screen = 'jobIntro';

    const heading = document.createElement('h1');
    heading.className = 'jt-heading';
    heading.setAttribute('data-job-heading', '');
    heading.textContent = `Job ${p.job}. ${p.title}.`;

    const intro = document.createElement('p');
    intro.className = 'jt-narration';
    intro.setAttribute('data-job-intro', '');
    intro.textContent = p.intro;

    const actions = document.createElement('div');
    actions.className = 'jt-actions';
    const start = document.createElement('button');
    start.type = 'button';
    start.className = 'jt-button';
    start.dataset.action = 'start';
    start.textContent = 'Start';
    start.addEventListener('click', () => p.onStart());
    actions.append(start);

    section.append(heading, intro, actions);
    root.append(section);
    if (p.motion === 'full') void play(section, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.slow, easing: EASE_REVEAL });
    start.focus();
  },
  unmount(): void {},
};

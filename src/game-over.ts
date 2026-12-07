import type { Screen } from './screens';

export type GameOverParams = { take: number; highScoreRank: number | null; onTakeAJob: () => void };

export function createGameOverNotice(params: GameOverParams): HTMLElement {
  const section = document.createElement('section');
  section.className = 'jt-notice';

  const title = document.createElement('h1');
  title.className = 'jt-notice-title';
  title.textContent = 'No way in';

  const take = document.createElement('p');
  take.className = 'jt-notice-take';
  const label = document.createElement('span');
  label.className = 'jt-hud-label';
  label.textContent = 'Take';
  const value = document.createElement('span');
  value.className = 'jt-hud-value';
  value.dataset.notice = 'take';
  value.textContent = params.take.toLocaleString('en-US');
  take.append(label, value);

  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'jt-button';
  button.dataset.action = 'take-a-job';
  button.textContent = 'Take a job';
  button.addEventListener('click', () => params.onTakeAJob());

  section.append(title, take, button);
  return section;
}

export const gameOverScreen: Screen = {
  mount(root, params) {
    root.append(createGameOverNotice(params as GameOverParams));
  },
  unmount() {},
};

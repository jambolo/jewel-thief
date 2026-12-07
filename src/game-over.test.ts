import { afterEach, describe, expect, it, vi } from 'vitest';
import { createGameOverNotice, gameOverScreen } from './game-over';
import { registerScreen, resetScreens, setScreenRoot, showScreen } from './screens';

afterEach(() => resetScreens());

describe('game over notice', () => {
  it('renders the notice and handles the button', () => {
    const onTakeAJob = vi.fn();
    const el = createGameOverNotice({ take: 4200, highScoreRank: 2, onTakeAJob });
    expect(el.querySelector('h1')?.textContent).toBe('No way in');
    expect(el.querySelector('[data-notice="take"]')?.textContent).toBe('4,200');
    const button = el.querySelector<HTMLButtonElement>('[data-action="take-a-job"]');
    expect(button?.textContent).toBe('Take a job');
    button?.click();
    expect(onTakeAJob).toHaveBeenCalledTimes(1);
    expect(el.textContent).not.toContain('!');
  });

  it('mounts through the screen seam', () => {
    const root = document.createElement('div');
    registerScreen('gameOver', gameOverScreen);
    setScreenRoot(root);
    showScreen('gameOver', { take: 10, highScoreRank: null, onTakeAJob: () => {} });
    expect(root.querySelector('section.jt-notice')).not.toBeNull();
  });
});

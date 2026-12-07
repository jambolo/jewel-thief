import { afterEach, describe, expect, it, vi } from 'vitest';
import { currentSnapshot, launch, requestSwap, settled, shutdown } from './app';
import { installIpc, resetIpc } from './test-support/ipc';

const root = document.createElement('div');
document.body.append(root);

const A = { col: 2, row: 3 };
const B = { col: 3, row: 3 };

afterEach(() => {
  shutdown();
  resetIpc();
  root.replaceChildren();
  vi.restoreAllMocks();
});

const text = (sel: string): string | null | undefined => root.querySelector(sel)?.textContent;
const hints = (): string[] =>
  [...root.querySelectorAll('.jt-overlay .jt-hint')].map((h) => `${h.getAttribute('data-col')},${h.getAttribute('data-row')}`);

describe('app controller', () => {
  it('launches into the game screen', async () => {
    const calls = installIpc();
    await launch(root);
    expect(calls.map((c) => c.cmd).slice(0, 3)).toEqual(['get_settings', 'resume_game', 'next_job']);
    const section = root.querySelector('section.jt-game')!;
    expect(section.children[0].matches('header.jt-hud')).toBe(true);
    expect(section.children[1].matches('.jt-frame')).toBe(true);
    expect(root.querySelectorAll('.jt-stone')).toHaveLength(64);
    expect(currentSnapshot()?.phase).toBe('playing');
  });

  it('shows the HUD', async () => {
    installIpc();
    await launch(root);
    expect(text('[data-hud="take"]')).toBe('4,200');
    expect(text('[data-hud="job"]')).toBe('Job 3');
    expect(text('[data-hud="haul-text"]')).toBe('1,500 / 2,000');
    expect(root.querySelector<HTMLButtonElement>('[data-action="tip-off"]')!.disabled).toBe(false);
  });

  it('starts a new game when nothing resumes', async () => {
    const calls = installIpc({ resume_game: () => null });
    await launch(root);
    expect(calls.map((c) => c.cmd).slice(0, 3)).toEqual(['get_settings', 'resume_game', 'new_game']);
  });

  it('swaps to game over and starts again', async () => {
    const calls = installIpc();
    await launch(root);
    await requestSwap(A, B);
    expect(calls.find((c) => c.cmd === 'swap')?.args).toEqual({ a: A, b: B });
    expect(root.textContent).toContain('No way in');
    expect(text('[data-notice="take"]')).toBe('4,200');
    expect(root.querySelector('section.jt-game')).toBeNull();
    root.querySelector<HTMLButtonElement>('[data-action="take-a-job"]')!.click();
    await settled();
    expect(calls.map((c) => c.cmd)).toContain('new_game');
    expect(root.querySelector('section.jt-game')).not.toBeNull();
  });

  it('tip-off button shows a hint', async () => {
    const calls = installIpc();
    await launch(root);
    root.querySelector<HTMLButtonElement>('[data-action="tip-off"]')!.click();
    await settled();
    expect(calls.map((c) => c.cmd)).toContain('tip_off');
    expect(hints().sort()).toEqual(['2,3', '3,3']);
  });

  it('H key shows a hint', async () => {
    const calls = installIpc();
    await launch(root);
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'H', bubbles: true, cancelable: true }));
    await settled();
    expect(calls.map((c) => c.cmd)).toContain('tip_off');
    expect(hints().sort()).toEqual(['2,3', '3,3']);
  });

  it('resyncs after an api error', async () => {
    const err = vi.spyOn(console, 'error').mockImplementation(() => {});
    const calls = installIpc({
      swap: () => {
        throw 'nope';
      },
    });
    await launch(root);
    await requestSwap(A, B);
    expect(err).toHaveBeenCalled();
    expect(calls.map((c) => c.cmd)).toContain('snapshot');
    expect(root.textContent).toContain('No way in');
  });

  it('relaunching leaves one game', async () => {
    installIpc();
    await launch(root);
    await launch(root);
    expect(root.querySelectorAll('section.jt-game')).toHaveLength(1);
    expect(root.querySelectorAll('.jt-stone')).toHaveLength(64);
  });
});

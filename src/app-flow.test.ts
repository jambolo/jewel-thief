import { afterEach, describe, expect, it, vi } from 'vitest';
import { launch, requestSwap, settled, shutdown } from './app';
import jobs from './content/jobs.json';
import narration from './content/narration.json';
import { clickAction, toBoard } from './test-support/flow';
import { fixtureFor, installIpc, resetIpc } from './test-support/ipc';
import { stubAnimate } from './test-support/waapi';

const root = document.createElement('div');
document.body.append(root);

let animate: ReturnType<typeof stubAnimate> | null = null;

afterEach(() => {
  shutdown();
  resetIpc();
  root.replaceChildren();
  vi.useRealTimers();
  vi.restoreAllMocks();
  animate?.restore();
  animate = null;
});

const job3 = jobs.jobs.find((j) => j.job === 3)!;
const HEADING = 'Job 3. The Hargreave estate.';
const text = (sel: string): string | null | undefined => root.querySelector(sel)?.textContent;
const noBang = (): void => expect(root.textContent).not.toContain('!');
const screen = (name: string): Element | null => root.querySelector(`section[data-screen="${name}"]`);
const pickRadio = async (name: string, value: string): Promise<void> => {
  const input = root.querySelector<HTMLInputElement>(`input[name="${name}"][value="${value}"]`)!;
  input.checked = true;
  input.dispatchEvent(new Event('change', { bubbles: true }));
  await settled();
};
const echo = { set_settings: (args: unknown) => (args as { settings: unknown }).settings };

describe('app flow transitions', () => {
  it('title without a save has no continue', async () => {
    const calls = installIpc({ resume_game: () => null });
    await launch(root);
    expect(calls.map((c) => c.cmd)).toEqual(['get_settings', 'resume_game']);
    expect(screen('title')).not.toBeNull();
    expect(root.querySelector('[data-action="continue"]')).toBeNull();
    noBang();
  });

  it('title with a save has continue', async () => {
    const calls = installIpc();
    await launch(root);
    expect(screen('title')).not.toBeNull();
    expect(root.querySelector('[data-action="continue"]')).not.toBeNull();
    expect(calls.map((c) => c.cmd)).not.toContain('new_game');
    expect(calls.map((c) => c.cmd)).not.toContain('next_job');
    noBang();
  });

  it('take a job without a save goes to intro then board', async () => {
    const calls = installIpc({ resume_game: () => null });
    await launch(root);
    clickAction(root, 'take-a-job');
    await settled();
    expect(calls.map((c) => c.cmd)).toContain('new_game');
    expect(root.querySelector('[data-confirm]')).toBeNull();
    expect(text('[data-job-heading]')).toBe(HEADING);
    expect(text('[data-job-intro]')).toBe(job3.intro);
    noBang();
    clickAction(root, 'start');
    await settled();
    expect(root.querySelector('section.jt-game')).not.toBeNull();
    expect(root.querySelectorAll('.jt-stone')).toHaveLength(64);
    expect(text('[data-hud="take"]')).toBe('4,200');
    noBang();
  });

  it('take a job with a save asks for confirmation', async () => {
    const calls = installIpc();
    await launch(root);
    clickAction(root, 'take-a-job');
    expect(root.querySelector('[data-confirm]')).not.toBeNull();
    expect(text('p[data-confirm-prompt]')).toBe('Taking a job replaces your saved game.');
    expect(calls.map((c) => c.cmd)).not.toContain('new_game');
    noBang();
    clickAction(root, 'cancel');
    expect(root.querySelector('[data-confirm]')).toBeNull();
    expect(screen('title')).not.toBeNull();
    expect(calls.map((c) => c.cmd)).not.toContain('new_game');
    clickAction(root, 'take-a-job');
    clickAction(root, 'confirm-take-a-job');
    await settled();
    expect(calls.filter((c) => c.cmd === 'new_game')).toHaveLength(1);
    expect(screen('jobIntro')).not.toBeNull();
    noBang();
  });

  it('continue with a playing save shows intro then the saved board', async () => {
    const calls = installIpc({ resume_game: () => fixtureFor('new_game') });
    await launch(root);
    clickAction(root, 'continue');
    await settled();
    expect(text('[data-job-heading]')).toBe(HEADING);
    noBang();
    clickAction(root, 'start');
    await settled();
    expect(root.querySelectorAll('.jt-stone')).toHaveLength(64);
    expect(text('[data-hud="take"]')).toBe('4,200');
    expect(calls.map((c) => c.cmd)).not.toContain('new_game');
    noBang();
  });

  it('continue with a jobComplete save shows job complete then next job', async () => {
    const calls = installIpc();
    await launch(root);
    clickAction(root, 'continue');
    await settled();
    expect(screen('jobComplete')).not.toBeNull();
    expect(narration.jobComplete).toContain(text('p[data-job-complete-line]'));
    expect(text('[data-value="take"]')).toBe('4,200');
    noBang();
    clickAction(root, 'next-job');
    await settled();
    expect(calls.map((c) => c.cmd)).toContain('next_job');
    expect(screen('jobIntro')).not.toBeNull();
    noBang();
  });

  it('a swap ending in jobComplete shows job complete', async () => {
    installIpc({
      resume_game: () => null,
      swap: () => {
        const r = fixtureFor('swap') as { script: { snapshot: unknown }; highScoreRank: number | null };
        r.script.snapshot = fixtureFor('resume_game');
        r.highScoreRank = null;
        return r;
      },
    });
    await launch(root);
    await toBoard(root);
    requestSwap({ col: 2, row: 3 }, { col: 3, row: 3 });
    await settled();
    expect(screen('jobComplete')).not.toBeNull();
    expect(root.querySelector('section.jt-game')).toBeNull();
    noBang();
  });

  it('high scores opens from title and goes back', async () => {
    const calls = installIpc();
    await launch(root);
    clickAction(root, 'high-scores');
    await settled();
    const rows = root.querySelectorAll('tbody tr');
    expect(rows).toHaveLength(3);
    expect([...rows[0].querySelectorAll('td, th')].map((c) => c.textContent)).toEqual(['1', '9,000', '5', '6 Dec 2026']);
    expect(root.querySelector('tr[aria-current]')).toBeNull();
    noBang();
    clickAction(root, 'back');
    await settled();
    expect(screen('title')).not.toBeNull();
    expect(calls.filter((c) => c.cmd === 'resume_game')).toHaveLength(2);
    noBang();
  });

  it('settings change persists, animates on full motion, and enables idle tip-off', async () => {
    const calls = installIpc(echo);
    animate = stubAnimate();
    await launch(root);
    clickAction(root, 'settings');
    await settled();
    await pickRadio('motion', 'full');
    const sets = (): { cmd: string; args: unknown }[] => calls.filter((c) => c.cmd === 'set_settings');
    expect(sets().at(-1)!.args).toEqual({ settings: { motion: 'full', idleTipOff: 'off' } });
    noBang();
    clickAction(root, 'back');
    await settled();
    const title = screen('title')!;
    expect(title).not.toBeNull();
    expect(
      animate.calls.some((c) => c.el === title && JSON.stringify(c.keyframes) === JSON.stringify([{ opacity: 0 }, { opacity: 1 }])),
    ).toBe(true);

    clickAction(root, 'settings');
    await settled();
    await pickRadio('idleTipOff', 'on');
    expect(sets().at(-1)!.args).toEqual({ settings: { motion: 'full', idleTipOff: 'on' } });
    clickAction(root, 'back');
    await settled();
    noBang();
  });

  it('idle tip-off fires after 16 seconds once enabled', async () => {
    vi.useFakeTimers();
    const calls = installIpc({ ...echo, resume_game: () => null });
    await launch(root);
    clickAction(root, 'settings');
    await settled();
    await pickRadio('idleTipOff', 'on');
    expect(calls.filter((c) => c.cmd === 'set_settings').at(-1)!.args).toEqual({
      settings: { motion: 'reduced', idleTipOff: 'on' },
    });
    clickAction(root, 'back');
    await settled();
    await toBoard(root);
    await vi.advanceTimersByTimeAsync(16000);
    await settled();
    expect(calls.filter((c) => c.cmd === 'idle_hint')).toHaveLength(1);
    noBang();
  });
});

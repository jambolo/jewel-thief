import { afterEach, describe, expect, it } from 'vitest';
import { api } from '../api';
import { fixtureFor, installIpc, resetIpc } from './ipc';
import { animatedProperties, easingsUsed, stubAnimate } from './waapi';
import { stubMatchMedia } from './match-media';

afterEach(() => {
  resetIpc();
});

describe('ipc helpers', () => {
  it('resolves the fixture and records the call', async () => {
    const calls = installIpc();
    const snap = await api.snapshot();
    expect((snap as unknown as { phase: string }).phase).toBe('gameOver');
    expect(calls[0]).toMatchObject({ cmd: 'snapshot' });
  });

  it('supports overrides', async () => {
    installIpc({ resume_game: () => null });
    expect(await api.resumeGame()).toBeNull();
  });

  it('records swap args', async () => {
    const calls = installIpc();
    await api.swap({ col: 2, row: 3 }, { col: 3, row: 3 });
    expect(calls[0]).toMatchObject({ cmd: 'swap', args: { a: { col: 2, row: 3 }, b: { col: 3, row: 3 } } });
  });

  it('returns fresh clones and throws for unknown commands', () => {
    const first = fixtureFor('snapshot') as Record<string, unknown>;
    first.phase = 'mutated';
    expect((fixtureFor('snapshot') as Record<string, unknown>).phase).toBe('gameOver');
    expect(() => fixtureFor('nope')).toThrow('no fixture for nope');
  });
});

describe('waapi stub', () => {
  it('records animate calls', () => {
    const stub = stubAnimate();
    const el = document.createElement('div');
    el.animate(
      [
        { opacity: 0, offset: 0 },
        { opacity: 1, translate: '0 4px', easing: 'linear' },
      ],
      {
        duration: 100,
        easing: 'ease-out',
      },
    );
    expect(stub.calls).toHaveLength(1);
    expect(stub.calls[0].el).toBe(el);
    expect(animatedProperties(stub.calls)).toEqual(['opacity', 'translate']);
    expect(easingsUsed(stub.calls)).toEqual(['ease-out', 'linear']);
    stub.restore();
    expect(typeof Element.prototype.animate).toBe('undefined');
  });
});

describe('matchMedia stub', () => {
  it('reflects the reduce flag and restores', () => {
    const restoreTrue = stubMatchMedia(true);
    expect(window.matchMedia('(prefers-reduced-motion: reduce)').matches).toBe(true);
    restoreTrue();
    const restoreFalse = stubMatchMedia(false);
    expect(window.matchMedia('(prefers-reduced-motion: reduce)').matches).toBe(false);
    restoreFalse();
    expect(window.matchMedia).toBeUndefined();
  });
});

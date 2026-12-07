import { afterEach, describe, expect, it } from 'vitest';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { api } from './api';
import type { Settings } from './api';
import commands from '../protocol/fixtures/commands.json';
import hint from '../protocol/fixtures/hint.json';
import scores from '../protocol/fixtures/scores.json';
import script from '../protocol/fixtures/script.json';
import settings from '../protocol/fixtures/settings.json';
import snapshotGameOver from '../protocol/fixtures/snapshot-game-over.json';
import snapshotJobComplete from '../protocol/fixtures/snapshot-job-complete.json';
import snapshotPlaying from '../protocol/fixtures/snapshot-playing.json';
import swapResult from '../protocol/fixtures/swap-result.json';
import tipOffResult from '../protocol/fixtures/tip-off-result.json';

const fixtures: Record<string, unknown> = {
  'hint.json': hint,
  'scores.json': scores,
  'script.json': script,
  'settings.json': settings,
  'snapshot-game-over.json': snapshotGameOver,
  'snapshot-job-complete.json': snapshotJobComplete,
  'snapshot-playing.json': snapshotPlaying,
  'swap-result.json': swapResult,
  'tip-off-result.json': tipOffResult,
};

const a = { col: 0, row: 0 };
const b = { col: 1, row: 0 };

const calls: Record<keyof typeof api, () => Promise<unknown>> = {
  newGame: () => api.newGame(),
  resumeGame: () => api.resumeGame(),
  swap: () => api.swap(a, b),
  tipOff: () => api.tipOff(),
  idleHint: () => api.idleHint(),
  nextJob: () => api.nextJob(),
  snapshot: () => api.snapshot(),
  highScores: () => api.highScores(),
  getSettings: () => api.getSettings(),
  setSettings: () => api.setSettings(settings as Settings),
  recordPlayTime: () => api.recordPlayTime(30),
};

const entries = commands as { name: string; args: string[]; result: string }[];
const invokedNames = new Set<string>();

afterEach(() => clearMocks());

describe('api wrappers match protocol fixtures', () => {
  for (const [method, call] of Object.entries(calls)) {
    it(`${method} invokes the right command and resolves its fixture`, async () => {
      const seen: { cmd: string; args: unknown }[] = [];
      mockIPC((cmd, args) => {
        seen.push({ cmd, args });
        return entries.find((e) => e.name === cmd) ? fixtures[entries.find((e) => e.name === cmd)!.result] : undefined;
      });

      const result = await call();

      expect(seen).toHaveLength(1);
      const { cmd, args } = seen[0];
      const entry = entries.find((e) => e.name === cmd);
      expect(entry).toBeDefined();
      invokedNames.add(cmd);
      expect(Object.keys((args ?? {}) as object).sort()).toEqual([...entry!.args].sort());
      expect(result).toEqual(fixtures[entry!.result]);
    });
  }

  it('covers every command in commands.json', () => {
    expect([...invokedNames].sort()).toEqual(entries.map((e) => e.name).sort());
    expect(invokedNames.size).toBe(11);
  });

  it('propagates a rejected invoke', async () => {
    mockIPC(() => {
      throw 'backend error';
    });
    await expect(api.newGame()).rejects.toBe('backend error');
  });

  it.each([
    ['resumeGame', () => api.resumeGame()],
    ['idleHint', () => api.idleHint()],
    ['snapshot', () => api.snapshot()],
    ['recordPlayTime', () => api.recordPlayTime(5)],
  ])('%s resolves null when the backend returns null', async (_name, call) => {
    mockIPC(() => null);
    await expect(call()).resolves.toBeNull();
  });
});

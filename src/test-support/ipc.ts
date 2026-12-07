// Shared IPC mock helpers: golden fixtures per command and a call recorder.
import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import hint from '../../protocol/fixtures/hint.json';
import scores from '../../protocol/fixtures/scores.json';
import script from '../../protocol/fixtures/script.json';
import settings from '../../protocol/fixtures/settings.json';
import snapshotGameOver from '../../protocol/fixtures/snapshot-game-over.json';
import snapshotJobComplete from '../../protocol/fixtures/snapshot-job-complete.json';
import snapshotPlaying from '../../protocol/fixtures/snapshot-playing.json';
import swapResult from '../../protocol/fixtures/swap-result.json';
import tipOffResult from '../../protocol/fixtures/tip-off-result.json';

export const fixtures: Record<string, unknown> = {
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

const commandFixture: Record<string, string> = {
  new_game: 'snapshot-playing.json',
  next_job: 'snapshot-playing.json',
  resume_game: 'snapshot-job-complete.json',
  snapshot: 'snapshot-game-over.json',
  record_play_time: 'snapshot-game-over.json',
  swap: 'swap-result.json',
  tip_off: 'tip-off-result.json',
  idle_hint: 'hint.json',
  high_scores: 'scores.json',
  get_settings: 'settings.json',
  set_settings: 'settings.json',
};

export function fixtureFor(cmd: string): unknown {
  const file = commandFixture[cmd];
  if (file === undefined) throw new Error(`no fixture for ${cmd}`);
  return structuredClone(fixtures[file]);
}

export type IpcCall = { cmd: string; args: unknown };
export type IpcOverrides = Record<string, (args: unknown) => unknown>;

export function installIpc(overrides: IpcOverrides = {}): IpcCall[] {
  const calls: IpcCall[] = [];
  mockIPC((cmd, args) => {
    calls.push({ cmd, args });
    const override = overrides[cmd];
    return override ? override(args) : fixtureFor(cmd);
  });
  return calls;
}

export function resetIpc(): void {
  clearMocks();
}

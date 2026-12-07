// The single door between the UI and the Rust backend.
//
// Every backend interaction goes through this module: nothing else in the
// front end imports from `@tauri-apps/api` directly.

import { invoke } from '@tauri-apps/api/core';

export type Color = 'ruby' | 'sapphire' | 'emerald' | 'topaz' | 'amethyst' | 'aquamarine' | 'diamond';
export type StoneKind = 'plain' | 'charged' | 'masterKey';
export type Stone = { color: Color; kind: 'plain' | 'charged' } | { kind: 'masterKey' };
export type Cell = { col: number; row: number };
export type Board = { rows: (Stone | null)[][] };
export type Phase = 'playing' | 'jobComplete' | 'gameOver';
export type Stats = {
  moves: number;
  take: number;
  jobsCompleted: number;
  stonesTaken: number;
  longestChain: number;
  chargedMade: number;
  keysMade: number;
  timePlayedMs: number;
};
export type Snapshot = {
  board: Board;
  phase: Phase;
  seed: number;
  job: number;
  take: number;
  haul: number;
  haulTarget: number;
  stats: Stats;
};
export type ClearCause = 'match' | 'blast' | 'unlock' | 'keys';
export type FallMove = { from: Cell; to: Cell };
export type Step =
  | { kind: 'swap'; a: Cell; b: Cell }
  | { kind: 'revert'; a: Cell; b: Cell }
  | { kind: 'clear'; cause: ClearCause; cells: Cell[] }
  | { kind: 'detonate'; cell: Cell }
  | { kind: 'unlock'; cell: Cell; color: Color }
  | { kind: 'create'; cell: Cell; special: Stone }
  | { kind: 'fall'; moves: FallMove[] }
  | { kind: 'spawn'; cells: Cell[]; colors: Color[] }
  | { kind: 'score'; raw: number; gain: number; take: number; haul: number; chain: number }
  | { kind: 'jobComplete' }
  | { kind: 'gameOver' };
export type Wave = { chain: number; steps: Step[] };
export type MoveScript = { lead: Step[]; waves: Wave[]; tail: Step[]; snapshot: Snapshot };
export type SwapResult = { script: MoveScript; highScoreRank: number | null };
export type TipOffResult = { a: Cell; b: Cell; cost: number; snapshot: Snapshot };
export type Hint = { a: Cell; b: Cell };
export type Motion = 'system' | 'reduced' | 'full';
export type IdleTipOff = 'on' | 'off';
export type Settings = { motion: Motion; idleTipOff: IdleTipOff };
export type ScoreEntry = { take: number; jobsCompleted: number; date: string };

export const api = {
  newGame(): Promise<Snapshot> {
    return invoke<Snapshot>('new_game');
  },
  resumeGame(): Promise<Snapshot | null> {
    return invoke<Snapshot | null>('resume_game');
  },
  swap(a: Cell, b: Cell): Promise<SwapResult> {
    return invoke<SwapResult>('swap', { a, b });
  },
  tipOff(): Promise<TipOffResult> {
    return invoke<TipOffResult>('tip_off');
  },
  idleHint(): Promise<Hint | null> {
    return invoke<Hint | null>('idle_hint');
  },
  nextJob(): Promise<Snapshot> {
    return invoke<Snapshot>('next_job');
  },
  snapshot(): Promise<Snapshot | null> {
    return invoke<Snapshot | null>('snapshot');
  },
  highScores(): Promise<ScoreEntry[]> {
    return invoke<ScoreEntry[]>('high_scores');
  },
  getSettings(): Promise<Settings> {
    return invoke<Settings>('get_settings');
  },
  setSettings(settings: Settings): Promise<Settings> {
    return invoke<Settings>('set_settings', { settings });
  },
  recordPlayTime(seconds: number): Promise<Snapshot | null> {
    return invoke<Snapshot | null>('record_play_time', { seconds });
  },
};

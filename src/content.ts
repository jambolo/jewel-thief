import jobs from './content/jobs.json';
import narration from './content/narration.json';
import procedural from './content/procedural.json';

export type JobText = { title: string; intro: string };

function hash(seed: number, keys: number[]): number {
  const lo = seed % 2 ** 32;
  const hi = Math.floor(seed / 2 ** 32);
  let h = 0x811c9dc5;
  for (const word of [lo, hi, ...keys]) {
    h ^= word >>> 0;
    h = Math.imul(h, 0x01000193);
  }
  h ^= h >>> 16;
  h = Math.imul(h, 0x85ebca6b);
  h ^= h >>> 13;
  h = Math.imul(h, 0xc2b2ae35);
  h ^= h >>> 16;
  return h >>> 0;
}

function pick<T>(items: readonly T[], seed: number, keys: number[]): T {
  return items[hash(seed, keys) % items.length] as T;
}

function clampJob(job: number): number {
  return job < 1 ? 1 : Math.floor(job);
}

export function jobText(seed: number, job: number): JobText {
  const n = clampJob(job);
  const fixed = jobs.jobs[n - 1];
  if (n <= jobs.jobs.length && fixed) {
    return { title: fixed.title, intro: fixed.intro };
  }
  const surname = pick(procedural.surnames, seed, [n, 1]);
  const venue = pick(procedural.venues, seed, [n, 2]);
  const detail = pick(procedural.details, seed, [n, 3]);
  const closer = pick(procedural.closers, seed, [n, 4]);
  return { title: `The ${surname} ${venue}`, intro: `${detail} ${closer}` };
}

export function titleLines(): string[] {
  return [...narration.title];
}

export function jobCompleteLine(seed: number, job: number): string {
  return pick(narration.jobComplete, seed, [clampJob(job), 11]);
}

export function noWayInLine(seed: number, job: number): string {
  return pick(narration.noWayIn, seed, [clampJob(job), 12]);
}

export function bigChainLine(seed: number, job: number, moves: number): string {
  return pick(narration.bigChain, seed, [clampJob(job), moves, 13]);
}

export function highScoresEmptyLine(): string {
  return narration.highScoresEmpty[0] as string;
}

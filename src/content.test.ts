import { describe, expect, it } from 'vitest';
import jobs from './content/jobs.json';
import narration from './content/narration.json';
import procedural from './content/procedural.json';
import { bigChainLine, highScoresEmptyLine, jobCompleteLine, jobText, noWayInLine, titleLines } from './content';

const BANNED = [
  'excellent',
  'awesome',
  'incredible',
  'unbelievable',
  'spectacular',
  'extraordinary',
  'blazing speed',
  'level complete',
  'level up',
  'get ready',
  'game over',
  'welcome back',
  'good job',
  'bejeweled',
  'hyperspace',
  'hypercube',
  'power gem',
  'gemwasher',
  'appraiser',
  'geologist',
  'gemologist',
  'jeweler',
  'polisher',
  'bezelier',
  'etcher',
  'engraver',
  'gemcarver',
  'lapidary',
  'glyptographer',
  'jewelcrafter',
  'journeyman',
  'apprentice',
  'legendary',
  'level',
  'score',
  'combo',
  'cascade',
  'hint',
  'bonus',
  'points',
  'warp',
  'cosmic',
  'galaxy',
  'galactic',
  'nebula',
  'planet',
  'orbit',
  'starship',
  'teleport',
  'gun',
  'pistol',
  'knife',
  'blood',
  'kill',
  'shoot',
  'bezos',
  'musk',
  'zuckerberg',
  'buffett',
  'arnault',
  'branson',
  'rockefeller',
  'rothschild',
  'getty',
  'onassis',
  'vanderbilt',
  'kardashian',
  'rolex',
  'cartier',
  'tiffany',
  'hermes',
  'hermès',
  'gucci',
  'chanel',
  'prada',
  'bulgari',
  'bvlgari',
  'dior',
  'versace',
  'louis vuitton',
  'van cleef',
  'harry winston',
  'de beers',
  'patek philippe',
  'audemars piguet',
  'ferrari',
  'lamborghini',
  'bugatti',
  'rolls-royce',
  'bentley',
  'maserati',
  'porsche',
];

const bannedRes = BANNED.map(
  (t) => new RegExp(`(?<![\\p{L}\\p{N}])${t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![\\p{L}\\p{N}])`, 'iu'),
);

function strings(value: unknown, out: string[] = [], keys: string[] = []): { strs: string[]; keys: string[] } {
  if (typeof value === 'string') out.push(value);
  else if (Array.isArray(value)) value.forEach((v) => strings(v, out, keys));
  else if (value && typeof value === 'object') {
    for (const [k, v] of Object.entries(value)) {
      keys.push(k);
      strings(v, out, keys);
    }
  }
  return { strs: out, keys };
}

function checkString(s: string): void {
  expect(s).not.toMatch(/!/);
  expect(s).not.toMatch(/\p{Extended_Pictographic}/u);
  expect(s).not.toMatch(/\b[A-Z]{2,}\b/);
  for (const re of bannedRes) expect(s).not.toMatch(re);
}

describe('content JSON', () => {
  for (const [name, data] of [
    ['jobs', jobs],
    ['narration', narration],
    ['procedural', procedural],
  ] as const) {
    it(`${name} strings pass copy checks`, () => {
      const { strs, keys } = strings(data);
      expect(strs.length).toBeGreaterThan(0);
      strs.forEach(checkString);
      keys.forEach((k) => expect(k).not.toContain('!'));
    });
  }

  it('jobs.json shape', () => {
    expect(jobs.jobs).toHaveLength(12);
    jobs.jobs.forEach((j, i) => {
      expect(j.job).toBe(i + 1);
      expect(j.title.length).toBeGreaterThan(0);
      expect(j.intro.length).toBeGreaterThan(0);
      expect(j.title.endsWith('.')).toBe(false);
      expect(j.intro.endsWith('.')).toBe(true);
    });
    expect(jobs.jobs[2]).toEqual({
      job: 3,
      title: 'The Hargreave estate',
      intro: 'Twelve cameras, two dogs, and a wine cellar insured for more than the house.',
    });
    expect(jobs.jobs[6]).toEqual({ job: 7, title: 'A penthouse with a panic room', intro: 'Nobody up here panics.' });
    expect(jobs.jobs[11]).toEqual({
      job: 12,
      title: 'Superyacht, international waters',
      intro: 'No police. No witnesses. No hurry.',
    });
  });

  it('narration.json shape', () => {
    expect(narration.title.length).toBeGreaterThanOrEqual(6);
    expect(narration.title.slice(0, 3)).toEqual([
      "Sweet dreams. I'll let myself in.",
      'Somewhere, a man is very sure of his alarm system.',
      "Tonight's dress code: black.",
    ]);
    expect(narration.jobComplete.length).toBeGreaterThanOrEqual(6);
    expect(narration.jobComplete).toContain('In. Out. A card on the pillow.');
    expect(narration.jobComplete).toContain("They'll notice at breakfast.");
    expect(narration.noWayIn.length).toBeGreaterThanOrEqual(5);
    expect(narration.noWayIn).toContain('Nothing moves. Time to walk away.');
    expect(narration.noWayIn).toContain('The good thief knows when to leave.');
    expect(narration.bigChain.length).toBeGreaterThanOrEqual(5);
    expect(narration.bigChain).toContain('Careless. Lovely.');
    expect(narration.bigChain).toContain('One thing leads to another.');
    expect(narration.highScoresEmpty.length).toBeGreaterThanOrEqual(1);
    for (const lines of Object.values(narration)) lines.forEach((l) => expect(l.endsWith('.')).toBe(true));
  });

  it('procedural.json shape', () => {
    expect(procedural.surnames.length).toBeGreaterThanOrEqual(20);
    expect(procedural.venues.length).toBeGreaterThanOrEqual(12);
    expect(procedural.details.length).toBeGreaterThanOrEqual(20);
    expect(procedural.closers.length).toBeGreaterThanOrEqual(12);
    procedural.details.forEach((d) => expect(d.endsWith('.')).toBe(true));
    procedural.closers.forEach((c) => expect(c.endsWith('.')).toBe(true));
  });
});

describe('content selection', () => {
  const range = (a: number, b: number) => Array.from({ length: b - a + 1 }, (_, i) => a + i);

  it('generated jobs are clean and deterministic', () => {
    const titles = new Set<string>();
    for (const n of range(13, 40)) {
      const t = jobText(7, n);
      checkString(t.title);
      checkString(t.intro);
      expect(t.intro.endsWith('.')).toBe(true);
      expect(jobText(7, n)).toEqual(t);
      titles.add(t.title);
    }
    expect(titles.size).toBeGreaterThanOrEqual(10);
  });

  it('hashes the high word of the seed', () => {
    const a = range(13, 40).map((n) => jobText(7, n));
    const b = range(13, 40).map((n) => jobText(2 ** 32 + 7, n));
    expect(a).not.toEqual(b);
  });

  it('fixed jobs ignore the seed', () => {
    for (const n of range(1, 12)) {
      const entry = jobs.jobs[n - 1]!;
      for (const seed of [0, 7, 2 ** 40 + 3]) {
        expect(jobText(seed, n)).toEqual({ title: entry.title, intro: entry.intro });
      }
    }
    expect(jobText(5, 0)).toEqual(jobText(5, 1));
  });

  it('narration picks are deterministic members with variety', () => {
    const kinds: [string, (s: number) => string, string[]][] = [
      ['jobComplete', (s) => jobCompleteLine(s, 2), narration.jobComplete],
      ['noWayIn', (s) => noWayInLine(s, 2), narration.noWayIn],
      ['bigChain', (s) => bigChainLine(s, 2, 9), narration.bigChain],
    ];
    for (const [, fn, arr] of kinds) {
      const seen = new Set<string>();
      for (const s of range(1, 50)) {
        const line = fn(s);
        expect(fn(s)).toBe(line);
        expect(arr).toContain(line);
        seen.add(line);
      }
      expect(seen.size).toBeGreaterThanOrEqual(2);
    }
  });

  it('title and empty-list lines', () => {
    expect(titleLines()[0]).toBe("Sweet dreams. I'll let myself in.");
    expect(titleLines()).toEqual(narration.title);
    expect(highScoresEmptyLine()).toBe(narration.highScoresEmpty[0]);
  });
});

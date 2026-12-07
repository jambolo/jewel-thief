import type { Board, Cell, Color, Stone } from './api';
import rubyUrl from './assets/gems/ruby.svg';
import sapphireUrl from './assets/gems/sapphire.svg';
import emeraldUrl from './assets/gems/emerald.svg';
import topazUrl from './assets/gems/topaz.svg';
import amethystUrl from './assets/gems/amethyst.svg';
import aquamarineUrl from './assets/gems/aquamarine.svg';
import diamondUrl from './assets/gems/diamond.svg';
import masterKeyUrl from './assets/master-key.svg';

const GEM_URLS: Record<Color, string> = {
  ruby: rubyUrl,
  sapphire: sapphireUrl,
  emerald: emeraldUrl,
  topaz: topazUrl,
  amethyst: amethystUrl,
  aquamarine: aquamarineUrl,
  diamond: diamondUrl,
};

let frame: HTMLElement | null = null;
let board: HTMLElement | null = null;
let stones: HTMLElement | null = null;
let overlay: HTMLElement | null = null;

/** Mounts the board DOM into parent, replacing any previous board. */
export function mountBoard(parent: HTMLElement): HTMLElement {
  unmountBoard();
  const f = document.createElement('div');
  f.className = 'jt-frame jt-chamfer';
  const b = document.createElement('div');
  b.className = 'jt-board';
  b.setAttribute('tabindex', '0');
  b.setAttribute('aria-label', 'Board');
  const s = document.createElement('div');
  s.className = 'jt-stones';
  const o = document.createElement('div');
  o.className = 'jt-overlay';
  b.append(s, o);
  f.append(b);
  parent.append(f);
  frame = f;
  board = b;
  stones = s;
  overlay = o;
  return f;
}

/** Removes the board and clears state. */
export function unmountBoard(): void {
  frame?.remove();
  frame = null;
  board = null;
  stones = null;
  overlay = null;
}

/** The .jt-board element, or null when not mounted. */
export function boardElement(): HTMLElement | null {
  return board;
}

function setCell(el: HTMLElement, cell: Cell): void {
  el.style.setProperty('--col', String(cell.col));
  el.style.setProperty('--row', String(cell.row));
}

function describe(stone: Stone): string {
  if (stone.kind === 'masterKey') return 'Master key';
  const name = stone.color.charAt(0).toUpperCase() + stone.color.slice(1);
  return stone.kind === 'charged' ? `Charged ${stone.color}` : name;
}

/** Builds (without inserting) a stone element. */
export function stoneElement(stone: Stone, cell: Cell): HTMLElement {
  const el = document.createElement('div');
  el.setAttribute('class', 'jt-stone');
  el.setAttribute('data-col', String(cell.col));
  el.setAttribute('data-row', String(cell.row));
  el.setAttribute('data-kind', stone.kind);
  if (stone.kind !== 'masterKey') el.setAttribute('data-color', stone.color);
  el.setAttribute('role', 'img');
  el.setAttribute('aria-label', describe(stone));
  setCell(el, cell);
  const img = document.createElement('img');
  img.className = 'jt-gem';
  img.setAttribute('src', stone.kind === 'masterKey' ? masterKeyUrl : GEM_URLS[stone.color]);
  img.setAttribute('alt', '');
  img.setAttribute('draggable', 'false');
  el.append(img);
  if (stone.kind === 'charged') {
    const charge = document.createElement('span');
    charge.className = 'jt-charge';
    charge.setAttribute('aria-hidden', 'true');
    el.append(charge);
  }
  return el;
}

/** Replaces all stones from the board state. */
export function renderBoard(state: Board): void {
  if (!stones) throw new Error('board not mounted');
  const els: HTMLElement[] = [];
  state.rows.forEach((row, r) => {
    row.forEach((stone, c) => {
      if (stone) els.push(stoneElement(stone, { col: c, row: r }));
    });
  });
  stones.replaceChildren(...els);
}

/** The stone element at a cell, if any. */
export function stoneAt(cell: Cell): HTMLElement | null {
  if (!stones) return null;
  for (const el of Array.from(stones.children)) {
    if (el.getAttribute('data-col') === String(cell.col) && el.getAttribute('data-row') === String(cell.row)) {
      return el as HTMLElement;
    }
  }
  return null;
}

/** Moves a stone element to a new cell. */
export function moveStone(el: HTMLElement, to: Cell): void {
  el.setAttribute('data-col', String(to.col));
  el.setAttribute('data-row', String(to.row));
  setCell(el, to);
}

/** Builds a stone and appends it to the stones layer. */
export function createStone(stone: Stone, cell: Cell): HTMLElement {
  const el = stoneElement(stone, cell);
  stones?.append(el);
  return el;
}

/** Removes a stone element. */
export function removeStone(el: HTMLElement): void {
  el.remove();
}

function overlayElement(cls: string, cell: Cell): HTMLElement {
  const el = document.createElement('div');
  el.className = cls;
  el.setAttribute('data-col', String(cell.col));
  el.setAttribute('data-row', String(cell.row));
  el.setAttribute('aria-hidden', 'true');
  setCell(el, cell);
  return el;
}

function clearClass(cls: string): void {
  overlay?.querySelectorAll(`.${cls}`).forEach((e) => e.remove());
}

function showSingle(cls: string, cell: Cell | null): void {
  if (!overlay) return;
  clearClass(cls);
  if (cell) overlay.append(overlayElement(cls, cell));
}

/** Shows (or clears with null) the selection marker. */
export function showSelection(cell: Cell | null): void {
  showSingle('jt-selection', cell);
}

/** Shows (or clears with null) the focus cursor. */
export function showCursor(cell: Cell | null): void {
  showSingle('jt-cursor', cell);
}

/** Highlights a hinted swap pair. */
export function showHint(a: Cell, b: Cell): void {
  if (!overlay) return;
  clearClass('jt-hint');
  overlay.append(overlayElement('jt-hint', a), overlayElement('jt-hint', b));
}

/** Removes hint highlights. */
export function clearHint(): void {
  clearClass('jt-hint');
}

/** Adds one flare per cell and returns them for the caller to animate. */
export function flare(cells: Cell[]): HTMLElement[] {
  if (!overlay) return [];
  const els = cells.map((c) => overlayElement('jt-flare', c));
  overlay.append(...els);
  return els;
}

/** Empties the overlay. */
export function clearOverlay(): void {
  overlay?.replaceChildren();
}

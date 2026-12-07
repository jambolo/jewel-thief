import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import snapshot from '../protocol/fixtures/snapshot-playing.json';
import type { Board } from './api';
import {
  boardElement,
  clearHint,
  clearOverlay,
  createStone,
  flare,
  mountBoard,
  moveStone,
  removeStone,
  renderBoard,
  showCursor,
  showHint,
  showSelection,
  stoneAt,
  stoneElement,
  unmountBoard,
} from './board';

const board = snapshot.board as Board;
let host: HTMLElement;

function stonesHtml(): string {
  return boardElement()!.querySelector('.jt-stones')!.innerHTML;
}

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  mountBoard(host);
});

afterEach(() => {
  unmountBoard();
  host.remove();
});

describe('mount', () => {
  it('builds the frame structure', () => {
    const frame = host.firstElementChild as HTMLElement;
    expect(frame.classList.contains('jt-frame')).toBe(true);
    expect(frame.classList.contains('jt-chamfer')).toBe(true);
    const b = boardElement()!;
    expect(b.getAttribute('tabindex')).toBe('0');
    expect(b.getAttribute('aria-label')).toBe('Board');
    expect(Array.from(b.children).map((c) => c.className)).toEqual(['jt-stones', 'jt-overlay']);
  });

  it('unmounts the previous board on remount', () => {
    mountBoard(host);
    expect(host.querySelectorAll('.jt-board').length).toBe(1);
    unmountBoard();
    expect(boardElement()).toBeNull();
  });

  it('renderBoard before mount throws', () => {
    unmountBoard();
    expect(() => renderBoard(board)).toThrow('board not mounted');
  });
});

describe('renderBoard', () => {
  it('renders 64 stones row-major', () => {
    renderBoard(board);
    const els = Array.from(boardElement()!.querySelectorAll('.jt-stone'));
    expect(els.length).toBe(64);
    els.forEach((el, i) => {
      expect(el.getAttribute('data-col')).toBe(String(i % 8));
      expect(el.getAttribute('data-row')).toBe(String(Math.floor(i / 8)));
    });
  });

  it('is idempotent', () => {
    renderBoard(board);
    const first = stonesHtml();
    renderBoard(board);
    expect(stonesHtml()).toBe(first);
  });

  it('resets state after moves and removals', () => {
    renderBoard(board);
    const fresh = stonesHtml();
    moveStone(stoneAt({ col: 2, row: 2 })!, { col: 5, row: 5 });
    removeStone(stoneAt({ col: 3, row: 3 })!);
    renderBoard(board);
    expect(stonesHtml()).toBe(fresh);
  });

  it('renders a charged stone', () => {
    renderBoard(board);
    const el = stoneAt({ col: 0, row: 0 })!;
    expect(el.getAttribute('data-kind')).toBe('charged');
    expect(el.getAttribute('data-color')).toBe('ruby');
    expect(el.getAttribute('aria-label')).toBe('Charged ruby');
    expect(el.children.length).toBe(2);
    const img = el.children[0] as HTMLImageElement;
    expect(img.className).toBe('jt-gem');
    expect(img.getAttribute('src')).toContain('ruby.svg');
    expect(img.getAttribute('alt')).toBe('');
    expect(img.getAttribute('draggable')).toBe('false');
    expect(el.children[1].tagName).toBe('SPAN');
    expect(el.children[1].className).toBe('jt-charge');
  });

  it('renders a master key', () => {
    renderBoard(board);
    const el = stoneAt({ col: 1, row: 0 })!;
    expect(el.hasAttribute('data-color')).toBe(false);
    expect(el.getAttribute('data-kind')).toBe('masterKey');
    expect(el.getAttribute('aria-label')).toBe('Master key');
    expect(el.children.length).toBe(1);
    expect(el.children[0].getAttribute('src')).toContain('master-key.svg');
  });

  it('plain stone attribute order and style', () => {
    renderBoard(board);
    const el = stoneAt({ col: 3, row: 4 })!;
    expect(el.getAttributeNames()).toEqual([
      'class',
      'data-col',
      'data-row',
      'data-kind',
      'data-color',
      'role',
      'aria-label',
      'style',
    ]);
    expect(el.style.getPropertyValue('--col')).toBe('3');
    expect(el.style.getPropertyValue('--row')).toBe('4');
  });

  it('skips null cells', () => {
    const rows = board.rows.map((r) => r.slice());
    rows[2][2] = null;
    rows[5][6] = null;
    renderBoard({ rows });
    expect(boardElement()!.querySelectorAll('.jt-stone').length).toBe(62);
    expect(stoneAt({ col: 2, row: 2 })).toBeNull();
  });
});

describe('stone helpers', () => {
  it('stoneElement works unmounted', () => {
    unmountBoard();
    const el = stoneElement({ color: 'ruby', kind: 'plain' }, { col: 3, row: 0 });
    expect(el.outerHTML).toBe(
      '<div class="jt-stone" data-col="3" data-row="0" data-kind="plain" data-color="ruby" role="img" aria-label="Ruby" style="--col: 3; --row: 0;"><img class="jt-gem" src="/src/assets/gems/ruby.svg" alt="" draggable="false"></div>',
    );
  });

  it('stoneAt, moveStone, createStone, removeStone', () => {
    renderBoard(board);
    const el = stoneAt({ col: 4, row: 4 })!;
    expect(el).not.toBeNull();
    moveStone(el, { col: 6, row: 1 });
    expect(el.getAttribute('data-col')).toBe('6');
    expect(el.getAttribute('data-row')).toBe('1');
    expect(el.style.getPropertyValue('--col')).toBe('6');
    expect(el.style.getPropertyValue('--row')).toBe('1');
    removeStone(el);
    expect(boardElement()!.querySelectorAll('.jt-stone').length).toBe(63);
    const made = createStone({ color: 'topaz', kind: 'plain' }, { col: 4, row: 4 });
    expect(made.parentElement!.className).toBe('jt-stones');
    expect(stoneAt({ col: 4, row: 4 })).toBe(made);
    expect(stoneAt({ col: 4, row: 4 })!.getAttribute('aria-label')).toBe('Topaz');
  });
});

describe('overlay', () => {
  const overlay = () => boardElement()!.querySelector('.jt-overlay')!;

  it('selection and cursor replace and clear', () => {
    showSelection({ col: 1, row: 1 });
    showSelection({ col: 2, row: 2 });
    expect(overlay().querySelectorAll('.jt-selection').length).toBe(1);
    expect(overlay().querySelector('.jt-selection')!.getAttribute('data-col')).toBe('2');
    showSelection(null);
    expect(overlay().querySelectorAll('.jt-selection').length).toBe(0);
    showCursor({ col: 0, row: 0 });
    showCursor({ col: 5, row: 6 });
    const cur = overlay().querySelectorAll('.jt-cursor');
    expect(cur.length).toBe(1);
    expect(cur[0].getAttribute('data-row')).toBe('6');
    expect(cur[0].getAttribute('aria-hidden')).toBe('true');
    showCursor(null);
    expect(overlay().querySelectorAll('.jt-cursor').length).toBe(0);
  });

  it('hints', () => {
    showHint({ col: 2, row: 3 }, { col: 3, row: 3 });
    showHint({ col: 2, row: 3 }, { col: 3, row: 3 });
    const hints = overlay().querySelectorAll('.jt-hint');
    expect(hints.length).toBe(2);
    expect(hints[0].getAttribute('data-col')).toBe('2');
    expect(hints[1].getAttribute('data-col')).toBe('3');
    clearHint();
    expect(overlay().querySelectorAll('.jt-hint').length).toBe(0);
  });

  it('flare returns overlay elements and clearOverlay empties', () => {
    const els = flare([
      { col: 0, row: 0 },
      { col: 1, row: 0 },
    ]);
    expect(els.length).toBe(2);
    els.forEach((e) => expect(e.parentElement).toBe(overlay()));
    expect(els[0].className).toBe('jt-flare');
    clearOverlay();
    expect(overlay().children.length).toBe(0);
  });

  it('never changes stones', () => {
    renderBoard(board);
    const before = stonesHtml();
    showSelection({ col: 1, row: 1 });
    showCursor({ col: 2, row: 2 });
    showHint({ col: 2, row: 3 }, { col: 3, row: 3 });
    flare([{ col: 0, row: 0 }]);
    clearHint();
    clearOverlay();
    expect(stonesHtml()).toBe(before);
  });

  it('is a no-op when unmounted', () => {
    unmountBoard();
    showSelection({ col: 1, row: 1 });
    expect(flare([{ col: 0, row: 0 }])).toEqual([]);
    expect(stoneAt({ col: 0, row: 0 })).toBeNull();
  });
});

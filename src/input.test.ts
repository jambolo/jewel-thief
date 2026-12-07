import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Snapshot } from './api';
import { boardElement, mountBoard, renderBoard, unmountBoard } from './board';
import { attachInput, type InputController } from './input';
import { fixtures } from './test-support/ipc';

let board: HTMLElement;
let ctl: InputController;
let locked = false;
const onSwap = vi.fn();
const onTipOff = vi.fn();
const onActivity = vi.fn();

function stone(c: number, r: number): Element {
  return board.querySelector(`.jt-stone[data-col="${c}"][data-row="${r}"]`)!;
}

function ptr(type: string, target: Element, x = 0, y = 0): void {
  const init = { bubbles: true, clientX: x, clientY: y, pointerId: 1 };
  const ev = typeof PointerEvent === 'function' ? new PointerEvent(type, init) : new MouseEvent(type, init);
  target.dispatchEvent(ev);
}

function key(k: string, target: EventTarget = board): KeyboardEvent {
  const ev = new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true });
  target.dispatchEvent(ev);
  return ev;
}

function click(c: number, r: number): void {
  ptr('pointerdown', stone(c, r), 50, 50);
  ptr('pointerup', board, 50, 50);
}

function sel(): { col: string | null; row: string | null } | null {
  const el = board.querySelector('.jt-overlay .jt-selection');
  return el ? { col: el.getAttribute('data-col'), row: el.getAttribute('data-row') } : null;
}

function cur(): { col: string | null; row: string | null } | null {
  const el = board.querySelector('.jt-overlay .jt-cursor');
  return el ? { col: el.getAttribute('data-col'), row: el.getAttribute('data-row') } : null;
}

beforeEach(() => {
  locked = false;
  onSwap.mockClear();
  onTipOff.mockClear();
  onActivity.mockClear();
  mountBoard(document.body);
  renderBoard((fixtures['snapshot-playing.json'] as Snapshot).board);
  board = boardElement()!;
  ctl = attachInput(board, { isLocked: () => locked, onSwap, onTipOff, onActivity });
});

afterEach(() => {
  ctl.detach();
  unmountBoard();
});

describe('pointer', () => {
  it('click then adjacent click swaps and clears selection', () => {
    click(2, 3);
    expect(sel()).toEqual({ col: '2', row: '3' });
    click(3, 3);
    expect(onSwap).toHaveBeenCalledTimes(1);
    expect(onSwap).toHaveBeenCalledWith({ col: 2, row: 3 }, { col: 3, row: 3 });
    expect(sel()).toBeNull();
  });

  it('click on a non-adjacent cell moves selection', () => {
    click(2, 3);
    click(5, 5);
    expect(onSwap).not.toHaveBeenCalled();
    expect(sel()).toEqual({ col: '5', row: '5' });
  });

  it('click twice deselects', () => {
    click(2, 3);
    click(2, 3);
    expect(sel()).toBeNull();
  });

  it('drag past threshold swaps once', () => {
    ptr('pointerdown', stone(2, 3), 100, 100);
    ptr('pointermove', board, 120, 104);
    ptr('pointermove', board, 140, 104);
    ptr('pointerup', board, 140, 104);
    expect(onSwap).toHaveBeenCalledTimes(1);
    expect(onSwap).toHaveBeenCalledWith({ col: 2, row: 3 }, { col: 3, row: 3 });
  });

  it('short drag is treated as click', () => {
    ptr('pointerdown', stone(2, 3), 100, 100);
    ptr('pointermove', board, 110, 100);
    ptr('pointerup', board, 110, 100);
    expect(onSwap).not.toHaveBeenCalled();
    expect(sel()).toEqual({ col: '2', row: '3' });
  });

  it('drag off the board does nothing', () => {
    ptr('pointerdown', stone(7, 0), 100, 100);
    ptr('pointermove', board, 140, 100);
    ptr('pointerup', board, 140, 100);
    expect(onSwap).not.toHaveBeenCalled();
    expect(sel()).toBeNull();
  });
});

describe('keyboard', () => {
  it('focus shows cursor at origin', () => {
    board.focus();
    expect(cur()).toEqual({ col: '0', row: '0' });
  });

  it('arrows move cursor clamped', () => {
    board.focus();
    key('ArrowLeft');
    expect(cur()).toEqual({ col: '0', row: '0' });
    key('ArrowRight');
    expect(cur()).toEqual({ col: '1', row: '0' });
  });

  it('Enter then arrow swaps', () => {
    board.focus();
    key('Enter');
    expect(sel()).toEqual({ col: '0', row: '0' });
    key('ArrowRight');
    expect(onSwap).toHaveBeenCalledWith({ col: 0, row: 0 }, { col: 1, row: 0 });
    expect(sel()).toBeNull();
  });

  it('Space selects', () => {
    board.focus();
    key(' ');
    expect(sel()).toEqual({ col: '0', row: '0' });
  });

  it('Escape clears selection', () => {
    board.focus();
    key('Enter');
    key('Escape');
    expect(sel()).toBeNull();
  });
});

describe('locked, tip-off, activity, detach', () => {
  it('locked ignores clicks and keys', () => {
    locked = true;
    click(2, 3);
    click(3, 3);
    board.focus();
    key('Enter');
    key('ArrowRight');
    expect(onSwap).not.toHaveBeenCalled();
    expect(sel()).toBeNull();
    expect(cur()).toEqual({ col: '0', row: '0' });
  });

  it('H on document calls onTipOff and prevents default', () => {
    const ev = key('H', document);
    expect(onTipOff).toHaveBeenCalledTimes(1);
    expect(ev.defaultPrevented).toBe(true);
  });

  it('reports activity', () => {
    ptr('pointerdown', stone(1, 1));
    expect(onActivity).toHaveBeenCalledTimes(1);
    key('x');
    expect(onActivity).toHaveBeenCalledTimes(2);
  });

  it('calls no handler after detach', () => {
    ctl.detach();
    click(2, 3);
    click(3, 3);
    key('h', document);
    expect(onSwap).not.toHaveBeenCalled();
    expect(onTipOff).not.toHaveBeenCalled();
    expect(onActivity).not.toHaveBeenCalled();
  });
});

import type { Cell } from './api';
import { showCursor, showSelection } from './board';

export const DRAG_THRESHOLD_PX = 16;

export type InputHandlers = { isLocked(): boolean; onSwap(a: Cell, b: Cell): void; onTipOff(): void; onActivity(): void };
export type InputController = { detach(): void; clearSelection(): void };

type Gesture = { cell: Cell; x: number; y: number; passed: boolean };

const SIZE = 8;

function onBoard(c: Cell): boolean {
  return c.col >= 0 && c.col < SIZE && c.row >= 0 && c.row < SIZE;
}

function same(a: Cell, b: Cell): boolean {
  return a.col === b.col && a.row === b.row;
}

function adjacent(a: Cell, b: Cell): boolean {
  return Math.abs(a.col - b.col) + Math.abs(a.row - b.row) === 1;
}

export function attachInput(board: HTMLElement, handlers: InputHandlers): InputController {
  let selected: Cell | null = null;
  let cursor: Cell = { col: 0, row: 0 };
  let cursorVisible = false;
  let gesture: Gesture | null = null;

  const setSelected = (c: Cell | null): void => {
    selected = c;
    showSelection(c);
  };

  const swap = (a: Cell, b: Cell): void => {
    setSelected(null);
    handlers.onSwap(a, b);
  };

  const moveCursor = (c: Cell): void => {
    cursor = c;
    if (cursorVisible) showCursor(cursor);
  };

  // Shared select / deselect / swap / re-select logic for a target cell.
  const activate = (c: Cell): void => {
    if (selected === null) setSelected(c);
    else if (same(selected, c)) setSelected(null);
    else if (adjacent(selected, c)) swap(selected, c);
    else setSelected(c);
  };

  const onActivityEvent = (): void => handlers.onActivity();

  const onDocKeyDown = (e: KeyboardEvent): void => {
    if (e.key === 'h' || e.key === 'H') {
      e.preventDefault();
      handlers.onTipOff();
    }
  };

  const onPointerDown = (e: PointerEvent): void => {
    if (handlers.isLocked()) return;
    if (!(e.target instanceof Element)) return;
    const stone = e.target.closest('.jt-stone');
    if (!stone) return;
    const col = Number(stone.getAttribute('data-col'));
    const row = Number(stone.getAttribute('data-row'));
    gesture = { cell: { col, row }, x: e.clientX, y: e.clientY, passed: false };
    if (typeof board.setPointerCapture === 'function') {
      try {
        board.setPointerCapture(e.pointerId);
      } catch {
        // capture is best-effort
      }
    }
  };

  const onPointerMove = (e: PointerEvent): void => {
    if (!gesture || gesture.passed || handlers.isLocked()) return;
    const dx = e.clientX - gesture.x;
    const dy = e.clientY - gesture.y;
    if (Math.max(Math.abs(dx), Math.abs(dy)) < DRAG_THRESHOLD_PX) return;
    gesture.passed = true;
    const from = gesture.cell;
    const neighbor: Cell =
      Math.abs(dx) >= Math.abs(dy)
        ? { col: from.col + (dx > 0 ? 1 : -1), row: from.row }
        : { col: from.col, row: from.row + (dy > 0 ? 1 : -1) };
    if (!onBoard(neighbor)) return;
    swap(from, neighbor);
  };

  const onPointerUp = (): void => {
    const g = gesture;
    gesture = null;
    if (!g || g.passed || handlers.isLocked()) return;
    activate(g.cell);
    moveCursor(g.cell);
  };

  const onPointerCancel = (): void => {
    gesture = null;
  };

  const onFocus = (): void => {
    cursorVisible = true;
    showCursor(cursor);
  };

  const onBlur = (): void => {
    cursorVisible = false;
    showCursor(null);
  };

  const arrows: Record<string, Cell> = {
    ArrowUp: { col: 0, row: -1 },
    ArrowDown: { col: 0, row: 1 },
    ArrowLeft: { col: -1, row: 0 },
    ArrowRight: { col: 1, row: 0 },
  };

  const onKeyDown = (e: KeyboardEvent): void => {
    if (handlers.isLocked()) return;
    const d = arrows[e.key];
    if (d) {
      e.preventDefault();
      if (selected) {
        const n = { col: selected.col + d.col, row: selected.row + d.row };
        if (onBoard(n)) swap(selected, n);
      } else {
        moveCursor({
          col: Math.min(SIZE - 1, Math.max(0, cursor.col + d.col)),
          row: Math.min(SIZE - 1, Math.max(0, cursor.row + d.row)),
        });
      }
    } else if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      activate(cursor);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      setSelected(null);
    }
  };

  document.addEventListener('pointerdown', onActivityEvent, true);
  document.addEventListener('keydown', onActivityEvent, true);
  document.addEventListener('keydown', onDocKeyDown);
  board.addEventListener('pointerdown', onPointerDown);
  board.addEventListener('pointermove', onPointerMove);
  board.addEventListener('pointerup', onPointerUp);
  board.addEventListener('pointercancel', onPointerCancel);
  board.addEventListener('keydown', onKeyDown);
  board.addEventListener('focus', onFocus);
  board.addEventListener('blur', onBlur);

  return {
    detach(): void {
      document.removeEventListener('pointerdown', onActivityEvent, true);
      document.removeEventListener('keydown', onActivityEvent, true);
      document.removeEventListener('keydown', onDocKeyDown);
      board.removeEventListener('pointerdown', onPointerDown);
      board.removeEventListener('pointermove', onPointerMove);
      board.removeEventListener('pointerup', onPointerUp);
      board.removeEventListener('pointercancel', onPointerCancel);
      board.removeEventListener('keydown', onKeyDown);
      board.removeEventListener('focus', onFocus);
      board.removeEventListener('blur', onBlur);
      gesture = null;
      selected = null;
      showSelection(null);
      showCursor(null);
    },
    clearSelection(): void {
      setSelected(null);
    },
  };
}

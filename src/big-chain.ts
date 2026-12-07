import './big-chain.css';
import { DURATION, EASE_REVEAL, play, type MotionMode } from './motion';

export const BIG_CHAIN_MS = 2400;

let overlay: HTMLElement | null = null;
let timer: ReturnType<typeof setTimeout> | null = null;

export function clearBigChain(): void {
  if (timer !== null) {
    clearTimeout(timer);
    timer = null;
  }
  if (overlay) {
    overlay.remove();
    overlay = null;
  }
}

export function showBigChain(board: HTMLElement, line: string, motion: MotionMode): void {
  clearBigChain();
  const el = document.createElement('div');
  el.className = 'jt-big-chain';
  el.setAttribute('data-big-chain', '');
  el.setAttribute('aria-live', 'polite');
  const p = document.createElement('p');
  p.className = 'jt-narration';
  p.textContent = line;
  el.appendChild(p);
  board.appendChild(el);
  overlay = el;
  if (motion === 'full') {
    void play(el, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.slow, easing: EASE_REVEAL });
  }
  timer = setTimeout(clearBigChain, BIG_CHAIN_MS);
}

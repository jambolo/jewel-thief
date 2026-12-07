import type { Motion } from './api';

export type MotionMode = 'full' | 'reduced';

// Durations in ms; mirror brand tokens --jt-dur-*.
export const DURATION = { quick: 120, base: 240, slow: 480 } as const;

// Mirror --jt-ease-stealth / --jt-ease-reveal.
export const EASE_STEALTH = 'cubic-bezier(0.2, 0, 0, 1)';
export const EASE_REVEAL = 'cubic-bezier(0.4, 0, 0.2, 1)';

// Resolve the user's motion setting to a concrete mode.
export function resolveMotion(setting: Motion): MotionMode {
  if (setting === 'reduced') return 'reduced';
  if (setting === 'full') return 'full';
  return window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ? 'reduced' : 'full';
}

function isAbortError(e: unknown): boolean {
  return typeof e === 'object' && e !== null && 'name' in e && e.name === 'AbortError';
}

// Single WAAPI wrapper; resolves when finished or cancelled.
export async function play(
  el: Element,
  keyframes: Keyframe[] | PropertyIndexedKeyframes,
  options: KeyframeAnimationOptions,
): Promise<void> {
  if (typeof el.animate !== 'function') return;
  const anim = el.animate(keyframes, { ...options, easing: options.easing ?? EASE_STEALTH });
  try {
    await anim.finished;
  } catch (e) {
    if (!isAbortError(e)) throw e;
  }
}

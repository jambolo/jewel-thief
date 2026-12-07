// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { EASE_REVEAL, EASE_STEALTH, play, resolveMotion } from './motion';

afterEach(() => {
  vi.unstubAllGlobals();
  delete (Element.prototype as Partial<Element>).animate;
});

function stubMatchMedia(matches: boolean): void {
  vi.stubGlobal('matchMedia', (q: string) => ({ matches, media: q }));
}

function stubAnimate(finished: Promise<unknown>): Array<[unknown, KeyframeAnimationOptions]> {
  const calls: Array<[unknown, KeyframeAnimationOptions]> = [];
  Element.prototype.animate = function (keyframes: unknown, options?: unknown): Animation {
    calls.push([keyframes, options as KeyframeAnimationOptions]);
    return { finished, cancel() {} } as unknown as Animation;
  } as unknown as Element['animate'];
  return calls;
}

describe('resolveMotion', () => {
  it('returns reduced for reduced', () => {
    expect(resolveMotion('reduced')).toBe('reduced');
  });
  it('returns full for full', () => {
    expect(resolveMotion('full')).toBe('full');
  });
  it('system without matchMedia is full', () => {
    vi.stubGlobal('matchMedia', undefined);
    expect(resolveMotion('system')).toBe('full');
  });
  it('system matching is reduced', () => {
    stubMatchMedia(true);
    expect(resolveMotion('system')).toBe('reduced');
  });
  it('system not matching is full', () => {
    stubMatchMedia(false);
    expect(resolveMotion('system')).toBe('full');
  });
});

describe('play', () => {
  it('resolves immediately without animate', async () => {
    await expect(play(document.createElement('div'), [{ opacity: 0 }], { duration: 10 })).resolves.toBeUndefined();
  });
  it('passes keyframes and options and defaults easing', async () => {
    const calls = stubAnimate(Promise.resolve());
    const kf = [{ opacity: 0 }, { opacity: 1 }];
    await play(document.createElement('div'), kf, { duration: 120 });
    expect(calls).toHaveLength(1);
    expect(calls[0]?.[0]).toBe(kf);
    expect(calls[0]?.[1]).toEqual({ duration: 120, easing: EASE_STEALTH });
  });
  it('keeps explicit easing', async () => {
    const calls = stubAnimate(Promise.resolve());
    await play(document.createElement('div'), [{ opacity: 0 }], { duration: 120, easing: EASE_REVEAL });
    expect(calls[0]?.[1].easing).toBe(EASE_REVEAL);
  });
  it('resolves on AbortError', async () => {
    stubAnimate(Promise.reject({ name: 'AbortError' }));
    await expect(play(document.createElement('div'), [], { duration: 1 })).resolves.toBeUndefined();
  });
  it('rejects on other errors', async () => {
    stubAnimate(Promise.reject(new Error('boom')));
    await expect(play(document.createElement('div'), [], { duration: 1 })).rejects.toThrow('boom');
  });
});

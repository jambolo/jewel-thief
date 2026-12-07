// Web Animations API stub for jsdom, which lacks Element.prototype.animate.
export type AnimateCall = {
  el: Element;
  keyframes: Keyframe[] | PropertyIndexedKeyframes | null;
  options: number | KeyframeAnimationOptions | undefined;
};

export function stubAnimate(): { calls: AnimateCall[]; restore(): void } {
  const calls: AnimateCall[] = [];
  const original = Object.getOwnPropertyDescriptor(Element.prototype, 'animate');
  Object.defineProperty(Element.prototype, 'animate', {
    configurable: true,
    writable: true,
    value: function (
      this: Element,
      keyframes: Keyframe[] | PropertyIndexedKeyframes | null,
      options?: number | KeyframeAnimationOptions,
    ): Animation {
      calls.push({ el: this, keyframes, options });
      return { finished: Promise.resolve(), cancel() {} } as unknown as Animation;
    },
  });
  return {
    calls,
    restore() {
      if (original) Object.defineProperty(Element.prototype, 'animate', original);
      else delete (Element.prototype as unknown as Record<string, unknown>).animate;
    },
  };
}

const IGNORED = new Set(['offset', 'easing', 'composite']);

export function animatedProperties(calls: AnimateCall[]): string[] {
  const props = new Set<string>();
  for (const { keyframes } of calls) {
    if (!keyframes) continue;
    const frames = Array.isArray(keyframes) ? keyframes : [keyframes];
    for (const frame of frames) {
      for (const key of Object.keys(frame)) {
        if (!IGNORED.has(key)) props.add(key);
      }
    }
  }
  return [...props].sort();
}

export function easingsUsed(calls: AnimateCall[]): string[] {
  const easings = new Set<string>();
  for (const { keyframes, options } of calls) {
    if (options && typeof options === 'object' && typeof options.easing === 'string') easings.add(options.easing);
    if (Array.isArray(keyframes)) {
      for (const frame of keyframes) {
        if (typeof frame.easing === 'string') easings.add(frame.easing);
      }
    }
  }
  return [...easings].sort();
}

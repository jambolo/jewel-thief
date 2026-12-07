// window.matchMedia stub for jsdom, driven by prefers-reduced-motion.
export function stubMatchMedia(reduce: boolean): () => void {
  const original = Object.getOwnPropertyDescriptor(window, 'matchMedia');
  Object.defineProperty(window, 'matchMedia', {
    configurable: true,
    writable: true,
    value: (query: string): MediaQueryList =>
      ({
        matches: reduce && query.includes('prefers-reduced-motion: reduce'),
        media: query,
        onchange: null,
        addEventListener() {},
        removeEventListener() {},
        addListener() {},
        removeListener() {},
        dispatchEvent() {
          return false;
        },
      }) as unknown as MediaQueryList,
  });
  return () => {
    if (original) Object.defineProperty(window, 'matchMedia', original);
    else delete (window as unknown as Record<string, unknown>).matchMedia;
  };
}

export const FLUSH_INTERVAL_MS = 30000;

export type PlayClock = { setPlaying(playing: boolean): void; flush(): number; dispose(): void };

export function createPlayClock(send: (seconds: number) => void, now: () => number = () => Date.now()): PlayClock {
  let accMs = 0;
  let startedAt: number | null = null;
  let playing = false;

  const running = (): boolean => playing && document.visibilityState === 'visible';

  const sync = (): void => {
    const t = now();
    if (startedAt !== null) {
      accMs += t - startedAt;
    }
    startedAt = running() ? t : null;
  };

  const flush = (): number => {
    sync();
    const secs = Math.floor(accMs / 1000);
    if (secs > 0) {
      accMs -= secs * 1000;
      send(secs);
    }
    return secs;
  };

  const onVisibility = (): void => {
    sync();
    if (document.visibilityState === 'hidden') {
      flush();
    }
  };

  const intervalId: ReturnType<typeof setInterval> = setInterval(() => flush(), FLUSH_INTERVAL_MS);
  document.addEventListener('visibilitychange', onVisibility);

  return {
    setPlaying(p: boolean): void {
      sync();
      playing = p;
      sync();
    },
    flush,
    dispose(): void {
      clearInterval(intervalId);
      document.removeEventListener('visibilitychange', onVisibility);
    },
  };
}

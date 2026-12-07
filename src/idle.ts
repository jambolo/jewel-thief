export const IDLE_TIP_OFF_MS = 16000;

export type IdleTimer = { arm(): void; stop(): void };

export function createIdleTimer(onIdle: () => void, delayMs: number = IDLE_TIP_OFF_MS): IdleTimer {
  let id: ReturnType<typeof setTimeout> | null = null;

  const stop = (): void => {
    if (id !== null) {
      clearTimeout(id);
      id = null;
    }
  };

  return {
    arm(): void {
      stop();
      id = setTimeout(() => {
        id = null;
        onIdle();
      }, delayMs);
    },
    stop,
  };
}

import { api } from './api';
import type { Cell, Settings, Snapshot } from './api';
import { playScript } from './animator';
import { boardElement, clearHint, mountBoard, renderBoard, showHint, unmountBoard } from './board';
import { gameOverScreen } from './game-over';
import { createHud, setTipOffEnabled, updateHud } from './hud';
import { createIdleTimer } from './idle';
import { attachInput } from './input';
import { resolveMotion } from './motion';
import { createPlayClock } from './play-clock';
import { currentScreen, registerScreen, resetScreens, setScreenRoot, showScreen } from './screens';
import type { Screen } from './screens';

type Motion = 'full' | 'reduced';
type Input = ReturnType<typeof attachInput>;
type Clock = ReturnType<typeof createPlayClock>;
type Idle = ReturnType<typeof createIdleTimer>;

let settings: Settings | null = null;
let motion: Motion = 'full';
let snapshot: Snapshot | null = null;
let busy = false;
let pending: Promise<void> = Promise.resolve();
let hud: HTMLElement | null = null;
let input: Input | null = null;
let clock: Clock | null = null;
let idle: Idle | null = null;

function locked(): boolean {
  return busy || snapshot?.phase !== 'playing';
}

function setTipOff(enabled: boolean): void {
  if (hud) setTipOffEnabled(hud, enabled);
}

function run(op: () => Promise<void>): Promise<void> {
  if (busy) return pending;
  busy = true;
  setTipOff(false);
  pending = (async () => {
    try {
      await op();
    } catch (err) {
      console.error(err);
      try {
        const s = await api.snapshot();
        if (s) await enterSnapshot(s);
      } catch (err2) {
        console.error(err2);
      }
    } finally {
      busy = false;
      setTipOff(snapshot?.phase === 'playing');
    }
  })();
  return pending;
}

function onActivity(): void {
  clearHint();
  idle?.arm();
}

function onIdle(): void {
  if (settings?.idleTipOff === 'on' && !locked() && document.visibilityState === 'visible') {
    void run(async () => {
      const h = await api.idleHint();
      if (h) showHint(h.a, h.b);
    });
  }
}

const gameScreen: Screen = {
  mount(root: HTMLElement): void {
    const section = document.createElement('section');
    section.className = 'jt-game';
    root.appendChild(section);
    const snap = snapshot!;
    hud = createHud(snap);
    section.appendChild(hud);
    mountBoard(section);
    renderBoard(snap.board);
    hud.querySelector('[data-action="tip-off"]')?.addEventListener('click', () => void requestTipOff());
    input = attachInput(boardElement()!, {
      isLocked: locked,
      onSwap: (a, b) => void requestSwap(a, b),
      onTipOff: () => void requestTipOff(),
      onActivity,
    });
    setTipOffEnabled(hud, snap.phase === 'playing' && !busy);
  },
  unmount(): void {
    input?.detach();
    input = null;
    unmountBoard();
    hud = null;
  },
};

async function enterSnapshot(snap: Snapshot, rank: number | null = null): Promise<void> {
  if (snap.phase === 'jobComplete') {
    clock?.setPlaying(false);
    clock?.flush();
    snap = await api.nextJob();
  }
  if (snap.phase === 'playing') {
    snapshot = snap;
    if (currentScreen() === 'game' && hud) {
      renderBoard(snap.board);
      updateHud(hud, snap);
    } else {
      showScreen('game');
    }
    clock?.setPlaying(true);
    idle?.arm();
  } else if (snap.phase === 'gameOver') {
    snapshot = snap;
    clock?.setPlaying(false);
    clock?.flush();
    idle?.stop();
    showScreen('gameOver', { take: snap.take, highScoreRank: rank, onTakeAJob: () => void takeAJob() });
  }
}

function takeAJob(): Promise<void> {
  return run(async () => enterSnapshot(await api.newGame()));
}

export function applySettings(s: Settings): void {
  settings = s;
  motion = resolveMotion(s.motion);
}

export async function launch(root: HTMLElement): Promise<void> {
  shutdown();
  setScreenRoot(root);
  registerScreen('game', gameScreen);
  registerScreen('gameOver', gameOverScreen);
  clock = createPlayClock((s) => {
    api.recordPlayTime(s).catch((e) => console.error(e));
  });
  idle = createIdleTimer(onIdle);
  await run(async () => {
    const s = await api.getSettings();
    applySettings(s);
    await enterSnapshot((await api.resumeGame()) ?? (await api.newGame()));
  });
}

export async function requestSwap(a: Cell, b: Cell): Promise<void> {
  if (locked()) return;
  await run(async () => {
    clearHint();
    const r = await api.swap(a, b);
    input?.clearSelection();
    await playScript(r.script, {
      motion,
      onScore: (st) => {
        if (hud) updateHud(hud, { take: st.take, haul: st.haul });
      },
    });
    await enterSnapshot(r.script.snapshot, r.highScoreRank);
  });
}

export async function requestTipOff(): Promise<void> {
  if (locked()) return;
  await run(async () => {
    const r = await api.tipOff();
    snapshot = r.snapshot;
    if (hud) updateHud(hud, r.snapshot);
    showHint(r.a, r.b);
  });
}

export function settled(): Promise<void> {
  return pending;
}

export function shutdown(): void {
  input?.detach();
  clock?.dispose();
  idle?.stop();
  resetScreens();
  unmountBoard();
  settings = null;
  motion = 'full';
  snapshot = null;
  busy = false;
  pending = Promise.resolve();
  hud = null;
  input = null;
  clock = null;
  idle = null;
}

export function currentSnapshot(): Snapshot | null {
  return snapshot;
}

import { api } from './api';
import type { Cell, Settings, Snapshot } from './api';
import { playScript } from './animator';
import { boardElement, clearHint, mountBoard, renderBoard, showHint, unmountBoard } from './board';
import { clearBigChain, showBigChain } from './big-chain';
import { bigChainLine, highScoresEmptyLine, jobCompleteLine, jobText, noWayInLine, titleLines } from './content';
import { highScoresScreen } from './high-scores';
import { createHud, setTipOffEnabled, updateHud } from './hud';
import { createIdleTimer } from './idle';
import { attachInput } from './input';
import { jobCompleteScreen } from './job-complete';
import { jobIntroScreen } from './job-intro';
import { resolveMotion } from './motion';
import { noWayInScreen } from './no-way-in';
import { createPlayClock } from './play-clock';
import { currentScreen, registerScreen, resetScreens, setScreenRoot, showScreen } from './screens';
import type { Screen } from './screens';
import { settingsScreen } from './settings-screen';
import { titleScreen } from './title-screen';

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
let saved: Snapshot | null = null;
let lastSend: Promise<unknown> = Promise.resolve();

function locked(): boolean {
  return busy || snapshot?.phase !== 'playing' || currentScreen() !== 'game';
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
    clearBigChain();
    hud = null;
  },
};

function stopPlay(): void {
  clock?.setPlaying(false);
  clock?.flush();
  idle?.stop();
}

async function showTitle(): Promise<void> {
  saved = await api.resumeGame();
  stopPlay();
  showScreen('title', {
    lines: titleLines(),
    hasSave: saved !== null,
    motion,
    onTakeAJob: () => void run(takeAJob),
    onContinue: () => void run(continueSaved),
    onHighScores: () => void run(() => showHighScores(null)),
    onSettings: showSettings,
  });
}

async function takeAJob(): Promise<void> {
  showJobIntro(await api.newGame());
}

function showJobIntro(snap: Snapshot): void {
  snapshot = snap;
  const { title, intro } = jobText(snap.seed, snap.job);
  showScreen('jobIntro', { job: snap.job, title, intro, motion, onStart: startJob });
}

function startJob(): void {
  if (busy) return;
  showScreen('game');
  clock?.setPlaying(true);
  idle?.arm();
}

async function continueSaved(): Promise<void> {
  if (saved) await enterSnapshot(saved);
  else await takeAJob();
}

async function showNoWayIn(snap: Snapshot, rank: number | null): Promise<void> {
  snapshot = snap;
  stopPlay();
  await lastSend;
  const s = await api.snapshot();
  const fin = s ?? snap;
  snapshot = fin;
  showScreen('noWayIn', {
    line: noWayInLine(fin.seed, fin.job),
    stats: fin.stats,
    motion,
    onTakeAJob: () => void run(takeAJob),
    onHighScores: () => void run(() => showHighScores(rank)),
    onTitle: () => void run(showTitle),
  });
}

async function showHighScores(highlight: number | null): Promise<void> {
  const scores = await api.highScores();
  showScreen('highScores', {
    scores,
    highlight,
    emptyLine: highScoresEmptyLine(),
    motion,
    onBack: () => void run(showTitle),
  });
}

function showSettings(): void {
  if (busy) return;
  showScreen('settings', {
    settings: settings!,
    motion,
    onChange: (next: Settings) => void run(async () => applySettings(await api.setSettings(next))),
    onBack: () => void run(showTitle),
  });
}

async function enterSnapshot(snap: Snapshot, rank: number | null = null): Promise<void> {
  if (snap.phase === 'playing') {
    snapshot = snap;
    if (currentScreen() === 'game' && hud) {
      renderBoard(snap.board);
      updateHud(hud, snap);
    } else {
      showJobIntro(snap);
    }
  } else if (snap.phase === 'jobComplete') {
    snapshot = snap;
    stopPlay();
    showScreen('jobComplete', {
      line: jobCompleteLine(snap.seed, snap.job),
      take: snap.take,
      motion,
      onNextJob: () => void run(async () => showJobIntro(await api.nextJob())),
    });
  } else {
    await showNoWayIn(snap, rank);
  }
}

export function applySettings(s: Settings): void {
  settings = s;
  motion = resolveMotion(s.motion);
}

export async function launch(root: HTMLElement): Promise<void> {
  shutdown();
  setScreenRoot(root);
  registerScreen('game', gameScreen);
  registerScreen('title', titleScreen);
  registerScreen('jobIntro', jobIntroScreen);
  registerScreen('jobComplete', jobCompleteScreen);
  registerScreen('noWayIn', noWayInScreen);
  registerScreen('highScores', highScoresScreen);
  registerScreen('settings', settingsScreen);
  clock = createPlayClock((s) => {
    lastSend = api.recordPlayTime(s).catch((e) => console.error(e));
  });
  idle = createIdleTimer(onIdle);
  await run(async () => {
    const s = await api.getSettings();
    applySettings(s);
    await showTitle();
  });
}

export async function requestSwap(a: Cell, b: Cell): Promise<void> {
  if (locked()) return;
  await run(async () => {
    clearHint();
    const before = snapshot!;
    let bigShown = false;
    const r = await api.swap(a, b);
    input?.clearSelection();
    await playScript(r.script, {
      motion,
      onScore: (st) => {
        if (hud) updateHud(hud, { take: st.take, haul: st.haul });
        if (!bigShown && st.chain >= 4) {
          bigShown = true;
          showBigChain(boardElement()!, bigChainLine(before.seed, before.job, before.stats.moves), motion);
        }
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
  clearBigChain();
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
  saved = null;
  lastSend = Promise.resolve();
}

export function currentSnapshot(): Snapshot | null {
  return snapshot;
}

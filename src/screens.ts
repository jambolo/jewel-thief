export type Screen = { mount(root: HTMLElement, params: unknown): void; unmount(): void };

let root: HTMLElement | null = null;
const registry = new Map<string, Screen>();
let current: string | null = null;

function unmountCurrent(): void {
  if (current !== null) {
    registry.get(current)?.unmount();
    current = null;
  }
  root?.replaceChildren();
}

export function setScreenRoot(newRoot: HTMLElement): void {
  if (current !== null) {
    unmountCurrent();
  }
  root = newRoot;
}

export function registerScreen(name: string, screen: Screen): void {
  registry.set(name, screen);
}

export function showScreen(name: string, params?: unknown): void {
  if (root === null) {
    throw new Error('no screen root');
  }
  const screen = registry.get(name);
  if (screen === undefined) {
    throw new Error(`unknown screen ${name}`);
  }
  unmountCurrent();
  screen.mount(root, params);
  current = name;
}

export function currentScreen(): string | null {
  return current;
}

export function resetScreens(): void {
  unmountCurrent();
  registry.clear();
  current = null;
  root = null;
}

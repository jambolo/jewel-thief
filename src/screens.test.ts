import { afterEach, describe, expect, it } from 'vitest';
import { currentScreen, registerScreen, resetScreens, setScreenRoot, showScreen, type Screen } from './screens';

function fake(id: string, calls: string[]): Screen {
  return {
    mount(root, params) {
      calls.push(`mount ${id} ${JSON.stringify(params)}`);
      const marker = document.createElement('div');
      marker.dataset.marker = id;
      root.append(marker);
    },
    unmount() {
      calls.push(`unmount ${id}`);
    },
  };
}

afterEach(() => resetScreens());

describe('screens', () => {
  it('switches screens and unmounts the previous one', () => {
    const calls: string[] = [];
    const root = document.createElement('div');
    registerScreen('a', fake('a', calls));
    registerScreen('b', fake('b', calls));
    setScreenRoot(root);
    showScreen('a', { x: 1 });
    expect(calls).toEqual(['mount a {"x":1}']);
    expect(currentScreen()).toBe('a');
    showScreen('b');
    expect(calls).toContain('unmount a');
    expect(root.children).toHaveLength(1);
    expect(root.querySelector('[data-marker="b"]')).not.toBeNull();
    expect(currentScreen()).toBe('b');
  });

  it('throws for an unknown screen', () => {
    setScreenRoot(document.createElement('div'));
    expect(() => showScreen('zzz')).toThrow('unknown screen zzz');
  });

  it('throws without a root', () => {
    registerScreen('a', fake('a', []));
    expect(() => showScreen('a')).toThrow('no screen root');
  });

  it('reset empties the root and current', () => {
    const root = document.createElement('div');
    registerScreen('a', fake('a', []));
    setScreenRoot(root);
    showScreen('a');
    resetScreens();
    expect(root.children).toHaveLength(0);
    expect(currentScreen()).toBeNull();
  });
});

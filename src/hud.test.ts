// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import snapshot from '../protocol/fixtures/snapshot-playing.json';
import { createHud, setTipOffEnabled, updateHud } from './hud';

const text = (hud: HTMLElement, key: string): string | null => hud.querySelector(`[data-hud="${key}"]`)?.textContent ?? null;
const fill = (hud: HTMLElement): string => hud.querySelector<HTMLElement>('[data-hud="haul"]')!.style.getPropertyValue('--fill');

describe('hud', () => {
  it('builds from a snapshot', () => {
    const hud = createHud(snapshot);
    expect(text(hud, 'take')).toBe('4,200');
    expect(text(hud, 'job')).toBe('Job 3');
    expect(text(hud, 'haul-text')).toBe('1,500 / 2,000');
    const bar = hud.querySelector('[data-hud="haul"]')!;
    expect(bar.getAttribute('role')).toBe('progressbar');
    expect(bar.getAttribute('aria-valuemin')).toBe('0');
    expect(bar.getAttribute('aria-valuenow')).toBe('1500');
    expect(bar.getAttribute('aria-valuemax')).toBe('2000');
    expect(fill(hud)).toBe('0.75');
    const labels = Array.from(hud.querySelectorAll('.jt-hud-label')).map((n) => n.textContent);
    expect(labels).toEqual(['Take', 'Haul']);
    const button = hud.querySelector<HTMLButtonElement>('button')!;
    expect(button.textContent).toBe('Tip-off');
    expect(button.type).toBe('button');
  });

  it('updates take and haul', () => {
    const hud = createHud(snapshot);
    updateHud(hud, { take: 4400, haul: 1700 });
    expect(text(hud, 'take')).toBe('4,400');
    expect(text(hud, 'haul-text')).toBe('1,700 / 2,000');
    expect(fill(hud)).toBe('0.85');
    expect(text(hud, 'job')).toBe('Job 3');
  });

  it('clamps the fill', () => {
    const hud = createHud(snapshot);
    updateHud(hud, { haul: 2600 });
    expect(fill(hud)).toBe('1');
  });

  it('keeps haul when only job and target change', () => {
    const hud = createHud(snapshot);
    updateHud(hud, { job: 4, haulTarget: 3000 });
    expect(text(hud, 'job')).toBe('Job 4');
    expect(text(hud, 'haul-text')).toBe('1,500 / 3,000');
  });

  it('toggles the Tip-off button', () => {
    const hud = createHud(snapshot);
    const button = hud.querySelector<HTMLButtonElement>('[data-action="tip-off"]')!;
    setTipOffEnabled(hud, false);
    expect(button.disabled).toBe(true);
    setTipOffEnabled(hud, true);
    expect(button.disabled).toBe(false);
  });
});

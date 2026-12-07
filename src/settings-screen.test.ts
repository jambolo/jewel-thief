import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Settings } from './api';
import { settingsScreen, type SettingsParams } from './settings-screen';
import { stubAnimate } from './test-support/waapi';

let root: HTMLElement;

function mount(over: Partial<SettingsParams> = {}): SettingsParams {
  root = document.createElement('div');
  document.body.append(root);
  const params: SettingsParams = {
    settings: { motion: 'reduced', idleTipOff: 'off' },
    motion: 'reduced',
    onChange: vi.fn(),
    onBack: vi.fn(),
    ...over,
  };
  settingsScreen.mount(root, params);
  return params;
}

function pick(name: string, value: string): void {
  const el = root.querySelector<HTMLInputElement>(`input[name="${name}"][value="${value}"]`)!;
  el.checked = true;
  el.dispatchEvent(new Event('change', { bubbles: true }));
}

afterEach(() => {
  settingsScreen.unmount();
  root.remove();
});

describe('settings screen', () => {
  it('renders structure', () => {
    mount();
    expect(root.querySelector('section[data-screen="settings"]')).not.toBeNull();
    expect(root.querySelector('h1.jt-heading')?.textContent).toBe('Settings');
    const legends = [...root.querySelectorAll('legend.jt-label')].map((l) => l.textContent);
    expect(legends).toEqual(['Motion', 'Idle tip-off']);
    const labels = [...root.querySelectorAll('label')].map((l) => l.textContent);
    expect(labels).toEqual(['Match system', 'Reduced', 'Full', 'On', 'Off']);
    expect(root.textContent).not.toContain('!');
  });

  it('checks the current settings', () => {
    mount();
    expect(root.querySelector<HTMLInputElement>('input[name="motion"][value="reduced"]')!.checked).toBe(true);
    expect(root.querySelector<HTMLInputElement>('input[name="idleTipOff"][value="off"]')!.checked).toBe(true);
  });

  it('reports changes', () => {
    const p = mount();
    pick('motion', 'full');
    expect(p.onChange).toHaveBeenCalledTimes(1);
    expect(p.onChange).toHaveBeenLastCalledWith({ motion: 'full', idleTipOff: 'off' } satisfies Settings);
    pick('idleTipOff', 'on');
    expect(p.onChange).toHaveBeenLastCalledWith({ motion: 'full', idleTipOff: 'on' } satisfies Settings);
  });

  it('back button', () => {
    const p = mount();
    const back = root.querySelector<HTMLButtonElement>('button[data-action="back"]')!;
    expect(back.textContent).toBe('Back');
    expect(document.activeElement).toBe(back);
    back.click();
    expect(p.onBack).toHaveBeenCalledTimes(1);
  });

  it('reveals with full motion', () => {
    const stub = stubAnimate();
    try {
      mount({ motion: 'full' });
      const section = root.querySelector('section')!;
      const call = stub.calls.find((c) => c.el === section);
      expect(call?.keyframes).toEqual([{ opacity: 0 }, { opacity: 1 }]);
    } finally {
      stub.restore();
    }
  });

  it('does not reveal with reduced motion', () => {
    const stub = stubAnimate();
    try {
      mount({ motion: 'reduced' });
      expect(stub.calls).toHaveLength(0);
    } finally {
      stub.restore();
    }
  });
});

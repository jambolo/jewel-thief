import type { Settings } from './api';
import { DURATION, EASE_REVEAL, play, type MotionMode } from './motion';
import type { Screen } from './screens';
import './settings-screen.css';

export type SettingsParams = {
  settings: Settings;
  motion: MotionMode;
  onChange: (next: Settings) => void;
  onBack: () => void;
};

type Option = { value: string; label: string };

function fieldset(
  name: keyof Settings,
  legendText: string,
  options: Option[],
  selected: string,
  onPick: () => void,
): HTMLFieldSetElement {
  const fs = document.createElement('fieldset');
  fs.setAttribute('data-setting', name);
  const legend = document.createElement('legend');
  legend.className = 'jt-label';
  legend.textContent = legendText;
  fs.append(legend);
  for (const o of options) {
    const label = document.createElement('label');
    const input = document.createElement('input');
    input.type = 'radio';
    input.name = name;
    input.value = o.value;
    input.checked = o.value === selected;
    input.addEventListener('change', onPick);
    label.append(input, document.createTextNode(o.label));
    fs.append(label);
  }
  return fs;
}

let current: HTMLElement | null = null;

export const settingsScreen: Screen = {
  mount(root, params) {
    const p = params as SettingsParams;
    let state: Settings = { ...p.settings };
    const section = document.createElement('section');
    section.className = 'jt-screen jt-settings';
    section.setAttribute('data-screen', 'settings');

    const h1 = document.createElement('h1');
    h1.className = 'jt-heading';
    h1.textContent = 'Settings';

    const handle = (e: Event): void => {
      const t = e.target as HTMLInputElement;
      state = { ...state, [t.name]: t.value } as Settings;
      p.onChange(state);
    };

    const motion = fieldset(
      'motion',
      'Motion',
      [
        { value: 'system', label: 'Match system' },
        { value: 'reduced', label: 'Reduced' },
        { value: 'full', label: 'Full' },
      ],
      p.settings.motion,
      () => undefined,
    );
    const idle = fieldset(
      'idleTipOff',
      'Idle tip-off',
      [
        { value: 'on', label: 'On' },
        { value: 'off', label: 'Off' },
      ],
      p.settings.idleTipOff,
      () => undefined,
    );
    for (const fs of [motion, idle]) fs.addEventListener('change', handle);

    const actions = document.createElement('div');
    actions.className = 'jt-actions';
    const back = document.createElement('button');
    back.type = 'button';
    back.className = 'jt-button';
    back.setAttribute('data-action', 'back');
    back.textContent = 'Back';
    back.addEventListener('click', () => p.onBack());
    actions.append(back);

    section.append(h1, motion, idle, actions);
    root.append(section);
    current = section;
    if (p.motion === 'full') void play(section, [{ opacity: 0 }, { opacity: 1 }], { duration: DURATION.slow, easing: EASE_REVEAL });
    back.focus();
  },
  unmount() {
    current?.remove();
    current = null;
  },
};

export type HudValues = { take: number; job: number; haul: number; haulTarget: number };

const fmt = (n: number): string => n.toLocaleString('en-US');

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  return node;
}

function label(text: string): HTMLElement {
  const span = el('span', 'jt-hud-label');
  span.textContent = text;
  return span;
}

function value(hud: string): HTMLElement {
  const span = el('span', 'jt-hud-value');
  span.dataset.hud = hud;
  return span;
}

function applyHaul(hud: HTMLElement, haul: number, haulTarget: number): void {
  const bar = hud.querySelector<HTMLElement>('[data-hud="haul"]');
  const text = hud.querySelector<HTMLElement>('[data-hud="haul-text"]');
  if (bar) {
    const f = haulTarget > 0 ? Math.min(1, Math.max(0, haul / haulTarget)) : 0;
    bar.setAttribute('aria-valuenow', String(haul));
    bar.setAttribute('aria-valuemax', String(haulTarget));
    bar.style.setProperty('--fill', String(f));
  }
  if (text) text.textContent = `${fmt(haul)} / ${fmt(haulTarget)}`;
}

/** Builds the HUD: Take, Job, Haul bar and Tip-off button. */
export function createHud(values: HudValues): HTMLElement {
  const header = el('header', 'jt-hud');

  const takeItem = el('div', 'jt-hud-item');
  takeItem.append(label('Take'), value('take'));

  const jobItem = el('div', 'jt-hud-item');
  jobItem.append(value('job'));

  const haulItem = el('div', 'jt-hud-item jt-hud-haul');
  const bar = el('div', 'jt-haul');
  bar.dataset.hud = 'haul';
  bar.setAttribute('role', 'progressbar');
  bar.setAttribute('aria-label', 'Haul');
  bar.setAttribute('aria-valuemin', '0');
  bar.append(el('div', 'jt-haul-fill'));
  haulItem.append(label('Haul'), bar, value('haul-text'));

  const button = el('button', 'jt-button');
  button.type = 'button';
  button.dataset.action = 'tip-off';
  button.textContent = 'Tip-off';

  header.append(takeItem, jobItem, haulItem, button);
  updateHud(header, values);
  return header;
}

/** Updates only the given fields. */
export function updateHud(hud: HTMLElement, values: Partial<HudValues>): void {
  if (values.take !== undefined) {
    const node = hud.querySelector('[data-hud="take"]');
    if (node) node.textContent = fmt(values.take);
  }
  if (values.job !== undefined) {
    const node = hud.querySelector('[data-hud="job"]');
    if (node) node.textContent = `Job ${values.job}`;
  }
  if (values.haul !== undefined || values.haulTarget !== undefined) {
    const bar = hud.querySelector('[data-hud="haul"]');
    const haul = values.haul ?? Number(bar?.getAttribute('aria-valuenow') ?? 0);
    const haulTarget = values.haulTarget ?? Number(bar?.getAttribute('aria-valuemax') ?? 0);
    applyHaul(hud, haul, haulTarget);
  }
}

/** Enables or disables the Tip-off button. */
export function setTipOffEnabled(hud: HTMLElement, enabled: boolean): void {
  const button = hud.querySelector<HTMLButtonElement>('[data-action="tip-off"]');
  if (button) button.disabled = !enabled;
}

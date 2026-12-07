// Test helpers that drive the screen flow through the controller.
import { settled } from '../app';

export function clickAction(root: ParentNode, action: string): void {
  const button = root.querySelector<HTMLButtonElement>(`[data-action="${action}"]`);
  if (!button) throw new Error(`no button ${action}`);
  button.click();
}

export async function toBoard(root: HTMLElement): Promise<void> {
  clickAction(root, 'take-a-job');
  if (root.querySelector('[data-action="confirm-take-a-job"]')) clickAction(root, 'confirm-take-a-job');
  await settled();
  clickAction(root, 'start');
  await settled();
}

import { afterEach, describe, expect, it, vi } from 'vitest';
import { jobCompleteScreen, type JobCompleteParams } from './job-complete';
import { stubAnimate } from './test-support/waapi';

const LINE = 'In. Out. A card on the pillow.';

describe('jobCompleteScreen', () => {
  const root = document.createElement('div');
  document.body.append(root);

  afterEach(() => {
    jobCompleteScreen.unmount();
    root.replaceChildren();
  });

  function mount(over: Partial<JobCompleteParams> = {}): JobCompleteParams {
    const p: JobCompleteParams = { line: LINE, take: 4200, motion: 'reduced', onNextJob: vi.fn(), ...over };
    jobCompleteScreen.mount(root, p);
    return p;
  }

  it('renders line, take and button', () => {
    mount();
    expect(root.querySelector('section[data-screen="jobComplete"]')).not.toBeNull();
    expect(root.querySelector('[data-job-complete-line]')?.textContent).toBe(LINE);
    expect(root.querySelector('.jt-take .jt-label')?.textContent).toBe('Take');
    expect(root.querySelector('[data-value="take"]')?.textContent).toBe('4,200');
    expect(root.querySelector('[data-action="next-job"]')?.textContent).toBe('Next job');
    expect(root.textContent).not.toContain('!');
  });

  it('calls onNextJob once on click and focuses the button', () => {
    const p = mount();
    const btn = root.querySelector<HTMLButtonElement>('[data-action="next-job"]')!;
    expect(document.activeElement).toBe(btn);
    btn.click();
    expect(p.onNextJob).toHaveBeenCalledTimes(1);
  });

  it('reveals with a fade in full motion', () => {
    const stub = stubAnimate();
    try {
      mount({ motion: 'full' });
      const section = root.querySelector('section')!;
      const call = stub.calls.find((c) => c.el === section);
      expect(call).toBeDefined();
      expect(call!.keyframes).toEqual([{ opacity: 0 }, { opacity: 1 }]);
      expect((call!.options as KeyframeAnimationOptions | undefined)?.duration).toBe(480);
    } finally {
      stub.restore();
    }
  });

  it('does not animate in reduced motion', () => {
    const stub = stubAnimate();
    try {
      mount({ motion: 'reduced' });
      expect(stub.calls).toHaveLength(0);
    } finally {
      stub.restore();
    }
  });

  it('unmount does not throw', () => {
    mount();
    expect(() => jobCompleteScreen.unmount()).not.toThrow();
  });
});

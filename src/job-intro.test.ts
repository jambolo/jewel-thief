import { afterEach, describe, expect, it, vi } from 'vitest';
import { jobIntroScreen, type JobIntroParams } from './job-intro';
import { stubAnimate } from './test-support/waapi';

const INTRO = 'Twelve cameras, two dogs, and a wine cellar insured for more than the house.';

describe('jobIntroScreen', () => {
  const root = document.createElement('div');
  document.body.append(root);

  afterEach(() => {
    jobIntroScreen.unmount();
    root.replaceChildren();
  });

  function mount(over: Partial<JobIntroParams> = {}): JobIntroParams {
    const p: JobIntroParams = {
      job: 3,
      title: 'The Hargreave estate',
      intro: INTRO,
      motion: 'reduced',
      onStart: vi.fn(),
      ...over,
    };
    jobIntroScreen.mount(root, p);
    return p;
  }

  it('renders heading, intro and button', () => {
    mount();
    expect(root.querySelector('section[data-screen="jobIntro"]')).not.toBeNull();
    expect(root.querySelector('[data-job-heading]')?.textContent).toBe('Job 3. The Hargreave estate.');
    expect(root.querySelector('[data-job-intro]')?.textContent).toBe(INTRO);
    expect(root.querySelector('[data-action="start"]')?.textContent).toBe('Start');
    expect(root.textContent).not.toContain('!');
  });

  it('calls onStart once on click and focuses the button', () => {
    const p = mount();
    const btn = root.querySelector<HTMLButtonElement>('[data-action="start"]')!;
    expect(document.activeElement).toBe(btn);
    btn.click();
    expect(p.onStart).toHaveBeenCalledTimes(1);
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
    expect(() => jobIntroScreen.unmount()).not.toThrow();
  });
});

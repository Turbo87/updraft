import type { Attachment } from 'svelte/attachments';

/** The time in milliseconds after which a press becomes a hold. */
const HOLD_DELAY = 500;
/** The time in milliseconds between the first steps of a hold. */
const SLOW_INTERVAL = 150;
/** The time in milliseconds between all later steps of a hold. */
const FAST_INTERVAL = 40;
const SLOW_STEPS = 8;

/**
 * Runs `step` after a click on a button, and again and again while the pilot holds the
 * button. The steps get faster after about 1.5 seconds. A hold ends when the pointer leaves
 * the button, or when the button is disabled.
 */
export function pressAndHold(step: () => void): Attachment<HTMLButtonElement> {
  return (button) => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    let steps = 0;

    function start(event: PointerEvent): void {
      stop();
      steps = 0;
      // A touch captures the pointer, so `pointerleave` would wait for the release.
      let { pointerId } = event;
      if (button.hasPointerCapture(pointerId)) button.releasePointerCapture(pointerId);
      if (event.button === 0) timer = setTimeout(repeat, HOLD_DELAY);
    }

    function repeat(): void {
      if (button.disabled) return;
      step();
      steps++;
      timer = setTimeout(repeat, steps < SLOW_STEPS ? SLOW_INTERVAL : FAST_INTERVAL);
    }

    function stop(): void {
      clearTimeout(timer);
    }

    function click(event: MouseEvent): void {
      // The release after a hold is also a click. A click with the keyboard has no detail.
      let endsHold = steps > 0 && event.detail > 0;
      steps = 0;
      if (!endsHold) step();
    }

    button.addEventListener('pointerdown', start);
    button.addEventListener('pointerup', stop);
    button.addEventListener('pointerleave', stop);
    button.addEventListener('pointercancel', stop);
    button.addEventListener('click', click);
    return () => {
      stop();
      button.removeEventListener('pointerdown', start);
      button.removeEventListener('pointerup', stop);
      button.removeEventListener('pointerleave', stop);
      button.removeEventListener('pointercancel', stop);
      button.removeEventListener('click', click);
    };
  };
}

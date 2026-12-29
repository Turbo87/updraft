/** The time for which a lock ignores taps, in milliseconds. */
const TAP_LOCK_MS = 600;

/**
 * Ignores taps for 600 ms after a change of the buttons, because an accidental second tap in turbulence
 * can hit a new button in the same place.
 */
export class TapLock {
  #until = 0;

  lock(): void {
    this.#until = performance.now() + TAP_LOCK_MS;
  }

  /** The time of the tap counts, also when a slow phone handles the tap later. */
  ignores({ timeStamp }: MouseEvent): boolean {
    return timeStamp < this.#until;
  }
}

import type { UpdraftClient } from '#lib/client/index.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { TaskId } from '#lib/protocol/generated/TaskId.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';
import type { NavigationStore } from './navigation.svelte';

/** A place for the target of the area with this ID. */
type Move = { taskId: TaskId; id: number; position: LatLon };

/**
 * Shows the route and the values for the target that the pilot drags, as a preview in `NavigationStore`.
 *
 * The core calculates each preview. A new place waits for the reply to the last one, and replaces the other places
 * that wait. After the drop, the preview stays until the core publishes the new target. The old place would
 * otherwise show again for a moment.
 */
export class MovedTarget {
  /** Whether the pilot drags the target. */
  dragged = $state(false);
  /** The last place, or `null` without a preview. */
  #move: Move | null = null;
  /** Whether a request waits for its reply. */
  #requesting = false;
  /** Whether the preview needs another request. */
  #outdated = false;
  /** The published values without the accepted drop, or `null` while none waits for its publication. */
  #old: TaskValues | null = null;

  constructor(
    private client: Pick<UpdraftClient, 'previewTarget'>,
    private navigation: NavigationStore,
  ) {}

  /** Shows the target at a place. A place outside of the area gives the nearest place in it. */
  move(move: Move): void {
    this.dragged = true;
    this.#move = move;
    this.#old = null;
    this.refresh();
  }

  /** Ends the drag at the last place. `change` tells whether the core accepted the new target. */
  drop(change: Promise<boolean>): void {
    let move = this.#move;
    let { taskValues } = this.navigation.published;
    this.dragged = false;
    void change.then((accepted) => {
      // The next drag or a cancel can come before the reply.
      if (this.#move !== move) return;
      // The reply and the new values can arrive in either order.
      if (accepted && this.navigation.published.taskValues === taskValues) this.#old = taskValues;
      else this.cancel();
    });
  }

  /** Shows the published target again. */
  cancel(): void {
    this.dragged = false;
    this.#move = null;
    this.#old = null;
    this.navigation.preview = null;
  }

  /** Updates the preview. Call this after the core published new values. */
  refresh(): void {
    if (this.#old && this.navigation.published.taskValues !== this.#old) this.cancel();
    if (!this.#move) return;
    this.#outdated = true;
    if (!this.#requesting) void this.#request();
  }

  async #request(): Promise<void> {
    this.#requesting = true;
    while (this.#move && this.#outdated) {
      this.#outdated = false;
      let { taskId, id, position } = this.#move;
      try {
        let preview = await this.client.previewTarget(taskId, id, position);
        // The pilot can cancel the drag before the reply.
        if (this.#move) this.navigation.preview = preview;
      } catch (error) {
        console.warn('Could not calculate the values for the moved target', error);
      }
    }
    this.#requesting = false;
  }
}

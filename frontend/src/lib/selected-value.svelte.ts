import { untrack } from 'svelte';

/**
 * A number that the pilot changes faster than the core confirms each change.
 *
 * Create it during the initialization of a component.
 */
export class SelectedValue {
  /** Tells whether the last change failed. */
  failed = $state(false);

  /** The value that the pilot selected, until the core publishes it. */
  #selected = $state<number | null>(null);
  #saving = false;
  readonly #published: () => number;
  readonly #save: (value: number) => Promise<void>;

  /**
   * @param published Returns the value that the core published last.
   * @param save Sends a value to the core. Rejects if the change failed.
   */
  constructor(published: () => number, save: (value: number) => Promise<void>) {
    this.#published = published;
    this.#save = save;

    // While a change is pending, the published value can be older than the selected one.
    $effect(() => {
      published();
      untrack(() => {
        if (!this.#saving) this.#selected = null;
      });
    });
  }

  /**
   * The selected value, or the published value without a selection.
   *
   * Count each step from this value, because the published value can still be
   * the one from before the last step.
   */
  get shown(): number {
    return this.#selected ?? this.#published();
  }

  /**
   * Selects a value and saves it. After a failure, the published value shows
   * again and `failed` is set.
   */
  async select(value: number): Promise<void> {
    this.#selected = value;
    this.failed = false;
    if (this.#saving) return;
    this.#saving = true;
    try {
      // One command at a time, so that the last selection decides the final value.
      let sent: number | null = null;
      while (this.#selected !== sent) {
        sent = this.#selected;
        await this.#save(sent);
      }
    } catch {
      this.failed = true;
      this.#selected = null;
    } finally {
      this.#saving = false;
    }
  }
}

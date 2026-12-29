import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';

/** The time for the answer to the question, in milliseconds. */
export const ANSWER_TIME = 60_000;
/** The time for which the prompt offers the undo of a removal, in milliseconds. */
const UNDO_TIME = 10_000;

export type EngineRunPrompt = {
  run: TrailEngineRun;
  /** Whether the pilot removed the run. The prompt then offers the undo instead of the question. */
  removed: boolean;
  /** The time at which this question or this undo opened, on the clock of `performance.now()`. */
  since: number;
};

/**
 * Asks the pilot about each engine run that the core confirms in free flight. An engine run counts until the
 * pilot removes it, so the store does not save an answer.
 */
export class EngineRunPromptStore {
  current = $state.raw<EngineRunPrompt | null>(null);
  /**
   * The start of the last engine run that needs no new question, in Unix milliseconds. It is `null` without
   * one, and `undefined` when the next topic can contain a run that is not new.
   */
  #known: number | null | undefined;
  #inReplay = false;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** Closes the prompt. Call this before the topics of a new mode, because their engine runs are not new. */
  clear(): void {
    this.close();
    this.#known = undefined;
  }

  /** Closes the prompt without a change of the engine run. A question is then answered with "Yes". */
  close(): void {
    this.current = null;
    clearTimeout(this.#timer);
  }

  apply(topic: Topic): void {
    if (topic.topic === 'replay') this.#inReplay = topic.value !== null;
    if (topic.topic === 'trailEngineRuns') this.#applyRuns(topic.value);
    if (topic.topic === 'removedEngineRuns') this.#applyRemoved(topic.value);
  }

  #applyRuns(runs: TrailEngineRun[]): void {
    let { current } = this;
    let run = runs.find(({ start }) => start === current?.run.start);
    if (current && run) this.current = { ...current, run };
    else this.close();

    let known = this.#known;
    this.#known ??= null;
    let newest = runs.at(-1);
    // After a change of the aircraft, the list can have earlier runs, which have a stop.
    if (!newest?.isInFreeFlight || newest.stop !== null || newest.start === known) return;
    this.#known = newest.start;
    if (known !== undefined && !this.#inReplay) this.#open(newest, false);
  }

  #applyRemoved(starts: number[]): void {
    let { current } = this;
    if (!current) return;
    let removed = starts.includes(current.run.start);
    if (removed !== current.removed) this.#open(current.run, removed);
  }

  #open(run: TrailEngineRun, removed: boolean): void {
    this.current = { run, removed, since: performance.now() };
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.close(), removed ? UNDO_TIME : ANSWER_TIME);
  }
}

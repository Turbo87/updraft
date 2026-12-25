import type { UpdraftClient } from '#lib/client/index.js';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { Task } from '#lib/protocol/generated/Task.js';
import type { TaskCommand } from '#lib/protocol/generated/TaskCommand.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { NavigationStore } from './navigation.svelte';

/**
 * Changes the task, also when the pilot is faster than the core.
 *
 * Each edit applies at once to a copy of the points. The commands wait in a queue, because each
 * one contains the complete points and the shell does not keep the order of parallel commands.
 */
export class TaskEditor {
  /** Whether the core rejected a command. The next edit clears this. */
  failed = $state(false);

  /** The points with the edits that the core has not published yet, or `null` without such edits. */
  #copy = $state.raw<Pick<Task, 'points' | 'nextId'> | null>(null);
  /** The points during a move that the pilot has not finished, or `null` without such a move. */
  #preview = $state.raw<TaskPoint[] | null>(null);
  /** The commands that wait for `#sent`. */
  #queue: TaskCommand[] = [];
  /** The last command, until the core has replied and published its result. */
  #sent: { command: TaskCommand; replied: boolean } | null = null;

  constructor(
    private client: Pick<UpdraftClient, 'changeTask'>,
    private navigation: NavigationStore,
  ) {}

  /** The points of the task with all edits and the preview. */
  get points(): TaskPoint[] {
    return this.#preview ?? this.#task.points;
  }

  /** Whether `points` contains a preview. */
  get previewing(): boolean {
    return this.#preview !== null;
  }

  get #task(): Pick<Task, 'points' | 'nextId'> {
    return this.#copy ?? this.navigation.task;
  }

  /** Adds a point at the end of the task. */
  add(target: NavigationTarget): void {
    let { points, nextId } = this.#task;
    this.#setPoints([...points, { id: nextId, target }], nextId + 1);
  }

  /** Moves a point to `index`, which counts from 0 in the points after the move. */
  move(point: TaskPoint, index: number): void {
    this.#setPoints(this.#moved(point, index));
  }

  /**
   * Shows the points as `move()` does, but sends no command. The preview ends with the next edit,
   * `cancelPreview()`, or `reset()`.
   */
  previewMove(point: TaskPoint, index: number): void {
    this.#preview = this.#moved(point, index);
  }

  /** Shows the points from before the preview again. */
  cancelPreview(): void {
    this.#preview = null;
  }

  /** Reverses the order of all points. */
  reverse(): void {
    this.#setPoints(this.#task.points.toReversed());
  }

  remove(point: TaskPoint): void {
    this.#setPoints(this.#without(point));
  }

  /** Makes a point the target of the task, and the task the primary navigation target. */
  select({ id }: TaskPoint): void {
    this.#send({ type: 'select', id });
  }

  /** Removes all points. */
  stop(): void {
    this.#copy = { points: [], nextId: this.#task.nextId };
    this.#send({ type: 'stop' });
  }

  /**
   * Drops the preview and all edits that the core has not confirmed. Their commands must not reach
   * another mode.
   */
  reset(): void {
    this.failed = false;
    this.#preview = null;
    this.#copy = null;
    this.#queue = [];
    this.#sent = null;
  }

  /** Continues with the next command. The navigation store must have the topic already. */
  apply(topic: Topic): void {
    if (topic.topic === 'task') this.#continue();
  }

  #without(point: TaskPoint): TaskPoint[] {
    return this.#task.points.filter(({ id }) => id !== point.id);
  }

  #moved(point: TaskPoint, index: number): TaskPoint[] {
    return this.#without(point).toSpliced(index, 0, point);
  }

  #setPoints(points: TaskPoint[], nextId = this.#task.nextId): void {
    this.#copy = { points, nextId };
    this.#send({ type: 'setPoints', points });
  }

  #send(command: TaskCommand): void {
    this.failed = false;
    this.#preview = null;
    this.#queue.push(command);
    if (!this.#sent) void this.#sendNext();
  }

  async #sendNext(): Promise<void> {
    let command = this.#queue.shift();
    if (!command) {
      this.#sent = null;
      this.#copy = null;
      return;
    }
    let sent = { command, replied: false };
    this.#sent = sent;
    try {
      await this.client.changeTask(command);
    } catch (error) {
      if (this.#sent !== sent) return;
      console.warn('The task change was rejected', error);
      this.reset();
      this.failed = true;
      return;
    }
    sent.replied = true;
    if (this.#sent === sent) this.#continue();
  }

  /** Sends the next command if the core has replied to the last one and published its result. */
  #continue(): void {
    // The reply and the topic can arrive in either order.
    if (this.#sent?.replied && this.#isPublished(this.#sent.command)) void this.#sendNext();
  }

  #isPublished(command: TaskCommand): boolean {
    let { points } = this.navigation.task;
    if (command.type === 'stop') return points.length === 0;
    if (command.type !== 'setPoints') return true;
    let isSame = (point: TaskPoint, index: number) => point.id === points[index]?.id;
    return command.points.length === points.length && command.points.every(isSame);
  }
}

import type { UpdraftClient } from '#lib/client/index.js';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';
import type { RuleSet } from '#lib/protocol/generated/RuleSet.js';
import type { Task } from '#lib/protocol/generated/Task.js';
import type { TaskCommand } from '#lib/protocol/generated/TaskCommand.js';
import type { TaskId } from '#lib/protocol/generated/TaskId.js';
import type { TaskName } from '#lib/protocol/generated/TaskName.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { TaskRules } from '#lib/protocol/generated/TaskRules.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';
import type { TaskLimit } from '#lib/task/rules.js';
import type { NavigationStore } from './navigation.svelte';

import { contentMatches, limitsMatch } from '#lib/task/content.js';
import { isClosed } from '#lib/task/points.js';
import { LIMIT_FIELDS } from '#lib/task/rules.js';
import { withRoleZones } from '#lib/task/zones.js';

export type TaskChange =
  | 'add'
  | 'insert'
  | 'replace'
  | 'relocate'
  | 'remove'
  | 'move'
  | 'reverse'
  | 'close'
  | 'open'
  | 'zone'
  | 'ruleSet'
  | 'minimumTime'
  | TaskLimit;
/** The parts of the task that the pilot edits. */
type EditedTask = Pick<Task, 'points' | 'rules' | 'nextId'>;
/** A change of the task, with the points and the rules that the undo or the redo of this change brings back. */
type Step = { change: TaskChange } & Pick<Task, 'points' | 'rules'>;
/** The steps that the pilot can undo and redo. The next one is the last of each list. */
type Steps = { undo: Step[]; redo: Step[] };

const NO_STEPS: Steps = { undo: [], redo: [] };

/** The steps of one mode after the last command that its core accepted. */
class AcceptedSteps {
  current = $state.raw(NO_STEPS);
}

/** A command for the list of tasks. It does not depend on which task is open. */
type ListCommand =
  | { type: 'openTask'; id: TaskId }
  | { type: 'openNewTask' }
  | { type: 'copyTask'; id: TaskId }
  | { type: 'copyTaskAtTakeoff' }
  | { type: 'removeTask'; id: TaskId }
  | { type: 'undoTaskRemoval'; id: TaskId }
  | { type: 'rename'; id: TaskId; name: TaskName | null };

type QueuedCommand = {
  /** The task that the pilot saw. The core rejects a change when another one is open. */
  taskId: TaskId;
  command: TaskCommand | ListCommand;
  /** Whether another task is open after this command. */
  switches: boolean;
  /** The steps after this command. */
  steps: Steps;
  /** Gets `steps` when the core accepts the command. */
  accepted: AcceptedSteps;
  replied: boolean;
};

/**
 * Changes the open task, also when the pilot is faster than the core, and can undo each change.
 *
 * Each edit applies at once to a copy of the task. The commands wait in a queue, because each one
 * contains the complete task and the shell does not keep the order of parallel commands.
 *
 * A point that gets another role with an edit or a preview loses its own zone. The core does not do
 * this, because an undo must bring the zone back.
 *
 * An undo and a redo are edits too. They send the rules and the points from before or after the change,
 * and the points have their old IDs and zones. The steps last until another task opens, but not
 * longer than the page.
 */
export class TaskEditor {
  /** Whether the core rejected a command. The next edit clears this. */
  failed = $state(false);

  /**
   * The last change of the task and how the pilot made it. It is `null` before the first one, after
   * a rejected command, after the pilot opens another task, and in a new mode.
   */
  lastChange = $state.raw<{ change: TaskChange; by: 'edit' | 'undo' | 'redo' } | null>(null);

  /** The task with the edits that the core has not published yet, or `null` without such edits. */
  #copy = $state.raw<(EditedTask & { steps: Steps }) | null>(null);
  /**
   * The points with a change that the pilot has not finished, such as a drag or a new point before its
   * insertion, or `null` without such a change.
   */
  #preview = $state.raw<TaskPoint[] | null>(null);
  /**
   * Whether the pilot opened another task or removed the open one, and the core has not published the result
   * yet. The editor then ignores all edits and previews, because they would belong to the task that the
   * pilot left.
   */
  #switching = $state(false);
  /** The commands that wait for `#sent`. */
  #queue: QueuedCommand[] = [];
  /** The last command, until the core has replied and published its result. */
  #sent: QueuedCommand | null = null;

  #normalSteps = new AcceptedSteps();
  /** The steps of the shown mode. */
  #acceptedSteps = $state.raw(this.#normalSteps);

  constructor(
    private client: Pick<
      UpdraftClient,
      | 'changeTask'
      | 'openTask'
      | 'openNewTask'
      | 'copyTask'
      | 'copyTaskAtTakeoff'
      | 'removeTask'
      | 'undoTaskRemoval'
      | 'renameTask'
    >,
    private navigation: NavigationStore,
  ) {}

  /** The points of the task with all edits and the preview. */
  get points(): TaskPoint[] {
    return this.#preview ?? this.#task.points;
  }

  /** The rules of the task with all edits. */
  get rules(): TaskRules {
    return this.#task.rules;
  }

  /**
   * Whether the core has not opened another task yet after `openTask()`, `openNewTask()`, `copyTask()`,
   * `copyTaskAtTakeoff()`, or the removal of the open task. All other calls are then without effect.
   */
  get switching(): boolean {
    return this.#switching;
  }

  /**
   * The task at takeoff, or `null` on the ground and while the open task has the same rules, points, and zones.
   * Other limits and a preview do not count.
   */
  get taskAtTakeoff(): OtherTask | null {
    let { atTakeoff } = this.navigation.task;
    return atTakeoff && !contentMatches(atTakeoff, this.#task) ? atTakeoff : null;
  }

  /** Whether `points` contains a preview. */
  get previewing(): boolean {
    return this.#preview !== null;
  }

  /** Whether the task `isClosed()`. A preview does not count. */
  get closed(): boolean {
    return isClosed(this.#task.points);
  }

  /** The index that `add()` gives the new point. It counts from 0. */
  get newPointIndex(): number {
    return this.#task.points.length - (this.closed ? 1 : 0);
  }

  /** Whether there is a step to undo or to redo. */
  get hasSteps(): boolean {
    return this.canUndo || this.canRedo;
  }

  /** Whether `undo()` has a step. A preview does not count. */
  get canUndo(): boolean {
    return this.#steps.undo.length > 0;
  }

  get canRedo(): boolean {
    return this.#steps.redo.length > 0;
  }

  get #task(): EditedTask {
    return this.#copy ?? this.navigation.task;
  }

  get #steps(): Steps {
    if (this.#switching) return NO_STEPS;
    return this.#copy?.steps ?? this.#acceptedSteps.current;
  }

  /**
   * Opens another task when the core has all earlier edits. The editor shows the old task until the core
   * publishes the other one. This ends the preview and drops the steps.
   */
  openTask(id: TaskId): void {
    this.#switchTask({ type: 'openTask', id });
  }

  /** Opens a new empty task in the same way as `openTask()`. */
  openNewTask(): void {
    this.#switchTask({ type: 'openNewTask' });
  }

  /** Opens a copy of a task, which can be the open one, in the same way as `openTask()`. */
  copyTask(id: TaskId): void {
    this.#switchTask({ type: 'copyTask', id });
  }

  /** Opens a copy of the task at takeoff in the same way as `openTask()`. */
  copyTaskAtTakeoff(): void {
    this.#switchTask({ type: 'copyTaskAtTakeoff' });
  }

  /**
   * Removes a task, which can be the open one. An empty task then opens in the same way as with `openTask()`.
   * The removal of another task does not end the steps.
   */
  removeTask(id: TaskId): void {
    if (id === this.navigation.task.id) this.#switchTask({ type: 'removeTask', id });
    else this.#changeList({ type: 'removeTask', id });
  }

  /**
   * Brings a removed task back as a task that is not open. This is no step for `undo()`, and the core rejects
   * it after a restart of the app.
   */
  undoTaskRemoval(id: TaskId): void {
    this.#changeList({ type: 'undoTaskRemoval', id });
  }

  /**
   * Changes the name of a task, which can be the open one, or removes it with `null`. The core rejects a name
   * that is empty or has spaces around it. The name is no step for `undo()`.
   */
  rename(id: TaskId, name: TaskName | null): void {
    this.#changeList({ type: 'rename', id, name });
  }

  /** Adds a point at the end of the task, or before the finish of a closed task, which stays closed. */
  add(target: NavigationTarget): void {
    let points = this.#inserted(target, this.newPointIndex);
    this.#edit('add', { points, nextId: this.#task.nextId + 1 });
  }

  /** Inserts a point at `index`, which counts from 0 in the points after the insertion. */
  insert(target: NavigationTarget, index: number): void {
    let points = this.#inserted(target, index);
    this.#edit('insert', { points, nextId: this.#task.nextId + 1 });
  }

  /**
   * Shows the points as `insert()` does, but sends no command. The preview ends as that of
   * `previewMove()`.
   */
  previewInsert(target: NavigationTarget, index: number): void {
    this.#showPreview(this.#inserted(target, index));
  }

  /** Adds the place of the start as the finish. Call this only for a task with a second point that is not closed. */
  close(): void {
    let { points, nextId } = this.#task;
    let finish = { id: nextId, target: points[0].target };
    this.#edit('close', { points: [...points, finish], nextId: nextId + 1 });
  }

  /** Removes the finish. Call this only for a closed task. */
  open(): void {
    this.#edit('open', { points: this.#task.points.slice(0, -1) });
  }

  /** Gives a point another place. The point keeps its ID, its zone, and its place in the order. */
  replace(point: TaskPoint, target: NavigationTarget): void {
    this.#edit('replace', { points: this.#replaced(point, target) });
  }

  /** Does the same as `replace()` for a drag on the map. Only the text of the change differs. */
  relocate(point: TaskPoint, target: NavigationTarget): void {
    this.#edit('relocate', { points: this.#replaced(point, target) });
  }

  /**
   * Shows the points as `relocate()` does, but sends no command. The preview ends as that of
   * `previewMove()`.
   */
  previewRelocate(point: TaskPoint, target: NavigationTarget): void {
    this.#showPreview(this.#replaced(point, target));
  }

  /** Moves a point to `index`, which counts from 0 in the points after the move. */
  move(point: TaskPoint, index: number): void {
    this.#edit('move', { points: this.#moved(point, index) });
  }

  /**
   * Shows the points as `move()` does, but sends no command. The preview ends with the next edit,
   * `cancelPreview()`, `undo()`, a rejected command, or a new mode.
   */
  previewMove(point: TaskPoint, index: number): void {
    this.#showPreview(this.#moved(point, index));
  }

  /** Shows the points from before the preview again. */
  cancelPreview(): void {
    this.#preview = null;
  }

  /** Reverses the order of all points. */
  reverse(): void {
    this.#edit('reverse', { points: this.#task.points.toReversed() });
  }

  remove(point: TaskPoint): void {
    this.#edit('remove', { points: this.#without(point) });
  }

  /** Makes a point the target of the task, and the task the primary navigation target. */
  select({ id }: TaskPoint): void {
    if (this.#switching) return;
    this.#send({ type: 'select', id });
  }

  /**
   * Gives a point a zone of its own, or the zone of the rule set when `zone` is `undefined`. The core
   * rejects a zone with a value outside of its limits, and a line at a turnpoint.
   */
  setZone({ id }: TaskPoint, zone: Zone | undefined): void {
    let points = this.#task.points.map((point) => (point.id === id ? { ...point, zone } : point));
    this.#edit('zone', { points });
  }

  /** Changes the rule set. All points get the zones of the new one, so they lose their own zones. */
  setRuleSet(ruleSet: RuleSet): void {
    let { points, rules } = this.#task;
    if (ruleSet === rules.ruleSet) return;
    let withoutZones = points.map((point) => ({ ...point, zone: undefined }));
    this.#edit('ruleSet', { points: withoutZones, rules: { ...rules, ruleSet } });
  }

  /** Changes the minimum time of an AAT. The core accepts 15 to 720 minutes. */
  setMinimumMinutes(minimumMinutes: number): void {
    this.#edit('minimumTime', { rules: { ...this.#task.rules, minimumMinutes } });
  }

  /**
   * Changes a limit in SI units, or removes it with `null`. The core accepts a height from 0 to 5000 m above
   * MSL and a ground speed from 0 to 100 m/s.
   */
  setLimit(limit: TaskLimit, value: number | null): void {
    let rules = { ...this.#task.rules, [LIMIT_FIELDS[limit]]: value ?? undefined };
    this.#edit(limit, { rules });
  }

  /** Ends the preview, or takes back the last change when there is no preview. */
  undo(): void {
    let { undo, redo } = this.#steps;
    let step = undo.at(-1);
    if (this.previewing) this.cancelPreview();
    else if (step) {
      let undone = this.#before(step.change);
      this.#setTask(step, { undo: undo.slice(0, -1), redo: [...redo, undone] });
      this.lastChange = { change: step.change, by: 'undo' };
    }
  }

  /** Makes the last undone change again. This also ends the preview. */
  redo(): void {
    let { undo, redo } = this.#steps;
    let step = redo.at(-1);
    if (!step) return;
    let redone = this.#before(step.change);
    this.#setTask(step, { undo: [...undo, redone], redo: redo.slice(0, -1) });
    this.lastChange = { change: step.change, by: 'redo' };
  }

  /**
   * Prepares the editor for the task of another mode. Call this before the topics of this mode.
   *
   * This drops the preview and all edits that wait for the core, because their commands must not
   * reach another mode. Each replay starts without steps. Normal mode gets its own steps back.
   */
  changeMode({ replay }: { replay: boolean }): void {
    this.#dropEdits();
    this.#acceptedSteps = replay ? new AcceptedSteps() : this.#normalSteps;
  }

  /** Continues with the next command. The navigation store must have the topic already. */
  apply(topic: Topic): void {
    if (topic.topic !== 'task') return;
    if (this.#switching && this.#sent && this.#isSwitched(this.#sent)) {
      this.#acceptedSteps.current = NO_STEPS;
      this.#switching = false;
    }
    this.#continue();
  }

  /** Sends a command that does not change the points and the rules of the open task. */
  #changeList(command: ListCommand): void {
    if (!this.#switching) this.#send(command);
  }

  #switchTask(command: ListCommand): void {
    if (this.#switching) return;
    this.#switching = true;
    this.lastChange = null;
    this.#send(command, { steps: NO_STEPS, switches: true });
  }

  #dropEdits(): void {
    this.failed = false;
    this.lastChange = null;
    this.#switching = false;
    this.#preview = null;
    this.#copy = null;
    this.#queue = [];
    this.#sent = null;
  }

  #inserted(target: NavigationTarget, index: number): TaskPoint[] {
    return this.#task.points.toSpliced(index, 0, { id: this.#task.nextId, target });
  }

  #replaced({ id }: TaskPoint, target: NavigationTarget): TaskPoint[] {
    // The elevation belongs to the old place, so it does not stay.
    return this.#task.points.map((point) =>
      point.id === id ? { id, target, zone: point.zone } : point,
    );
  }

  #without(point: TaskPoint): TaskPoint[] {
    return this.#task.points.filter(({ id }) => id !== point.id);
  }

  #moved(point: TaskPoint, index: number): TaskPoint[] {
    // A drag passes the point of its last preview, which can have lost its zone.
    let original = this.#task.points.find(({ id }) => id === point.id) ?? point;
    return this.#without(point).toSpliced(index, 0, original);
  }

  #showPreview(points: TaskPoint[]): void {
    if (this.#switching) return;
    this.#preview = withRoleZones(this.#task.points, points);
  }

  /** Returns the step that brings back the task as it is now. */
  #before(change: TaskChange): Step {
    let { points, rules } = this.#task;
    return { change, points, rules };
  }

  #edit(change: TaskChange, edited: Partial<EditedTask>): void {
    if (this.#switching) return;
    let undo = [...this.#steps.undo, this.#before(change)];
    let points = withRoleZones(this.#task.points, edited.points ?? this.#task.points);
    this.#setTask({ ...edited, points }, { undo, redo: [] });
    this.lastChange = { change, by: 'edit' };
  }

  #setTask(edited: Partial<EditedTask>, steps: Steps): void {
    let { points, rules, nextId } = { ...this.#task, ...edited };
    this.#copy = { points, rules, nextId, steps };
    this.#send({ type: 'edit', points, rules });
  }

  #send(
    command: QueuedCommand['command'],
    {
      steps = this.#steps,
      switches = false,
    }: Partial<Pick<QueuedCommand, 'steps' | 'switches'>> = {},
  ): void {
    this.failed = false;
    this.#preview = null;
    let accepted = this.#acceptedSteps;
    let taskId = this.navigation.task.id;
    this.#queue.push({ taskId, command, switches, steps, accepted, replied: false });
    if (!this.#sent) void this.#sendNext();
  }

  async #sendNext(): Promise<void> {
    let sent = this.#queue.shift();
    if (!sent) {
      this.#sent = null;
      this.#copy = null;
      return;
    }
    this.#sent = sent;
    // The last command opens the other task, which the copy of this one must not hide.
    if (this.#switching && this.#queue.length === 0) this.#copy = null;
    try {
      await this.#execute(sent);
    } catch (error) {
      if (this.#sent !== sent) return;
      console.warn('The task change was rejected', error);
      this.#dropEdits();
      this.failed = true;
      return;
    }
    // This also counts after a change of the mode, because the core of the old mode has the edit.
    sent.accepted.current = sent.steps;
    sent.replied = true;
    if (this.#sent === sent) this.#continue();
  }

  #execute({ taskId, command }: QueuedCommand): Promise<boolean> {
    switch (command.type) {
      case 'openTask':
        return this.client.openTask(command.id);
      case 'openNewTask':
        return this.client.openNewTask();
      case 'copyTask':
        return this.client.copyTask(command.id);
      case 'copyTaskAtTakeoff':
        return this.client.copyTaskAtTakeoff();
      case 'removeTask':
        return this.client.removeTask(command.id);
      case 'undoTaskRemoval':
        return this.client.undoTaskRemoval(command.id);
      case 'rename':
        return this.client.renameTask(command.id, command.name);
      default:
        return this.client.changeTask(taskId, command);
    }
  }

  /** Sends the next command if the core has replied to the last one and published its result. */
  #continue(): void {
    // The reply and the topic can arrive in either order.
    if (this.#sent?.replied && this.#isPublished(this.#sent)) void this.#sendNext();
  }

  /** Tells whether the core has published the task that this command opens. */
  #isSwitched({ taskId, command }: QueuedCommand): boolean {
    let { id } = this.navigation.task;
    return command.type === 'openTask' ? id === command.id : id !== taskId;
  }

  #isPublished(sent: QueuedCommand): boolean {
    let { command } = sent;
    let { task } = this.navigation;
    if (sent.switches) return this.#isSwitched(sent);
    if (command.type !== 'edit') return true;
    // An exact comparison would stop the queue after a rounding error.
    if (!contentMatches(command, task) || !limitsMatch(command, task)) return false;
    return command.points.every(({ id }, index) => id === task.points[index].id);
  }
}

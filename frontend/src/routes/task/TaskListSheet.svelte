<!--
@component
The sheet with all tasks of the pilot. A tap on a task opens it, a button in its row opens
`TaskDetailsSheet`, and another button opens a new task. It replaces `TaskSheet` while it is open.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { TaskId } from '#lib/protocol/generated/TaskId.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';

  import Button from '#lib/Button.svelte';
  import IconButton from '#lib/IconButton.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import FailureNotice from './FailureNotice.svelte';
  import { listedTasks, taskTitle } from './task-list';
  import TaskSummary from './TaskSummary.svelte';

  type Props = {
    /** The open task that the core published last. */
    task: PublishedTask;
    /** Has the points and the rules of the open task with the changes that the core has not published. */
    taskEditor: TaskEditor;
    /** The tasks that are not open, in any order. */
    otherTasks: OtherTask[];
    distanceUnit: DistanceUnit;
    /** The Unix milliseconds that tell which day is today. */
    now: number;
    /** See `FailureNotice`. */
    onSave?: () => void;
    /** See `FailureNotice`. */
    saving?: boolean;
    size: SheetSize;
    /** The scroll position of the list. See `MapSheet`. */
    scrollTop?: number;
    /** See `MapSheet`. */
    expandedHeaderHeight?: number;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Receives the ID of the task that the pilot tapped. This can be the open task. */
    onOpen: (id: TaskId) => void;
    /** Opens the page of the task with this ID. */
    onEdit: (id: TaskId) => void;
    /** Opens a new empty task. */
    onNew: () => void;
    /** Returns to the list of the points. */
    onBack: () => void;
    onClose: () => void;
  };

  let {
    task,
    taskEditor,
    otherTasks,
    distanceUnit,
    now,
    onSave,
    saving,
    size = $bindable(),
    scrollTop = $bindable(0),
    expandedHeaderHeight = $bindable(0),
    onCoveredArea,
    onOpen,
    onEdit,
    onNew,
    onBack,
    onClose,
  }: Props = $props();

  const tasks = $derived(listedTasks(task, taskEditor, otherTasks));
</script>

<MapSheet label={m.task_list()} bind:size bind:scrollTop bind:expandedHeaderHeight {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} back={{ label: m.back(), onclick: onBack }} {onClose}>
      <h1>{m.task_list()}</h1>
    </SheetHeader>
  {/snippet}

  {#snippet actions()}
    <div class="actions">
      <Button onclick={onNew}>
        <span class="i-mdi-plus" aria-hidden="true"></span>
        {m.task_new()}
      </Button>
    </div>
  {/snippet}

  <FailureNotice rejected={taskEditor.failed} {onSave} {saving} />
  <ul>
    {#each tasks as listed (listed.id)}
      {let active = $derived(listed.id === task.id)}
      <li class={{ active }}>
        <button
          type="button"
          aria-current={active ? 'true' : undefined}
          onclick={() => onOpen(listed.id)}
        >
          <TaskSummary task={listed} named {active} {distanceUnit} {now} />
        </button>
        <IconButton
          icon="i-mdi-dots-vertical"
          label={m.task_edit_named({ name: taskTitle(listed, distanceUnit) })}
          variant="plain"
          onclick={() => onEdit(listed.id)}
        />
      </li>
    {/each}
  </ul>
</MapSheet>

<style>
  h1 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font: var(--text-screen-title);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    padding-inline-end: var(--space-2);
    border-bottom: 1px solid var(--color-separator);
  }

  .active {
    box-shadow: inset 0.25rem 0 0 var(--color-success-text);
  }

  li > button {
    display: flex;
    flex: 1;
    align-items: center;
    min-width: 0;
    min-height: var(--target-flight);
    padding: var(--space-3) 0 var(--space-3) var(--space-4);
    border: 0;
    background: transparent;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  li > button:active {
    background: var(--color-control-surface-pressed);
  }

  li > button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .actions {
    display: grid;
  }

  .actions span {
    font-size: 1.5rem;
  }
</style>

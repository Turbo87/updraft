<!--
@component
The sheet with all tasks of the pilot. A tap on a task opens it, and a button opens a new one. It replaces
`TaskSheet` while it is open.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { TaskId } from '#lib/protocol/generated/TaskId.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { ListedTask } from './task-list';

  import Button from '#lib/Button.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { rulesText } from '#lib/task/rules.js';
  import FailureNotice from './FailureNotice.svelte';
  import { byLastEdit, dayText, taskTitle, turnpointsText } from './task-list';
  import TaskSketch from './TaskSketch.svelte';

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
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Receives the ID of the task that the pilot tapped. This can be the open task. */
    onOpen: (id: TaskId) => void;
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
    onCoveredArea,
    onOpen,
    onNew,
    onBack,
    onClose,
  }: Props = $props();

  const openTask = $derived({
    points: taskEditor.points,
    rules: taskEditor.rules,
    zones: task.zones,
  });
</script>

{#snippet row(id: TaskId, listed: ListedTask, editedAt?: number)}
  {let active = $derived(id === task.id)}
  {let turnpoints = $derived(turnpointsText(listed))}
  <li class={{ active }}>
    <button type="button" aria-current={active ? 'true' : undefined} onclick={() => onOpen(id)}>
      <TaskSketch points={listed.points} />
      <span class="text">
        <span class="title">{taskTitle(listed, distanceUnit)}</span>
        <span>
          {#if active}
            <strong>
              <span class="i-mdi-navigation" aria-hidden="true"></span>
              {m.task_active()}
            </strong> ·
          {/if}
          {rulesText(listed.rules)}
          {#if !active && editedAt !== undefined}· {dayText(editedAt, now)}{/if}
        </span>
        {#if turnpoints}<span class="turnpoints">{turnpoints}</span>{/if}
      </span>
    </button>
  </li>
{/snippet}

<MapSheet label={m.task_list()} bind:size {onCoveredArea}>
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
    {#if openTask.points.length > 0}{@render row(task.id, openTask)}{/if}
    {#each byLastEdit(otherTasks) as other (other.id)}
      {@render row(other.id, other, other.editedAt)}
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
    border-bottom: 1px solid var(--color-separator);
  }

  .active {
    box-shadow: inset 0.25rem 0 0 var(--color-success-text);
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: var(--target-flight);
    padding: var(--space-3) var(--space-4);
    border: 0;
    background: transparent;
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  button:active {
    background: var(--color-control-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
    overflow-wrap: anywhere;
  }

  .title {
    color: var(--color-text);
    font: var(--text-row-label);
  }

  .turnpoints {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  strong {
    color: var(--color-success-text);
    font-weight: 700;
  }

  strong span {
    display: inline-block;
    vertical-align: -0.125em;
  }

  .actions {
    display: grid;
  }

  .actions span {
    font-size: 1.5rem;
  }
</style>

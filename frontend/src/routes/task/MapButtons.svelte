<!--
@component
The buttons of the task editor on the map area that the sheet does not cover: "Show the whole task" at
the left, and undo and redo at the right. A short message between them names each change of the task.
-->

<script lang="ts">
  import type { TaskChange, TaskEditor } from '#lib/stores/task-editor.svelte.js';

  import { untrack } from 'svelte';

  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /**
     * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge of the
     * screen.
     */
    covered: { bottom: number; left: number };
    /** Whether the sheet covers the map. The message of a change from this time shows afterwards. */
    hidden?: boolean;
    taskEditor: TaskEditor;
    /** Shows the complete task on the map. Without it, the button is not visible. */
    onShowAll?: () => void;
  };

  let { covered, hidden = false, taskEditor, onShowAll }: Props = $props();

  /** The time for which a message shows, in milliseconds. */
  const MESSAGE_TIME = 3000;
  const CHANGE_TEXTS: Record<TaskChange, () => string> = {
    add: m.task_point_added,
    replace: m.task_point_replaced,
    remove: m.task_point_removed,
    move: m.task_order_changed,
    reverse: m.task_reversed,
    close: m.task_was_closed,
    open: m.task_was_opened,
    stop: m.task_all_points_removed,
  };

  /** A change from before this component. It has no message. */
  const earlierChange = untrack(() => taskEditor.lastChange);
  let message = $state('');
  $effect(() => {
    let { lastChange } = taskEditor;
    message = lastChange && lastChange !== earlierChange ? changeText(lastChange) : '';
    let timer = setTimeout(() => (message = ''), MESSAGE_TIME);
    return () => clearTimeout(timer);
  });

  function changeText({ change, by }: NonNullable<TaskEditor['lastChange']>): string {
    let text = CHANGE_TEXTS[change]();
    if (by === 'undo') return m.task_undone({ change: text });
    return by === 'redo' ? m.task_redone({ change: text }) : text;
  }
</script>

<div
  class={['buttons', { hidden }]}
  style:--covered-bottom="{covered.bottom}px"
  style:--covered-left="{covered.left}px"
>
  <div class="side">
    {#if onShowAll}
      <MapOverlayControl
        icon="i-mdi-fit-to-screen-outline"
        label={m.task_show_all()}
        onClick={onShowAll}
      />
    {/if}
  </div>
  <!-- Screen readers announce a message reliably only when its region exists before it. -->
  <p role="status">
    <!-- They also announce a message with the same text only when its element is new. -->
    {#key taskEditor.lastChange}
      {#if message}<span>{message}</span>{/if}
    {/key}
  </p>
  <div class="side">
    <!-- A button without a step keeps its place, so that a fast tap cannot hit the other button. -->
    {#if taskEditor.hasSteps}
      <MapOverlayControl
        icon="i-mdi-redo"
        label={m.task_redo()}
        disabled={!taskEditor.canRedo}
        onClick={() => taskEditor.redo()}
      />
      <MapOverlayControl
        icon="i-mdi-undo"
        label={m.task_undo()}
        disabled={!taskEditor.canUndo}
        onClick={() => taskEditor.undo()}
      />
    {/if}
  </div>
</div>

<style>
  .buttons {
    position: absolute;
    right: calc(1rem + var(--safe-area-right));
    bottom: calc(1rem + max(var(--covered-bottom), var(--safe-area-bottom)));
    left: calc(1rem + max(var(--covered-left), var(--safe-area-left)));
    display: grid;
    grid-template-columns: var(--target-flight) 1fr var(--target-flight);
    gap: var(--space-2);
    align-items: end;
  }

  .hidden {
    visibility: hidden;
  }

  .side {
    display: grid;
    gap: var(--space-2);
    pointer-events: auto;
  }

  p {
    display: grid;
    /* A message with one line is in the middle of the lower buttons. */
    min-height: var(--target-flight);
    margin: 0;
    place-items: center;
  }

  span {
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-card);
    background: var(--color-map-overlay-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-map-overlay-text);
    font: var(--text-row-label);
    text-align: center;
    text-wrap: balance;
    overflow-wrap: anywhere;
  }
</style>

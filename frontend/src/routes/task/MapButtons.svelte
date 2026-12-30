<!--
@component
The buttons of the task editor on the map area that the sheet does not cover: "Show the whole task" at
the left, and undo and redo at the right. A short message between them names each change of the task,
and a hint shows while there is no message.
-->

<script lang="ts">
  import type { TaskChange, TaskEditor } from '#lib/stores/task-editor.svelte.js';

  import { onDestroy, untrack } from 'svelte';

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
    /** Whether undo and redo show. Without them, the message of a change still shows. */
    showsHistory?: boolean;
    /** Whether the task shows a new point that "Undo" takes away. */
    previewing?: boolean;
    /** Tells what the pilot can do on the map, or `undefined` for no hint. With it, an added point has no message. */
    hint?: string;
    /** Shows the complete task on the map. Without it, the button is not visible. */
    onShowAll?: () => void;
  };

  let {
    covered,
    hidden = false,
    taskEditor,
    showsHistory = true,
    previewing = false,
    hint,
    onShowAll,
  }: Props = $props();

  /** The time for which a message shows, in milliseconds. */
  const MESSAGE_TIME = 3000;
  const CHANGE_TEXTS: Record<TaskChange, () => string> = {
    add: m.task_point_added,
    insert: m.task_point_inserted,
    replace: m.task_point_replaced,
    relocate: m.task_point_moved,
    remove: m.task_point_removed,
    move: m.task_order_changed,
    reverse: m.task_reversed,
    close: m.task_was_closed,
    open: m.task_was_opened,
    zone: m.task_zone_changed,
    ruleSet: m.task_rules_changed,
    minimumTime: m.task_minimum_time_changed,
    maximumStartHeight: m.task_maximum_start_height_changed,
    maximumStartSpeed: m.task_maximum_start_speed_changed,
    minimumFinishHeight: m.task_minimum_finish_height_changed,
  };

  let message = $state.raw<{ text: string } | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(timer));

  /** Shows a message for 3 seconds. It replaces the hint and the previous message. */
  export function showMessage(text: string): void {
    message = { text };
    clearTimeout(timer);
    timer = setTimeout(() => (message = null), MESSAGE_TIME);
  }

  /** A change from before this component. It has no message. */
  let handledChange = untrack(() => taskEditor.lastChange);
  $effect(() => {
    let { lastChange } = taskEditor;
    if (lastChange === handledChange) return;
    handledChange = lastChange;
    // The map shows a new point already, and a message for each tap would always cover the hint.
    let isTap = lastChange?.change === 'add' && lastChange.by === 'edit';
    if (lastChange && !(isTap && untrack(() => hint))) showMessage(changeText(lastChange));
    else message = null;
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
    {#key message}
      {#if message}<span>{message.text}</span>
      {:else if hint}<span class="hint">{hint}</span>{/if}
    {/key}
  </p>
  <div class="side">
    <!-- A button without a step keeps its place, so that a fast tap cannot hit the other button. -->
    {#if showsHistory && (taskEditor.hasSteps || previewing)}
      <MapOverlayControl
        icon="i-mdi-redo"
        label={m.task_redo()}
        disabled={!taskEditor.canRedo}
        onClick={() => taskEditor.redo()}
      />
      <MapOverlayControl
        icon="i-mdi-undo"
        label={m.task_undo()}
        disabled={!taskEditor.canUndo && !previewing}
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
    /* A tap on the text must not change the task below it. */
    pointer-events: auto;
  }

  .hint {
    background: var(--color-action-primary-surface);
    color: var(--color-action-primary-text);
  }
</style>

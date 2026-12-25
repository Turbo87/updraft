<!--
@component
The buttons of the task editor on the map area that the sheet does not cover: "Show the whole task" at
the left, and undo and redo at the right.
-->

<script lang="ts">
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';

  import MapOverlayControl from '#lib/MapOverlayControl.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /**
     * The screen area that the sheet covers, in CSS pixels from the bottom and the left edge of the
     * screen.
     */
    covered: { bottom: number; left: number };
    taskEditor: TaskEditor;
    /** Shows the complete task on the map. Without it, the button is not visible. */
    onShowAll?: () => void;
  };

  let { covered, taskEditor, onShowAll }: Props = $props();
</script>

<div
  class="buttons"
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
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
  }

  .side {
    display: grid;
    gap: var(--space-2);
    pointer-events: auto;
  }
</style>

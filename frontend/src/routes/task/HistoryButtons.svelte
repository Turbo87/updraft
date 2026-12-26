<!--
@component
The buttons for undo and redo in a sheet that covers the map. See `MapButtons` for the ones on the
map.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';

  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    taskEditor: TaskEditor;
    variant?: ComponentProps<typeof IconButton>['variant'];
    /** Runs the action of a tap. A sheet can ignore taps with it. */
    onTap?: (event: MouseEvent, action: () => void) => void;
  };

  let { taskEditor, variant, onTap = (_, action) => action() }: Props = $props();
</script>

<div>
  <IconButton
    icon="i-mdi-redo"
    label={m.task_redo()}
    {variant}
    disabled={!taskEditor.canRedo}
    onclick={(event) => onTap(event, () => taskEditor.redo())}
  />
  <IconButton
    icon="i-mdi-undo"
    label={m.task_undo()}
    {variant}
    disabled={!taskEditor.canUndo}
    onclick={(event) => onTap(event, () => taskEditor.undo())}
  />
</div>

<style>
  div {
    display: flex;
    gap: var(--space-2);
  }
</style>

<!--
@component
The page of one task in the list, on which the pilot gives it a name, copies it, or removes it. It replaces
`TaskListSheet` while it is open.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { TaskName } from '#lib/protocol/generated/TaskName.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { ListedTask } from './task-list';

  import { onDestroy, untrack } from 'svelte';

  import Button from '#lib/Button.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { MAX_TASK_NAME_LENGTH } from '#lib/text-limits.js';
  import TextField from '#lib/TextField.svelte';
  import FailureNotice from './FailureNotice.svelte';
  import TaskSummary from './TaskSummary.svelte';

  type Props = {
    /** The text field starts with its name and does not follow later changes, so another task needs a new page. */
    task: ListedTask;
    /** Whether the task is the open one. */
    active: boolean;
    distanceUnit: DistanceUnit;
    /** The Unix milliseconds that tell which day is today. */
    now: number;
    /** See `FailureNotice`. */
    rejected: boolean;
    /** See `FailureNotice`. */
    onSave?: () => void;
    /** See `FailureNotice`. */
    saving?: boolean;
    size: SheetSize;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Runs when the text field gets the focus. The sheet must then be high enough for it. */
    onFocus: () => void;
    /** Receives the new name, or `null` when the pilot removed it. */
    onRename: (name: TaskName | null) => void;
    /** Opens a copy of the task. A changed name comes before this. */
    onCopy: () => void;
    /** Removes the task, which has the name from the text field. A changed name comes before this. */
    onRemove: (task: ListedTask) => void;
    /** Returns to the list. */
    onBack: () => void;
    onClose: () => void;
  };

  let {
    task,
    active,
    distanceUnit,
    now,
    rejected,
    onSave,
    saving,
    size = $bindable(),
    onCoveredArea,
    onFocus,
    onRename,
    onCopy,
    onRemove,
    onBack,
    onClose,
  }: Props = $props();

  let name = $state(untrack(() => task.name ?? ''));
  let sentName = untrack(() => name);

  function rename() {
    name = name.trim();
    if (name === sentName) return;
    sentName = name;
    onRename(name || null);
  }

  // The system Back closes the page while the field has the focus.
  onDestroy(rename);

  let form = $state<HTMLFormElement>();

  /**
   * Keeps the field in view when the on-screen keyboard makes the screen lower. The browser does not do
   * this in each case.
   */
  function showFocusedField() {
    form?.querySelector(':focus')?.scrollIntoView({ block: 'nearest' });
  }

  function leaveField(event: SubmitEvent & { currentTarget: HTMLFormElement }) {
    event.preventDefault();
    event.currentTarget.querySelector('input')?.blur();
  }
</script>

<svelte:window onresize={showFocusedField} />

<MapSheet label={m.task_edit()} bind:size {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} back={{ label: m.back(), onclick: onBack }} {onClose}>
      <h1>{m.task_edit()}</h1>
    </SheetHeader>
  {/snippet}

  <FailureNotice {rejected} {onSave} {saving} />
  <div class="details">
    <!--
      The form makes Enter leave the field. This saves the name and closes the keyboard. The number of a copy can
      make the name longer than `maxlength`, and the validation of the browser would then stop Enter.
    -->
    <form bind:this={form} novalidate onsubmit={leaveField}>
      <TextField
        label={m.task_name()}
        autocomplete="off"
        enterkeyhint="done"
        maxlength={MAX_TASK_NAME_LENGTH}
        spellcheck={false}
        onfocus={onFocus}
        onblur={rename}
        bind:value={name}
      />
    </form>
    <TaskSummary {task} {active} {distanceUnit} {now} />
    <div class="buttons">
      <Button variant="secondary" onclick={onCopy}>
        <span class="i-mdi-content-copy" aria-hidden="true"></span>
        {m.task_copy()}
      </Button>
      <Button variant="secondary" onclick={() => onRemove({ ...task, name: name || undefined })}>
        <span class="i-mdi-delete-outline" aria-hidden="true"></span>
        {m.task_remove()}
      </Button>
    </div>
  </div>
</MapSheet>

<style>
  h1 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font: var(--text-screen-title);
  }

  .details {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
    padding: var(--space-3) var(--space-4) var(--space-4);
  }

  .buttons {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-2);
  }

  .buttons span {
    font-size: 1.5rem;
  }
</style>

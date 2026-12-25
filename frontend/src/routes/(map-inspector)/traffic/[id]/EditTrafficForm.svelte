<!--
@component
The form for the data of a traffic target that the pilot entered. A field shows the entered value,
else the received value. Only a text that the pilot changed becomes an entered value, so the form
follows a new received value while it is open.
-->

<script lang="ts">
  import type { EnteredValues } from '#lib/protocol/generated/EnteredValues.js';
  import type { ReceivedValues } from '#lib/protocol/generated/ReceivedValues.js';
  import type { ReceivedValueSource } from '#lib/protocol/generated/ReceivedValueSource.js';
  import type { FieldKey } from './entered-fields';

  import { tick } from 'svelte';

  import Button from '#lib/Button.svelte';
  import { focusNextField } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import TextField from '#lib/TextField.svelte';
  import { FIELDS, formatFrequency, isChanged, receivedValue } from './entered-fields';

  type Props = {
    /** The stored values, or `undefined` for an aircraft without a record. */
    entered?: EnteredValues;
    received: ReceivedValues;
    onSave: (values: EnteredValues) => Promise<void>;
  };

  let { entered, received, onSave }: Props = $props();

  const SOURCE_NAMES: Record<ReceivedValueSource, string> = {
    broadcast: 'FLARM',
    database: 'FlarmNet',
    ogn: 'OGN',
  };

  /** The texts that the pilot changed since the form opened. */
  let texts = $state<Partial<Record<FieldKey, string>>>({});
  let frequencyProblem = $state<string>();
  let failed = $state(false);
  let pending = $state(false);

  let form: HTMLFormElement;

  /**
   * Scrolls to the focused field after a tap on it, after the on-screen keyboard opens, and after the
   * phone rotates. The browser does not do this in each case, and it ignores the sticky button.
   */
  function showFocusedField(): void {
    form.querySelector(':focus')?.scrollIntoView({ block: 'nearest' });
  }

  function fieldText(key: FieldKey): string {
    return texts[key] ?? entered?.[key] ?? receivedValue(key, received)?.text ?? '';
  }

  /** Returns the received value and its source for a field that shows another value. */
  function receivedHint(key: FieldKey): string | undefined {
    let value = receivedValue(key, received);
    let text = fieldText(key);
    if (!value || !text.trim() || !isChanged(key, text, received)) return undefined;
    return `${SOURCE_NAMES[value.source]}: ${value.text}`;
  }

  function enteredValue(key: FieldKey): string | null {
    let text = texts[key];
    return text === undefined ? (entered?.[key] ?? null) : text.trim() || null;
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (pending) return;
    let text = enteredValue('frequency');
    let frequency = text && formatFrequency(text);
    frequencyProblem = text && !frequency ? m.frequency_invalid() : undefined;
    if (frequencyProblem) {
      await tick();
      form.querySelector<HTMLInputElement>('[aria-invalid=true]')?.focus();
      return;
    }

    pending = true;
    failed = false;
    try {
      await onSave({
        competitionId: enteredValue('competitionId'),
        registration: enteredValue('registration'),
        pilot: enteredValue('pilot'),
        aircraftModel: enteredValue('aircraftModel'),
        frequency,
        note: enteredValue('note'),
      });
    } catch {
      failed = true;
    } finally {
      pending = false;
    }
  }
</script>

<svelte:window onresize={showFocusedField} />

<!-- The fields handle Enter, so the form needs no keyboard access of its own. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form bind:this={form} onsubmit={save} onkeydown={focusNextField} onfocusin={showFocusedField}>
  {#each FIELDS as { key, label, attributes }, index (key)}
    <TextField
      {...attributes}
      type="text"
      label={label()}
      placeholder={receivedValue(key, received)?.text}
      hint={receivedHint(key)}
      error={key === 'frequency' ? frequencyProblem : undefined}
      autocomplete="off"
      spellcheck={key === 'note'}
      enterkeyhint={index === FIELDS.length - 1 ? 'done' : 'next'}
      oninput={() => {
        if (key === 'frequency') frequencyProblem = undefined;
      }}
      bind:value={() => fieldText(key), (text) => (texts[key] = text)}
    />
  {/each}
  {#if failed}<p role="alert">{m.change_failed()}</p>{/if}
  <div class="save">
    <Button type="submit" size="large" disabled={pending} loading={pending}>{m.save()}</Button>
  </div>
</form>

<style>
  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  p {
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
    font-weight: 500;
  }

  /* A focused field scrolls to a place above the sticky button, with its hint or its error. */
  form :global(input) {
    scroll-margin-block: 2.5rem 7rem;
  }

  .save {
    display: grid;
  }

  /*
   * In a sheet, the button is in a bar that stays visible above the on-screen keyboard. The bar
   * covers the padding of the sheet. The query is the one of `SheetDialog`.
   */
  @media not all and (min-width: 48rem) and (min-height: 36rem) {
    .save {
      --sheet-padding-bottom: calc(var(--space-5) + var(--safe-area-bottom));
      position: sticky;
      bottom: calc(-1 * var(--sheet-padding-bottom));
      margin: 0 calc(-1 * var(--space-5)) calc(-1 * var(--sheet-padding-bottom));
      padding: var(--space-2) var(--space-5) calc(var(--space-2) + var(--safe-area-bottom));
      border-top: 1px solid var(--color-separator);
      background: var(--color-card-surface);
    }
  }

  /* A phone in landscape has little height but space for two columns. */
  @media (orientation: landscape) and (max-height: 36rem) {
    form {
      grid-template-columns: repeat(2, minmax(0, 1fr));
      align-items: start;
    }

    p,
    .save {
      grid-column: 1 / -1;
    }
  }

  /* Above the on-screen keyboard in landscape, a sticky button would cover the fields. */
  @media (max-height: 19rem) {
    .save {
      position: static;
    }

    form :global(input) {
      scroll-margin-block-end: 3rem;
    }
  }
</style>

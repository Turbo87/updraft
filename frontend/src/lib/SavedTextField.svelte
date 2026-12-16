<script lang="ts">
  import type { ComponentProps } from 'svelte';

  import { m } from '#lib/paraglide/messages.js';
  import TextField from '#lib/TextField.svelte';

  type Props = Pick<
    ComponentProps<typeof TextField>,
    | 'label'
    | 'labelHidden'
    | 'onfocus'
    | 'unit'
    | 'placeholder'
    | 'inputmode'
    | 'autocapitalize'
    | 'spellcheck'
  > & {
    /** The stored text. */
    value: string;
    onSave: (text: string) => Promise<void>;
    /** Returns the form of the text that `onSave` receives. */
    normalize?: (text: string) => string;
    /** Returns why the text cannot be saved. */
    validate?: (text: string) => string | undefined;
    hint?: (text: string) => string | undefined;
  };

  let {
    value,
    onSave,
    normalize = (text) => text.trim(),
    validate,
    hint,
    ...attributes
  }: Props = $props();

  let text = $derived(value);
  let problem = $state<string>();

  let normalized = $derived(normalize(text));

  /** Replaces the text and saves it. */
  export function replace(replacement: string): void {
    text = replacement;
    void save();
  }

  async function save(): Promise<void> {
    let saved = normalized;
    if (saved !== value) {
      problem = validate?.(saved);
      if (problem) return;
      try {
        await onSave(saved);
      } catch {
        problem = m.change_failed();
        return;
      }
    }
    problem = undefined;
    // The pilot can already have changed the text again.
    if (normalized === saved) text = value;
  }

  function leaveField(event: SubmitEvent & { currentTarget: HTMLFormElement }): void {
    event.preventDefault();
    event.currentTarget.querySelector('input')?.blur();
  }
</script>

<!-- The form makes Enter leave the field. This saves the text and closes the keyboard. -->
<form onsubmit={leaveField}>
  <TextField
    {...attributes}
    autocomplete="off"
    enterkeyhint="done"
    hint={hint?.(normalized)}
    error={problem}
    oninput={() => (problem = undefined)}
    onblur={() => void save()}
    bind:value={text}
  />
</form>

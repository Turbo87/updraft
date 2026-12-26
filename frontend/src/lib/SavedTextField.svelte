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
    | 'maxlength'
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
  /** Why the text was not saved. Like the text, it is reset when the stored text changes. */
  let problem = $derived.by<string | undefined>(() => {
    void value;
    return undefined;
  });

  let normalized = $derived(normalize(text));
  let form = $state<HTMLFormElement>();

  /** Replaces the text and saves it. */
  export function replace(replacement: string): void {
    text = replacement;
    void save();
  }

  /**
   * Adds or removes the minus sign of a number and saves the text. While the pilot types,
   * the text is saved only when the pilot leaves the field.
   */
  export function changeSign(): void {
    text = text.startsWith('-') ? text.slice(1) : `-${text}`;
    problem = undefined;
    let input = form?.querySelector('input');
    if (input === document.activeElement) return;
    if (text === '-') input?.focus();
    else void save();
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
<form bind:this={form} onsubmit={leaveField}>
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

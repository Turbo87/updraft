<script lang="ts">
  type Props = {
    label: string;
    description?: string;
    value: number;
    min: number;
    max?: number;
    step?: number | 'any';
    /** Saves a valid number. The field is disabled until this ends, and then shows `value` again. */
    onChange: (value: number) => Promise<void>;
    invalidMessage: () => string;
    errorMessage: () => string;
  };

  let {
    label,
    description,
    value,
    min,
    max,
    step = 'any',
    onChange,
    invalidMessage,
    errorMessage,
  }: Props = $props();

  const descriptionId = $props.id();

  let saving = $state(false);
  let error = $state<'invalid' | 'failed' | null>(null);

  async function change(event: Event & { currentTarget: HTMLInputElement }) {
    let input = event.currentTarget;
    if (input.value === '' || !input.validity.valid) {
      error = 'invalid';
      return;
    }
    saving = true;
    error = null;
    try {
      await onChange(input.valueAsNumber);
    } catch {
      error = 'failed';
    } finally {
      input.value = String(value);
      saving = false;
    }
  }
</script>

<div>
  <label>
    <span>{label}</span>
    <input
      type="number"
      {min}
      {max}
      {step}
      {value}
      disabled={saving}
      aria-invalid={error ? 'true' : undefined}
      aria-describedby={description ? descriptionId : undefined}
      onchange={change}
    />
  </label>
  {#if description}
    <p id={descriptionId} class="description">{description}</p>
  {/if}
  {#if error}
    <p role="alert">{error === 'invalid' ? invalidMessage() : errorMessage()}</p>
  {/if}
</div>

<style>
  label {
    display: grid;
    gap: var(--space-2);
  }
  label span {
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }
  input {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--target-min);
    padding-inline: 0.875rem;
    border: 1px solid var(--color-border-strong);
    border-radius: var(--radius-control);
    background: var(--color-screen-surface);
    color: var(--color-text);
    font: var(--text-input);
  }
  .description {
    margin: var(--space-2) 0 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }
  input:focus-visible {
    outline: 2px solid var(--color-focus-ring);
  }
</style>

<!--
@component
A checkbox that assistive technology announces as a switch. Put it into a `<label>`.

`--checkbox-border` sets the color of the border while the checkbox is off.
-->

<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  type Props = Pick<HTMLInputAttributes, 'checked' | 'disabled' | 'onchange'>;

  let props: Props = $props();
</script>

<span class="checkbox">
  <input {...props} type="checkbox" role="switch" />
  <span aria-hidden="true" class="visual">
    <span class="i-mdi-check-bold"></span>
  </span>
</span>

<style>
  .checkbox {
    position: relative;
    display: inline-flex;
    flex: 0 0 auto;
    width: 1.5rem;
    height: 1.5rem;
  }

  input {
    position: absolute;
    z-index: 1;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  .visual {
    display: inline-flex;
    width: 100%;
    height: 100%;
    align-items: center;
    justify-content: center;
    border: 2px solid var(--checkbox-border, var(--color-border-strong));
    border-radius: 0.1875rem;
    background: var(--color-card-surface);
    color: var(--color-white);
    pointer-events: none;
  }

  .visual > span {
    font-size: 1.25rem;
    line-height: 1;
    opacity: 0;
  }

  input:checked + .visual {
    border-color: var(--color-action-primary-surface);
    background: var(--color-action-primary-surface);
  }

  input:checked + .visual > span {
    opacity: 1;
  }

  input:focus-visible + .visual {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  input:disabled {
    cursor: wait;
  }

  input:disabled + .visual {
    opacity: 0.55;
  }
</style>

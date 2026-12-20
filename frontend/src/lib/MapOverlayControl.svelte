<script lang="ts">
  import type { ResolvedPathname } from '$app/types';

  type CommonProps = {
    icon: string;
    label: string;
    class?: string;
  };

  type Props = CommonProps &
    (
      | { href: ResolvedPathname; onClick?: never; pressed?: never }
      | {
          href?: never;
          onClick: () => void;
          /** The state of a toggle button, or `undefined` for another button. */
          pressed?: boolean;
        }
    );

  let { icon, label, href, onClick, pressed, class: className }: Props = $props();
</script>

{#snippet content()}
  <span aria-hidden="true" class={[icon, 'icon']}></span>
{/snippet}

{#if href}
  <a aria-label={label} class={['map-overlay-control', className]} {href}>
    {@render content()}
  </a>
{:else}
  <button
    type="button"
    aria-label={label}
    aria-pressed={pressed}
    class={['map-overlay-control', className]}
    onclick={onClick}
  >
    {@render content()}
  </button>
{/if}

<style>
  .map-overlay-control {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--target-flight);
    height: var(--target-flight);
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--color-map-overlay-scrim);
    box-shadow: var(--shadow-overlay);
    color: var(--color-map-overlay-text);
    cursor: pointer;
    text-decoration: none;
    transition: background-color var(--duration-fast) var(--ease-standard);
  }

  .map-overlay-control:active {
    background: var(--color-map-overlay-scrim-pressed);
  }

  .map-overlay-control[aria-pressed='true'] {
    background: var(--color-map-overlay-scrim-pressed);
  }

  .map-overlay-control[aria-pressed='false'] .icon {
    opacity: 0.5;
  }

  .map-overlay-control:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .icon {
    width: 1.75rem;
    height: 1.75rem;
    font-size: 1.75rem;
  }

  @media (prefers-reduced-motion: reduce) {
    .map-overlay-control {
      transition: none;
    }
  }
</style>

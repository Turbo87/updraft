<script module lang="ts">
  /** The scroll position in CSS pixels at which the pilot left each screen, by its path. */
  const scrollPositions: Record<string, number> = {};
</script>

<script lang="ts">
  import type { AfterNavigate } from '$app/navigation';
  import type { ResolvedPathname } from '$app/types';
  import type { Snippet } from 'svelte';

  import { afterNavigate, beforeNavigate } from '$app/navigation';

  import { getReplayContext } from './replay/replay-context';
  import ReplayBadge from './replay/ReplayBadge.svelte';

  type BackTarget =
    | { backHref: ResolvedPathname; onBack?: never }
    | { backHref?: never; onBack: (event: MouseEvent) => void };

  type Props = BackTarget & {
    actions?: Snippet;
    responsiveActions?: boolean;
    backLabel: string;
    children: Snippet;
    title: string;
    /** Shows below the title, for example the aircraft that the screen belongs to. */
    subtitle?: string;
  };

  let {
    actions,
    responsiveActions = false,
    backHref,
    backLabel,
    children,
    onBack,
    title,
    subtitle,
  }: Props = $props();

  const replay = getReplayContext();
  const replaying = $derived(Boolean(replay?.current));

  let main = $state<HTMLElement>();

  /** The back control is a link, so its navigation is not a step back in the browser history. */
  function goesBack(navigation: AfterNavigate): boolean {
    if (navigation.type === 'popstate') return true;
    if (navigation.type !== 'link') return false;
    let { target } = navigation.event;
    return target instanceof Element && target.closest('.back-control') !== null;
  }

  // Some fields save when they lose the focus. After the system Back, SvelteKit takes the focus away
  // only when the route has changed. A save at that time can update the old screen without the data
  // of its route, and the app then shows an error page.
  beforeNavigate(() => {
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
  });

  // SvelteKit restores only the scroll position of the window, but here `main` scrolls.
  beforeNavigate(({ from }) => {
    if (from && main) scrollPositions[from.url.pathname] = main.scrollTop;
  });
  afterNavigate((navigation) => {
    if (!navigation.to || !main || !goesBack(navigation)) return;
    main.scrollTop = scrollPositions[navigation.to.url.pathname] ?? 0;
  });
</script>

<div class="screen-scaffold" class:responsive-actions={responsiveActions} class:replaying>
  <header>
    {#if backHref}
      <a class="back-control" aria-label={backLabel} href={backHref}>
        <span aria-hidden="true" class="i-mdi-arrow-left"></span>
      </a>
    {:else}
      <button class="back-control" aria-label={backLabel} type="button" onclick={onBack}>
        <span aria-hidden="true" class="i-mdi-arrow-left"></span>
      </button>
    {/if}
    <div class="titles">
      <h1>{title}</h1>
      {#if subtitle}<p>{subtitle}</p>{/if}
    </div>
    {#if responsiveActions && actions}
      <div class="header-actions">{@render actions()}</div>
    {/if}
    {#if replaying}<ReplayBadge />{/if}
  </header>

  <!-- The scrolling region must be keyboard-focusable. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <main bind:this={main} class={{ 'without-actions': !actions }} tabindex="0">
    <div class="content">{@render children()}</div>
  </main>

  {#if actions}
    <footer>
      <div class="actions">{@render actions()}</div>
    </footer>
  {/if}
</div>

<style>
  .screen-scaffold {
    box-sizing: border-box;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    width: 100%;
    height: 100%;
    min-height: 0;
    background: var(--color-screen-surface);
    color: var(--color-text);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    padding-block-start: var(--safe-area-top);
    padding-inline: calc(var(--space-2) + var(--safe-area-left))
      calc(var(--space-2) + var(--safe-area-right));
    border-block-end: 1px solid var(--color-border);
    background: var(--color-screen-surface);
  }

  .back-control {
    box-sizing: border-box;
    display: inline-flex;
    flex: 0 0 auto;
    align-items: center;
    justify-content: center;
    width: var(--button-height-flight);
    height: var(--button-height-flight);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    cursor: pointer;
    text-decoration: none;
  }

  .back-control:active {
    background: var(--color-control-surface-pressed);
  }

  .back-control span {
    font-size: 1.75rem;
    line-height: 1;
  }

  h1 {
    min-width: 0;
    margin: 0;
    overflow: hidden;
    color: var(--color-text);
    font: var(--text-screen-title);
    letter-spacing: -0.01em;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .titles {
    min-width: 0;
  }

  /* The badge leaves less space, so a long title gets a second line. */
  .replaying h1 {
    font-size: 1.3125rem;
    line-height: 1.15;
    white-space: normal;
  }

  .titles p {
    margin: 0;
    overflow: hidden;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  main {
    min-height: 0;
    overflow-y: auto;
    background: var(--color-screen-surface-sunken);
  }

  .content {
    --content-inset-start: calc(var(--space-5) + var(--safe-area-left));
    --content-inset-end: calc(var(--space-5) + var(--safe-area-right));
    width: min(100%, 34rem);
    margin-inline: auto;
    padding-block: var(--space-4) var(--space-6);
    padding-inline: var(--content-inset-start) var(--content-inset-end);
  }

  .without-actions .content {
    padding-block-end: calc(var(--space-6) + var(--safe-area-bottom));
  }

  footer {
    padding: var(--space-3) calc(var(--space-4) + var(--safe-area-right))
      calc(var(--space-3) + var(--safe-area-bottom)) calc(var(--space-4) + var(--safe-area-left));
    border-block-start: 1px solid var(--color-border);
    background: var(--color-screen-surface);
  }

  .actions {
    display: flex;
    gap: var(--space-2);
    width: min(100%, 34rem);
    margin-inline: auto;
  }
  .header-actions {
    display: none;
    margin-inline-start: auto;
  }

  /* The open on-screen keyboard leaves this little height in landscape. The actions then scroll
     with the content, because they would otherwise cover the focused field. */
  @media (max-height: 19rem) {
    .screen-scaffold {
      display: block;
      overflow-y: auto;
      scroll-padding-block-start: calc(var(--button-height-flight) + var(--safe-area-top));
    }

    header {
      position: sticky;
      z-index: 1;
      top: 0;
    }

    main {
      overflow-y: visible;
    }
  }

  @media (min-width: 545px) {
    .header-actions {
      display: flex;
    }
    .responsive-actions footer {
      display: none;
    }
    .responsive-actions .content {
      padding-block-end: calc(var(--space-6) + var(--safe-area-bottom));
    }
  }
</style>

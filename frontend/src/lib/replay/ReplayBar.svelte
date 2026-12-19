<!--
@component
The controls of a replay in a card that floats over the bottom of the map.

The Replay tag collapses the card. It is in the lower left corner of the card and stays in the same
place.
-->

<script lang="ts">
  import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';

  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    status: ReplayStatus;
    onPlayingChange: (playing: boolean) => void;
    onStop: () => void;
    /** Reports the height at the bottom of the map that other controls must keep free, in CSS pixels. */
    onCoverChange: (pixels: number) => void;
    /** A control at the center of the bottom edge is visible, which does not fit beside the card. */
    hasCenterControl?: boolean;
  };

  let {
    status,
    onPlayingChange,
    onStop,
    onCoverChange,
    hasCenterControl = false,
  }: Props = $props();

  /** The space between the card and the map edge, in CSS pixels. */
  const MARGIN = 8;
  /** The space that Return to position needs beside the card, in CSS pixels. */
  const BESIDE = 88;

  let collapsed = $state(false);
  let mapWidth = $state(0);
  let width = $state(0);
  let height = $state(0);

  const playing = $derived(status.playback === 'playing');
  const ended = $derived(status.playback === 'ended');
  /** `12:39:32`, in UTC. */
  const clock = $derived(new Date(status.unixMilliseconds).toISOString().slice(11, 19));
  const tagLabel = $derived(
    [
      m.replay(),
      clock,
      ...(ended ? [m.replay_ended()] : []),
      collapsed ? m.replay_show_controls() : m.replay_hide_controls(),
    ].join(', '),
  );

  const covers = $derived(hasCenterControl || mapWidth - width < BESIDE);
  $effect(() => onCoverChange(covers ? height + MARGIN : 0));
  $effect(() => () => onCoverChange(0));
</script>

<div class="space" bind:clientWidth={mapWidth}></div>
<section
  class={['player', { collapsed }]}
  aria-label={m.replay()}
  bind:offsetWidth={width}
  bind:offsetHeight={height}
>
  <button
    type="button"
    class="tag"
    aria-expanded={!collapsed}
    aria-label={tagLabel}
    onclick={() => (collapsed = !collapsed)}
  >
    <span class="name">
      <span class="word">
        {m.replay()}
        <span aria-hidden="true" class={collapsed ? 'i-mdi-chevron-up' : 'i-mdi-chevron-down'}
        ></span>
      </span>
      <strong>{clock}</strong>
    </span>
    {#if collapsed && !playing}
      <span class="state">
        {#if ended}{m.replay_ended()}{:else}<span aria-hidden="true" class="i-mdi-pause"
          ></span>{/if}
      </span>
    {/if}
  </button>
  {#if !collapsed}
    <button
      type="button"
      class="play"
      aria-label={playing ? m.replay_pause() : m.replay_play()}
      disabled={ended}
      onclick={() => onPlayingChange(!playing)}
    >
      <span aria-hidden="true" class={playing ? 'i-mdi-pause' : 'i-mdi-play'}></span>
    </button>
    {#if ended}<span class="ended">{m.replay_ended()}</span>{/if}
    <button type="button" class="stop" aria-label={m.replay_stop()} onclick={onStop}>
      <span aria-hidden="true" class="i-mdi-stop"></span>
    </button>
  {/if}
</section>

<style>
  .player {
    --accent: light-dark(var(--color-violet-700), var(--color-violet-800));
    --accent-pressed: light-dark(var(--color-violet-800), var(--color-violet-700));
    --accent-line: light-dark(var(--color-violet-700), var(--color-violet-400));
    --accent-subtle: light-dark(var(--color-violet-100), var(--color-violet-950));
    --accent-subtle-pressed: light-dark(var(--color-violet-200), var(--color-violet-900));
    --accent-subtle-text: light-dark(var(--color-violet-900), var(--color-violet-200));
    --edge: 8px;

    position: absolute;
    right: calc(var(--edge) + var(--safe-area-right));
    bottom: calc(var(--edge) + var(--safe-area-bottom));
    left: calc(var(--edge) + var(--safe-area-left));
    /* Large text widens the tag, so the buttons wrap above it. */
    display: flex;
    flex-wrap: wrap-reverse;
    align-items: center;
    gap: var(--space-1) 10px;
    box-sizing: border-box;
    padding: 6px;
    border: 2px solid var(--accent-line);
    border-radius: var(--radius-sheet);
    background: var(--color-map-overlay-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-map-overlay-text);
    font-variant-numeric: tabular-nums;
    pointer-events: auto;
    animation: appear var(--duration-base) var(--ease-standard);
  }

  .space {
    position: absolute;
    right: 0;
    left: 0;
    height: 0;
  }

  /* The frame keeps its space, so that the tag does not move. */
  .player.collapsed {
    right: auto;
    border-color: transparent;
    background: none;
    box-shadow: none;
    pointer-events: none;
    animation: none;
  }

  @keyframes appear {
    from {
      opacity: 0;
      transform: translateY(0.75rem);
    }
  }

  button {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: 48px;
    height: 48px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-control-surface-raised);
    color: inherit;
    cursor: pointer;
    touch-action: manipulation;
    user-select: none;
  }

  button:active {
    background: var(--color-action-secondary-surface-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .tag {
    width: auto;
    justify-content: flex-start;
    padding: 0 9px;
    background: var(--accent);
    color: var(--color-white);
    font-variant-numeric: tabular-nums;
    text-align: start;
    white-space: nowrap;
    pointer-events: auto;
  }

  .tag:active {
    background: var(--accent-pressed);
  }

  .collapsed .tag {
    box-shadow: var(--shadow-overlay);
  }

  .name {
    display: grid;
    font: 700 1rem / 1.05 var(--font-ui);
  }

  .word {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .word span {
    margin: -0.25rem -4px -0.25rem 0;
    font-size: 1.25rem;
    line-height: 1;
  }

  .name strong {
    font: 700 1.3125rem / 1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .state {
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 2.25rem;
    margin-inline-start: 10px;
    padding-inline-start: 10px;
    border-inline-start: 1px solid var(--color-violet-400);
    font: 600 1.125rem / 1.5rem var(--font-numeric);
  }

  .state > span {
    font-size: 1.5rem;
  }

  .play {
    background: var(--accent-subtle);
    color: var(--accent-subtle-text);
    font-size: 36px;
  }

  .play:active {
    background: var(--accent-subtle-pressed);
  }

  .play:disabled {
    background: transparent;
    color: var(--color-text-faint);
    cursor: default;
  }

  .ended {
    font: 600 1.0625rem / 1.1 var(--font-ui);
  }

  /* Stop has no confirmation, so it keeps the free space of the row beside it. */
  .stop {
    margin-inline-start: auto;
    font-size: 28px;
  }

  /* The map is wide in these layouts. The card then covers only the space that it needs. */
  @media (min-width: 40rem) {
    .player {
      right: auto;
    }

    .stop {
      margin-inline-start: var(--space-6);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .player {
      animation: none;
    }
  }
</style>

<!--
@component
The controls of a replay in a card that floats over the bottom of the map.

The Replay tag collapses the card. It is in the lower left corner of the card and stays in the same
place.
-->

<script lang="ts">
  import type { ReplayProfile } from '#lib/client/index.js';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';

  import { tick, untrack } from 'svelte';
  import { beforeNavigate } from '$app/navigation';

  import { m } from '#lib/paraglide/messages.js';
  import { convertAltitude } from '#lib/units.js';
  import { altitudeAt } from './altitude-profile';
  import AltitudeGraph from './AltitudeGraph.svelte';
  import { Scrubber } from './scrubber.svelte';

  type Props = {
    status: ReplayStatus;
    /** `null` until the page has loaded the profile. The graph is then empty. */
    profile: ReplayProfile | null;
    altitudeUnit: AltitudeUnit;
    /** Whether the active aircraft can have an engine. Otherwise, the graph shows no engine runs. */
    hasEngine: boolean;
    /** The IDs of the engine runs that the graph does not show, because the pilot removed them. */
    removedEngineRuns: number[];
    onPlayingChange: (playing: boolean) => void;
    /** Advances the paused replay to the next fix. */
    onStep: () => void;
    onSpeedChange: (speed: number) => void;
    /** Moves the replay to a time in Unix milliseconds. */
    onSeek: (unixMilliseconds: number) => void;
    onStop: () => void;
    /** Reports the height at the bottom of the map that other controls must keep free, in CSS pixels. */
    onCoverChange: (pixels: number) => void;
    /** A control at the center of the bottom edge is visible, which does not fit beside the card. */
    hasCenterControl?: boolean;
  };

  let {
    status,
    profile,
    altitudeUnit,
    hasEngine,
    removedEngineRuns,
    onPlayingChange,
    onStep,
    onSpeedChange,
    onSeek,
    onStop,
    onCoverChange,
    hasCenterControl = false,
  }: Props = $props();

  /** The space between each side of the graph and the ends of the flight, in CSS pixels. */
  const INSET = 14;
  /** The map width from which the card is a single row, in CSS pixels. */
  const WIDE = 520;
  /** The space between the card and the map edge, in CSS pixels. */
  const MARGIN = 8;
  /** The space that Return to position needs beside the card, in CSS pixels. */
  const BESIDE = 88;
  /** The time before a running seek shows its progress. The indicator of a short seek would flash. */
  const PROGRESS_DELAY_MILLISECONDS = 200;
  const SPEEDS = [1, 2, 5, 10, 20, 50];

  let collapsed = $state(false);
  let speedsOpen = $state(false);
  let speedButton = $state<HTMLButtonElement>();
  let mapWidth = $state(0);
  let width = $state(0);
  let height = $state(0);
  let tagWidth = $state(0);

  /** The target of a new seek until a status has it. */
  let requested = $state<number | null>(null);
  /** A seek runs long enough to show its progress. */
  let slowSeek = $state(false);

  const playing = $derived(status.playback === 'playing');
  const ended = $derived(status.playback === 'ended');
  const wide = $derived(mapWidth >= WIDE);
  const scrubber = new Scrubber({
    profile: () => profile,
    time: () => requested ?? status.seek?.target ?? status.unixMilliseconds,
    inset: INSET,
    // Below the single row, the screen edge leaves no space for the finger.
    zoomSide: () => (wide ? 'above' : 'below'),
    onSeek: (time) => {
      requested = time;
      onSeek(time);
    },
  });
  const seeking = $derived(status.seek !== null);
  const dragging = $derived(scrubber.preview !== null);
  const target = $derived(scrubber.preview ?? requested ?? status.seek?.target ?? null);
  /** The place of the target in the graph, from 0 to 1. */
  const targetFraction = $derived(
    target === null ? 0 : (target - scrubber.window.start) / scrubber.window.span,
  );
  const zoomHint = $derived.by(() => {
    if (wide) return scrubber.zoomed ? m.replay_zoom_out_above() : m.replay_zoom_in_above();
    return scrubber.zoomed ? m.replay_zoom_out_below() : m.replay_zoom_in_below();
  });

  /** The end of the file, or the time before the first position. */
  const notice = $derived.by(() => {
    if (ended) return m.replay_ended();
    if (!profile) return undefined;
    let { firstFix } = profile;
    let hasPosition = firstFix !== null && status.unixMilliseconds >= firstFix;
    return hasPosition ? undefined : m.replay_no_position();
  });
  const clock = $derived(formatClock(status.unixMilliseconds));
  const badgeText = $derived(
    status.seek ? `${m.replay_seeking()} ${formatClock(status.seek.target)}` : notice,
  );
  const tagLabel = $derived(
    [
      m.replay(),
      clock,
      ...(collapsed && badgeText ? [badgeText] : []),
      collapsed ? m.replay_show_controls() : m.replay_hide_controls(),
    ].join(', '),
  );

  const covers = $derived(hasCenterControl || mapWidth - width < BESIDE);
  $effect(() => onCoverChange(covers ? height + MARGIN : 0));
  $effect(() => () => onCoverChange(0));
  $effect(() => {
    let { seek } = status;
    // A late status of the previous seek still has the old target.
    untrack(() => {
      if (!seek || seek.target === requested) requested = null;
    });
  });
  $effect(() => {
    if (!seeking) return;
    let timer = setTimeout(() => (slowSeek = true), PROGRESS_DELAY_MILLISECONDS);
    return () => {
      clearTimeout(timer);
      slowSeek = false;
    };
  });

  beforeNavigate(() => (speedsOpen = false));

  /** Returns `12:39:32`, in UTC. */
  function formatClock(unixMilliseconds: number): string {
    return new Date(unixMilliseconds).toISOString().slice(11, 19);
  }

  function altitudeText(unixMilliseconds: number): string {
    let meters = profile && altitudeAt(profile, unixMilliseconds);
    if (meters === null) return m.replay_altitude_missing();
    return `${Math.round(convertAltitude(meters, altitudeUnit))} ${altitudeUnit}`;
  }

  function toggleCollapsed() {
    speedsOpen = false;
    collapsed = !collapsed;
  }

  async function closeSpeeds() {
    speedsOpen = false;
    // The single row hides the button while the speeds are open.
    await tick();
    speedButton?.focus({ preventScroll: true });
  }

  function selectSpeed(speed: number) {
    onSpeedChange(speed);
    void closeSpeeds();
  }

  function closeOnEscape(event: KeyboardEvent) {
    if (event.key === 'Escape' && speedsOpen) void closeSpeeds();
  }
</script>

<svelte:window onkeydown={closeOnEscape} />

<div class="space" bind:clientWidth={mapWidth}></div>
<section
  class={['player', { collapsed, wide, raised: speedsOpen || target !== null }]}
  aria-label={m.replay()}
  style:--tag="{tagWidth}px"
  bind:offsetWidth={width}
  bind:offsetHeight={height}
>
  {#if !collapsed}
    <div class="timeline">
      {#if profile}
        <AltitudeGraph
          {profile}
          clock={status.unixMilliseconds}
          {target}
          window={scrubber.window}
          inset={INSET}
          {hasEngine}
          {removedEngineRuns}
          showTimes={!notice || target !== null}
          aria-label={m.replay_position()}
          aria-valuetext="{formatClock(target ?? status.unixMilliseconds)} UTC"
          {...scrubber.attributes}
        />
      {/if}
      {#if notice && target === null}<strong class="notice">{notice}</strong>{/if}
      {#if target !== null && !(wide && dragging)}
        <output class="preview" style:--mark={targetFraction} style:--inset="{INSET}px">
          {#if !dragging}<small>{m.replay_seeking()}</small>{/if}
          {formatClock(target)}
          <small>{altitudeText(target)}</small>
          {#if !dragging}
            <span
              role="progressbar"
              aria-label={m.replay_seeking()}
              aria-valuenow={status.seek?.percent ?? 0}
              class={['progress', { visible: slowSeek }]}
            >
              <span style:width="{status.seek?.percent ?? 0}%"></span>
            </span>
          {/if}
        </output>
      {/if}
    </div>
    {#if speedsOpen}
      <!-- A tap beside the card closes the speeds and does not reach the map. -->
      <div class="backdrop" role="presentation" onclick={closeSpeeds}></div>
      <div class="speeds" role="group" aria-label={m.speed_label()}>
        {#each SPEEDS as speed (speed)}
          <button
            type="button"
            aria-pressed={speed === status.speed}
            onclick={() => selectSpeed(speed)}
          >
            {speed}×
          </button>
        {/each}
      </div>
    {/if}
  {/if}
  <div class="controls">
    <button
      bind:offsetWidth={tagWidth}
      type="button"
      class="tag"
      aria-expanded={!collapsed}
      aria-label={tagLabel}
      onclick={toggleCollapsed}
    >
      <span class="name">
        <span class="word">
          {m.replay()}
          <span aria-hidden="true" class={collapsed ? 'i-mdi-chevron-up' : 'i-mdi-chevron-down'}
          ></span>
        </span>
        <strong>{clock}</strong>
      </span>
      {#if collapsed}
        <span class="state">
          {#if slowSeek}
            <span aria-hidden="true" class="i-mdi-loading spinner"></span>
          {:else if notice}
            {notice}
          {:else if playing}
            {status.speed}×
          {:else}
            <span aria-hidden="true" class="i-mdi-pause"></span>
          {/if}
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
      <button
        type="button"
        class="step"
        aria-label={m.replay_step()}
        disabled={playing || ended || seeking}
        onclick={onStep}
      >
        <span aria-hidden="true" class="i-mdi-step-forward"></span>
      </button>
      <button
        bind:this={speedButton}
        type="button"
        class="speed"
        aria-expanded={speedsOpen}
        aria-label={m.replay_speed({ speed: status.speed })}
        onclick={() => (speedsOpen = !speedsOpen)}
      >
        {status.speed}×
      </button>
      <button type="button" class="stop" aria-label={m.replay_stop()} onclick={onStop}>
        <span aria-hidden="true" class="i-mdi-stop"></span>
      </button>
      {#if dragging}
        <div aria-hidden="true" class="zoom">
          {#if wide && target !== null}
            <!-- The finger is above the card during a zoom, so the time is beside the graph. -->
            <p class="time">
              {formatClock(target)}
              <small>{altitudeText(target)}</small>
            </p>
          {/if}
          <p>
            {#if !wide}
              <span class={scrubber.zoomed ? 'i-mdi-arrow-up' : 'i-mdi-arrow-down'}></span>
            {/if}
            {zoomHint}
          </p>
        </div>
      {/if}
    {/if}
  </div>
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
    /* Large text widens the tag, so the buttons move closer together. */
    --gap: calc(12px - 0.375rem);
    --button: 48px;

    position: absolute;
    right: calc(var(--edge) + var(--safe-area-right));
    bottom: calc(var(--edge) + var(--safe-area-bottom));
    left: calc(var(--edge) + var(--safe-area-left));
    max-width: 44rem;
    box-sizing: border-box;
    border: 2px solid var(--accent-line);
    border-radius: var(--radius-sheet);
    background: var(--color-map-overlay-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-map-overlay-text);
    font-variant-numeric: tabular-nums;
    animation: appear var(--duration-base) var(--ease-standard);
  }

  /* Above the other controls on the map. Without a level, the sheets and screens cover the card. */
  .raised {
    z-index: 1;
  }

  .timeline {
    position: relative;
    height: 48px;
  }

  .notice {
    position: absolute;
    bottom: 5px;
    left: 50%;
    padding: 2px 10px;
    border-radius: var(--radius-control);
    background: var(--color-map-overlay-surface);
    color: var(--accent-subtle-text);
    font: 700 1rem / 1.25 var(--font-ui);
    white-space: nowrap;
    transform: translateX(-50%);
  }

  /* Large text widens the tag, so the buttons wrap above it. */
  .controls {
    position: relative;
    display: flex;
    flex-wrap: wrap-reverse;
    align-items: center;
    gap: var(--space-1) var(--gap);
    padding: 5px 6px 6px;
  }

  /* A short tap on the graph does not show the hint. */
  .zoom {
    position: absolute;
    top: 5px;
    right: 6px;
    bottom: 6px;
    left: calc(6px + var(--tag));
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color-map-overlay-surface);
    color: var(--accent-subtle-text);
    font: 600 1.0625rem / 1.1 var(--font-ui);
    pointer-events: none;
    animation: reveal 1ms 200ms backwards;
  }

  .zoom p {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    white-space: nowrap;
  }

  .zoom span {
    flex: none;
    font-size: 22px;
  }

  @keyframes reveal {
    from {
      opacity: 0;
    }
  }

  /* The label is above the card, so that the finger does not cover it. */
  .preview {
    --half: 3.25rem;
    --at: calc(var(--inset) + var(--mark) * (100% - 2 * var(--inset)));

    position: absolute;
    bottom: calc(100% + 10px);
    left: clamp(var(--half), var(--at), calc(100% - var(--half)));
    display: grid;
    box-sizing: border-box;
    min-width: calc(2 * var(--half));
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-control);
    background: var(--accent);
    box-shadow: var(--shadow-overlay);
    color: var(--color-white);
    font: 700 1.5rem / 1.1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    text-align: center;
    pointer-events: none;
    transform: translateX(-50%);
  }

  .preview small {
    font: 600 0.9375rem / 1.2 var(--font-ui);
  }

  /* The bar keeps its space before it appears, so that the label does not change its size. */
  .progress {
    display: block;
    visibility: hidden;
    height: 6px;
    margin-top: 6px;
    border-radius: 3px;
    background: rgb(255 255 255 / 30%);
    overflow: hidden;
  }

  .progress.visible {
    visibility: visible;
  }

  .progress > span {
    display: block;
    height: 100%;
    background: var(--color-white);
    transition: width 100ms linear;
  }

  .spinner {
    animation: spin 0.9s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(1turn);
    }
  }

  .backdrop {
    position: fixed;
    z-index: -1;
    inset: 0;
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
    width: var(--button);
    height: var(--button);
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

  .play:disabled,
  .step:disabled {
    background: transparent;
    color: var(--color-text-faint);
    cursor: default;
  }

  .step {
    font-size: 28px;
  }

  .speed,
  .speeds button {
    font: 700 1.25rem / 1 var(--font-numeric);
  }

  /* The speeds cover the graph, so that the card keeps its size. */
  .speeds {
    position: absolute;
    z-index: 1;
    top: 0;
    right: 0;
    left: 0;
    display: flex;
    justify-content: space-between;
    padding: 5px 6px 0;
    border-radius: calc(var(--radius-sheet) - 2px) calc(var(--radius-sheet) - 2px) 0 0;
    background: var(--color-map-overlay-surface);
  }

  .speeds button {
    width: 44px;
    height: 44px;
  }

  .speeds button[aria-pressed='true'] {
    background: var(--accent);
    color: var(--color-white);
  }

  /* Stop has no confirmation, so it keeps the free space of the row beside it. */
  .stop {
    margin-inline-start: auto;
    font-size: 28px;
  }

  .wide:not(.collapsed) {
    --gap: 10px;
    --stop-space: var(--space-3);

    display: flex;
    align-items: center;
    gap: var(--gap);
    padding: 5px 6px;
  }

  .wide:not(.collapsed) .controls {
    display: contents;
  }

  .wide .timeline {
    --graph-radius: var(--radius-control);

    flex: 1;
    order: 1;
    min-width: 0;
  }

  .wide .stop {
    order: 2;
    margin-inline-start: var(--stop-space);
  }

  /* In the single row, the speeds also cover the step and speed buttons. */
  .wide .speeds {
    right: calc(6px + var(--button) + var(--gap) + var(--stop-space));
    left: calc(6px + var(--tag) + var(--button) + 2 * var(--gap));
    padding: 5px 0;
  }

  .wide .speeds button {
    flex: 0 1 var(--button);
    height: var(--button);
  }

  .wide:has(.speeds) :is(.step, .speed) {
    visibility: hidden;
  }

  /* The hint covers the buttons between the tag and the graph. */
  .wide .zoom {
    right: auto;
    bottom: 5px;
    left: calc(6px + var(--tag) + var(--gap));
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    width: calc(3 * var(--button) + 2 * var(--gap));
    animation: none;
  }

  .wide .zoom p {
    font-size: 1rem;
  }

  .wide .zoom .time {
    align-items: baseline;
    font: 700 1.375rem / 1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .time small {
    font-size: 1.0625rem;
    font-weight: 600;
  }

  @media (max-width: 345px) {
    .player {
      --edge: 4px;
      --gap: 4px;
      --button: 44px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .player {
      animation: none;
    }
  }
</style>

<!--
@component
A bar that shows how full a tank is. A horizontal drag changes the amount.

The drag is relative to its start, so a tap does not change the amount.
-->

<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';

  import {
    formatCapacity,
    formatTankVolume,
    roundTankVolume,
    stepTankVolume,
    tankVolumeResolution,
  } from '#lib/tank-volume.js';

  type Props = {
    /** The accessible name. */
    label: string;
    liters: number;
    capacityLiters: number;
    unit: VolumeUnit;
    /** Sets the color of the bar. */
    contents?: 'water' | 'fuel';
    /** Runs before the first change of a drag and before each change with the keyboard. */
    onStart?: () => void;
    onChange: (liters: number) => void;
    children: Snippet;
  };

  let {
    label,
    liters,
    capacityLiters,
    unit,
    contents = 'water',
    onStart,
    onChange,
    children,
  }: Props = $props();

  /** The horizontal distance in CSS pixels before a movement becomes a drag. */
  const DRAG_THRESHOLD = 4;

  let width = $state(0);
  let drag: { x: number; liters: number; active: boolean } | null = null;

  function begin(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag = { x: event.clientX, liters, active: false };
  }

  function move(event: PointerEvent) {
    if (!drag) return;
    if (!drag.active) {
      if (Math.abs(event.clientX - drag.x) < DRAG_THRESHOLD) return;
      drag.active = true;
      drag.x = event.clientX;
      onStart?.();
      return;
    }
    let change = ((event.clientX - drag.x) / width) * capacityLiters;
    onChange(roundTankVolume(drag.liters + change, capacityLiters, unit));
  }

  function end() {
    drag = null;
  }

  /** The change for each key, as a multiple of the smallest change. */
  const KEY_STEPS: Record<string, number> = {
    ArrowLeft: -1,
    ArrowDown: -1,
    ArrowRight: 1,
    ArrowUp: 1,
    PageDown: -10,
    PageUp: 10,
    Home: -Infinity,
    End: Infinity,
  };

  function keydown(event: KeyboardEvent) {
    let step = KEY_STEPS[event.key];
    if (!step) return;
    event.preventDefault();
    onStart?.();
    onChange(
      stepTankVolume(
        liters,
        step * tankVolumeResolution(capacityLiters, unit),
        capacityLiters,
        unit,
      ),
    );
  }
</script>

<div
  class={['bar', contents]}
  role="slider"
  tabindex="0"
  aria-label={label}
  aria-valuemin={0}
  aria-valuemax={capacityLiters}
  aria-valuenow={liters}
  aria-valuetext={`${formatTankVolume(liters, capacityLiters, unit)} / ${formatCapacity(capacityLiters, unit)} ${unit}`}
  style:--fill={`${(liters / capacityLiters) * 100}%`}
  bind:clientWidth={width}
  onpointerdown={begin}
  onpointermove={move}
  onpointerup={end}
  onpointercancel={end}
  onkeydown={keydown}
>
  {@render children()}
</div>

<style>
  .bar {
    border-radius: var(--radius-control);
    background: linear-gradient(var(--fill-color), var(--fill-color)) no-repeat left / var(--fill)
      100% light-dark(var(--color-slate-200), var(--color-slate-900));
    cursor: ew-resize;
    /* A vertical drag still scrolls the sheet. */
    touch-action: pan-y;
  }

  .water {
    --fill-color: light-dark(var(--color-sky-200), var(--color-sky-900));
  }

  .fuel {
    --fill-color: light-dark(var(--color-emerald-200), var(--color-emerald-900));
  }

  .bar:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }
</style>

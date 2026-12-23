<script lang="ts">
  import type { PinnedTarget } from '#lib/protocol/generated/PinnedTarget.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import { navigationLabel } from '#lib/navigation.js';
  import { m } from '#lib/paraglide/messages.js';
  import TargetBar from './TargetBar.svelte';

  type Props = { pins: PinnedTarget[]; units: UnitSettings; hasPrimary: boolean };
  let { pins, units, hasPrimary }: Props = $props();
  const visible = $derived(pins.filter((pin) => !pin.primary));
</script>

{#if visible.length}
  <section aria-label={m.pins_heading()} class={{ standalone: !hasPrimary }}>
    {#each visible as pin (pin.id)}
      <TargetBar
        navigation={pin.navigation}
        {units}
        compact
        href={pin.navigation.target.type === 'task'
          ? resolve('/task')
          : resolve('/pinned-targets/[id]', { id: String(pin.id) })}
        label={`${m.pins_details()}: ${navigationLabel(pin.navigation)}`}
      />
    {/each}
  </section>
{/if}

<style>
  section {
    flex: 0 1 auto;
    min-height: 0;
    max-height: 30dvh;
    overflow-y: auto;
    background: var(--color-screen-surface);
    overscroll-behavior: contain;
  }
  .standalone {
    padding-top: var(--safe-area-top);
  }
</style>

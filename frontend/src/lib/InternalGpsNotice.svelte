<!--
@component
Explains why the internal GPS does not run. Shows nothing if there is no known problem.
-->

<script lang="ts">
  import type { InternalGpsStatus } from '#lib/client/internal-gps-status.js';

  import { m } from '#lib/paraglide/messages.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';

  type InternalGpsNoticeProps = {
    internalGps: InternalGpsStatus | null;
    /** What the pilot cannot do without the internal GPS. */
    consequence?: string;
  };

  let { internalGps, consequence }: InternalGpsNoticeProps = $props();

  const reasons = {
    permissionDenied: m.internal_gps_permission_denied,
    locationOff: m.internal_gps_location_off,
    unavailable: m.internal_gps_unavailable,
  };
</script>

{#if internalGps && internalGps.status !== 'running'}
  <div class="notice" role="status">
    <ResponsiveCard>
      <div class="content">
        <span aria-hidden="true" class="i-mdi-crosshairs-off icon"></span>
        <div>
          <h2>{m.internal_gps_notice()}</h2>
          <p>{reasons[internalGps.status]()}</p>
          {#if consequence}<p>{consequence}</p>{/if}
        </div>
      </div>
    </ResponsiveCard>
  </div>
{/if}

<style>
  .notice {
    width: min(100%, 26rem);
    margin: 0 auto var(--space-3);
  }

  h2,
  p {
    margin: 0;
  }

  .content {
    display: flex;
    gap: var(--space-3);
    padding-block: var(--space-4);
    padding-inline: calc(var(--space-5) + var(--card-safe-area-start))
      calc(var(--space-5) + var(--card-safe-area-end));
  }

  .icon {
    flex: 0 0 auto;
    color: var(--color-text-muted);
    font-size: 1.5rem;
    line-height: 1;
  }

  h2 {
    font: var(--text-row-label);
  }

  p {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  @media (max-width: 34rem) {
    .notice {
      width: 100%;
    }
  }
</style>

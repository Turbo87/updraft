<script lang="ts">
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';

  import { m } from '#lib/paraglide/messages.js';
  import AsyncRadioList from './AsyncRadioList.svelte';
  import RelativeAltitudeSlider from './RelativeAltitudeSlider.svelte';

  type Props = {
    enabled: boolean;
    setEnabled: (enabled: boolean) => Promise<void>;
    relativeAltitudeDistance: RelativeAltitudeDistance;
    distanceUnit: DistanceUnit;
    setRelativeAltitudeDistance: (distance: RelativeAltitudeDistance) => Promise<void>;
  };

  let {
    enabled,
    setEnabled,
    relativeAltitudeDistance,
    distanceUnit,
    setRelativeAltitudeDistance,
  }: Props = $props();
</script>

<div class="settings">
  <RelativeAltitudeSlider
    distance={relativeAltitudeDistance}
    unit={distanceUnit}
    setDistance={setRelativeAltitudeDistance}
  />
  <AsyncRadioList
    name="flarm-position-correction"
    legend={m.flarm_correction_label()}
    options={[
      {
        value: 'enabled',
        label: m.flarm_correction_enabled(),
        description: m.flarm_correction_description(),
      },
      { value: 'disabled', label: m.flarm_correction_disabled() },
    ]}
    value={enabled ? 'enabled' : 'disabled'}
    onChange={(value) => setEnabled(value === 'enabled')}
    errorMessage={m.flarm_correction_change_failed}
  />
</div>

<style>
  .settings {
    display: grid;
    gap: var(--space-5);
  }
</style>

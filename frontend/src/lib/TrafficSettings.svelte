<script lang="ts">
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { RelativeAltitudeDistance } from '#lib/protocol/generated/RelativeAltitudeDistance.js';
  import type { TrafficTrailMode } from '#lib/protocol/generated/TrafficTrailMode.js';

  import { m } from '#lib/paraglide/messages.js';
  import AsyncRadioList from './AsyncRadioList.svelte';
  import RelativeAltitudeSlider from './RelativeAltitudeSlider.svelte';

  type Props = {
    enabled: boolean;
    setEnabled: (enabled: boolean) => Promise<void>;
    ognTraffic: boolean;
    setOgnTraffic: (enabled: boolean) => Promise<void>;
    relativeAltitudeDistance: RelativeAltitudeDistance;
    distanceUnit: DistanceUnit;
    setRelativeAltitudeDistance: (distance: RelativeAltitudeDistance) => Promise<void>;
    trailMode: TrafficTrailMode;
    setTrailMode: (mode: TrafficTrailMode) => Promise<void>;
  };

  let {
    enabled,
    setEnabled,
    ognTraffic,
    setOgnTraffic,
    relativeAltitudeDistance,
    distanceUnit,
    setRelativeAltitudeDistance,
    trailMode,
    setTrailMode,
  }: Props = $props();
</script>

<div class="settings">
  <RelativeAltitudeSlider
    distance={relativeAltitudeDistance}
    unit={distanceUnit}
    setDistance={setRelativeAltitudeDistance}
  />
  <AsyncRadioList
    name="traffic-trail-mode"
    legend={m.traffic_trail_mode_label()}
    options={[
      { value: 'vario', label: m.traffic_trail_mode_vario() },
      { value: 'solid', label: m.traffic_trail_mode_solid() },
      { value: 'off', label: m.traffic_trail_mode_off() },
    ]}
    value={trailMode}
    onChange={setTrailMode}
    errorMessage={m.traffic_trail_mode_change_failed}
  />
  <AsyncRadioList
    name="ogn-traffic"
    legend={m.ogn_traffic_label()}
    options={[
      {
        value: 'enabled',
        label: m.ogn_traffic_enabled(),
        description: m.ogn_traffic_description(),
      },
      { value: 'disabled', label: m.ogn_traffic_disabled() },
    ]}
    value={ognTraffic ? 'enabled' : 'disabled'}
    onChange={(value) => setOgnTraffic(value === 'enabled')}
    errorMessage={m.ogn_traffic_change_failed}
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

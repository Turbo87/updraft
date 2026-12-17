<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { CenterOfGravityUnit } from '#lib/protocol/generated/CenterOfGravityUnit.js';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { MassUnit } from '#lib/protocol/generated/MassUnit.js';
  import type { SpeedUnit } from '#lib/protocol/generated/SpeedUnit.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { VerticalSpeedUnit } from '#lib/protocol/generated/VerticalSpeedUnit.js';
  import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';
  import type { WingLoadingUnit } from '#lib/protocol/generated/WingLoadingUnit.js';

  import InlineChoiceGroup from '#lib/InlineChoiceGroup.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type UnitSettingsProps = {
    units: UnitSettings;
    onUnitsChange: (units: UnitSettings) => void;
  };

  let { units, onUnitsChange }: UnitSettingsProps = $props();

  const altitudeOptions = [
    { value: 'm', label: 'm' },
    { value: 'ft', label: 'ft' },
  ] satisfies ReadonlyArray<{ value: AltitudeUnit; label: string }>;

  const distanceOptions = [
    { value: 'km', label: 'km' },
    { value: 'mi', label: 'mi' },
    { value: 'nm', label: 'nm' },
  ] satisfies ReadonlyArray<{ value: DistanceUnit; label: string }>;

  const speedOptions = [
    { value: 'km/h', label: 'km/h' },
    { value: 'kt', label: 'kt' },
    { value: 'mph', label: 'mph' },
  ] satisfies ReadonlyArray<{ value: SpeedUnit; label: string }>;

  const verticalSpeedOptions = [
    { value: 'm/s', label: 'm/s' },
    { value: 'kt', label: 'kt' },
    { value: 'ft/min', label: 'ft/min' },
  ] satisfies ReadonlyArray<{ value: VerticalSpeedUnit; label: string }>;

  const massOptions = [
    { value: 'kg', label: 'kg' },
    { value: 'lb', label: 'lb' },
  ] satisfies ReadonlyArray<{ value: MassUnit; label: string }>;

  const wingLoadingOptions = [
    { value: 'kg/m²', label: 'kg/m², m²' },
    { value: 'lb/ft²', label: 'lb/ft², ft²' },
  ] satisfies ReadonlyArray<{ value: WingLoadingUnit; label: string }>;

  const volumeOptions = [
    { value: 'L', label: 'L' },
    { value: 'US gal', label: 'US gal' },
  ] satisfies ReadonlyArray<{ value: VolumeUnit; label: string }>;

  const centerOfGravityOptions = [
    { value: 'mm', label: 'mm' },
    { value: 'in', label: 'in' },
  ] satisfies ReadonlyArray<{ value: CenterOfGravityUnit; label: string }>;
</script>

<div class="selections">
  <InlineChoiceGroup
    name="altitude"
    legend={m.altitude_label()}
    options={altitudeOptions}
    value={units.altitude}
    onChange={(altitude) => onUnitsChange({ ...units, altitude })}
  />
  <InlineChoiceGroup
    name="distance"
    legend={m.distance_label()}
    options={distanceOptions}
    value={units.distance}
    onChange={(distance) => onUnitsChange({ ...units, distance })}
  />
  <InlineChoiceGroup
    name="speed"
    legend={m.speed_label()}
    options={speedOptions}
    value={units.speed}
    onChange={(speed) => onUnitsChange({ ...units, speed })}
  />
  <InlineChoiceGroup
    name="verticalSpeed"
    legend={m.vertical_speed_label()}
    options={verticalSpeedOptions}
    value={units.verticalSpeed}
    onChange={(verticalSpeed) => onUnitsChange({ ...units, verticalSpeed })}
  />
  <InlineChoiceGroup
    name="mass"
    legend={m.mass_label()}
    options={massOptions}
    value={units.mass}
    onChange={(mass) => onUnitsChange({ ...units, mass })}
  />
  <InlineChoiceGroup
    name="wingLoading"
    legend={m.wing_loading_and_area_label()}
    options={wingLoadingOptions}
    value={units.wingLoading}
    onChange={(wingLoading) => onUnitsChange({ ...units, wingLoading })}
  />
  <InlineChoiceGroup
    name="volume"
    legend={m.volume_label()}
    options={volumeOptions}
    value={units.volume}
    onChange={(volume) => onUnitsChange({ ...units, volume })}
  />
  <InlineChoiceGroup
    name="centerOfGravity"
    legend={m.center_of_gravity_label()}
    options={centerOfGravityOptions}
    value={units.centerOfGravity}
    onChange={(centerOfGravity) => onUnitsChange({ ...units, centerOfGravity })}
  />
</div>

<style>
  .selections {
    display: grid;
    gap: var(--space-6);
  }
</style>

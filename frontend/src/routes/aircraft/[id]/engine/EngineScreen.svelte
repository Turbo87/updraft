<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { Drive } from '#lib/protocol/generated/Drive.js';
  import type { Engine } from '#lib/protocol/generated/Engine.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { Quantity } from '#lib/quantity.js';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import Card from '#lib/Card.svelte';
  import { selectText } from '#lib/field-focus.js';
  import IconButton from '#lib/IconButton.svelte';
  import InlineChoiceGroup from '#lib/InlineChoiceGroup.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import {
    centerOfGravityQuantity,
    formatDisplayQuantity,
    parseQuantity,
    volumeQuantity,
  } from '#lib/quantity.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { engineLabel, needsFuel } from '../../engine-label.js';
  import PresetTextField from '../PresetTextField.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    units: UnitSettings;
    backHref: ResolvedPathname;
    backLabel: string;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  /** The empty text stands for an engine that is not known. */
  type Use = Engine['type'] | '';

  const id = $props.id();
  let uses = $derived<{ value: Use; label: string }[]>([
    { value: 'none', label: m.engine_use_none() },
    { value: 'sustainer', label: m.engine_use_sustainer() },
    { value: 'selfLaunch', label: m.engine_use_self_launch() },
  ]);
  let drives = $derived<{ value: Drive | ''; label: string }[]>([
    { value: 'petrol', label: m.drive_petrol() },
    { value: 'electric', label: m.drive_electric() },
    { value: 'jet', label: m.drive_jet() },
  ]);

  let { aircraft, units, backHref, backLabel, onChange }: Props = $props();

  let { engine, presetEngine, fuel, presetFuel } = $derived(aircraft);
  let volume = $derived(volumeQuantity(units.volume));
  let armQuantity = $derived(centerOfGravityQuantity(units.centerOfGravity));

  /** The selected engine until the change succeeds or fails. */
  let pending = $state.raw<Engine | null>(null);
  /** A use that the pilot selected without a drive. Updraft cannot save it yet. */
  let useWithoutDrive = $state<'sustainer' | 'selfLaunch' | null>(null);
  let failed = $state(false);

  let selected = $derived(pending ?? engine);
  let use = $derived<Use>(useWithoutDrive ?? selected?.type ?? '');
  let drive = $derived(useWithoutDrive ? '' : driveOf(selected));
  let differsFromPreset = $derived(
    presetEngine !== null && engineLabel(engine) !== engineLabel(presetEngine),
  );

  function driveOf(engine: Engine | null): Drive | '' {
    return engine === null || engine.type === 'none' ? '' : engine.drive;
  }

  /** Saves the engine. `null` is the engine of the preset. */
  async function save(engine: Engine | null): Promise<void> {
    pending = engine ?? presetEngine;
    useWithoutDrive = null;
    failed = false;
    try {
      await onChange({ type: 'engine', engine });
    } catch {
      failed = true;
    } finally {
      pending = null;
    }
  }

  function selectUse(type: Use): void {
    if (type === '') return;
    if (type === 'none') {
      void save({ type });
      return;
    }
    let knownDrive = driveOf(selected) || driveOf(presetEngine);
    if (knownDrive) void save({ type, drive: knownDrive });
    else useWithoutDrive = type;
  }

  function selectDrive(drive: Drive | ''): void {
    if (drive === '' || use === '' || use === 'none') return;
    void save({ type: use, drive });
  }

  function format(value: number | null, quantity: Quantity): string | null {
    return value === null ? null : formatDisplayQuantity(value, quantity);
  }

  function parse(text: string | null, quantity: Quantity): number | null {
    return text === null ? null : parseQuantity(text, quantity);
  }

  function validateVolume(text: string): string | undefined {
    return text === '' || (parse(text, volume) ?? 0) > 0 ? undefined : m.mass_invalid();
  }

  function validateArm(text: string): string | undefined {
    return text === '' || parse(text, armQuantity) !== null ? undefined : m.arm_invalid();
  }
</script>

<ScreenScaffold
  {backHref}
  {backLabel}
  title={m.engine_heading()}
  subtitle={aircraftRegistration(aircraft)}
>
  <div class="sections">
    <div class="engine">
      <InlineChoiceGroup
        name="{id}-use"
        legend={m.engine_heading()}
        options={uses}
        value={use}
        onChange={selectUse}
      />
      {#if use === 'sustainer' || use === 'selfLaunch'}
        <InlineChoiceGroup
          name="{id}-drive"
          legend={m.drive_legend()}
          options={drives}
          value={drive}
          onChange={selectDrive}
        />
      {/if}
      {#if failed}<p class="error" role="alert">{m.change_failed()}</p>{/if}
      {#if differsFromPreset}
        <div class="preset">
          <p>{m.engine_preset({ engine: engineLabel(presetEngine) })}</p>
          <IconButton
            icon="i-mdi-undo-variant"
            label={m.restore_preset_value({ value: engineLabel(presetEngine) })}
            onclick={() => void save(null)}
          />
        </div>
      {/if}
    </div>
    {#if useWithoutDrive}
      <p>{m.drive_missing()}</p>
    {:else if engine === null}
      <p>{m.engine_unknown_hint()}</p>
    {:else if needsFuel(engine)}
      <section aria-labelledby="{id}-fuel">
        <h2 id="{id}-fuel">{m.fuel_label()}</h2>
        <Card>
          <div class="fields">
            <PresetTextField
              label={m.fuel_capacity_label()}
              unit={volume.unit}
              placeholder={m.engine_unknown()}
              inputmode="decimal"
              onfocus={selectText}
              value={format(fuel.capacityLiters, volume) ?? ''}
              presetValue={format(presetFuel.capacityLiters, volume)}
              hint={() => m.fuel_capacity_hint()}
              validate={validateVolume}
              onSave={(text) =>
                onChange({ type: 'fuelCapacity', capacityLiters: parse(text, volume) })}
            />
            <PresetTextField
              label={m.fuel_consumption_label()}
              unit="{volume.unit}/h"
              placeholder={m.engine_unknown()}
              inputmode="decimal"
              onfocus={selectText}
              value={format(fuel.consumptionLitersPerHour, volume) ?? ''}
              presetValue={format(presetFuel.consumptionLitersPerHour, volume)}
              validate={validateVolume}
              onSave={(text) =>
                onChange({
                  type: 'fuelConsumption',
                  consumptionLitersPerHour: parse(text, volume),
                })}
            />
            <PresetTextField
              label={m.fuel_arm_label()}
              signLabel={m.arm_change_sign()}
              unit={armQuantity.unit}
              placeholder={m.engine_unknown()}
              inputmode="decimal"
              onfocus={selectText}
              value={format(fuel.armMeters, armQuantity) ?? ''}
              presetValue={format(presetFuel.armMeters, armQuantity)}
              hint={() => m.fuel_arm_hint()}
              validate={validateArm}
              onSave={(text) => onChange({ type: 'fuelArm', armMeters: parse(text, armQuantity) })}
            />
          </div>
        </Card>
      </section>
    {:else if engine.type !== 'none'}
      <p>{m.engine_electric_hint()}</p>
    {/if}
  </div>
</ScreenScaffold>

<style>
  .sections {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
  }

  .engine {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  /* Three long words must fit beside each other on a narrow phone. */
  .engine :global(label) {
    padding-inline: var(--space-1);
    text-align: center;
  }

  /* With large text, a long word breaks. */
  .engine :global(label span) {
    min-width: 0;
    overflow-wrap: anywhere;
    hyphens: auto;
  }

  .preset {
    /* The button is outside of a card, where its normal surface has the color of the screen. */
    --color-control-surface-raised: var(--color-card-surface);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  h2 {
    margin: 0 var(--space-1) var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .fields {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
    padding: var(--space-4) var(--space-5) var(--space-5);
  }

  p {
    margin: 0 var(--space-1);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .error {
    color: var(--color-error-text);
  }
</style>

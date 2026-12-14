<script lang="ts">
  import type { AircraftConfigurationSource } from '#lib/protocol/generated/AircraftConfigurationSource.js';
  import type { AircraftPresetConfiguration } from '#lib/protocol/generated/AircraftPresetConfiguration.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import RadioList from '#lib/RadioList.svelte';
  import TextField from '#lib/TextField.svelte';
  import {
    configurationName,
    configurationNameProblem,
    configurationSummary,
  } from '../configuration-label.js';

  type Props = {
    aircraft: PublishedAircraft;
    /** The configurations of the preset that the aircraft does not have. */
    presetConfigurations: AircraftPresetConfiguration[];
    units: UnitSettings;
    onAdd: (name: string, source: AircraftConfigurationSource) => Promise<void>;
  };

  type Option = {
    value: string;
    label: string;
    description: string;
    source: AircraftConfigurationSource;
    /** The name from the preset. */
    name?: string;
  };

  let { aircraft, presetConfigurations, units, onAdd }: Props = $props();

  let currentOptions = $derived<Option[]>([
    ...aircraft.configurations.map((configuration) => ({
      value: `copy-${configuration.id}`,
      label: m.copy_of_configuration({ name: configurationName(configuration) }),
      description: configurationSummary(configuration, units),
      source: { type: 'copy' as const, configurationId: configuration.id },
    })),
    ...presetConfigurations.map(({ id, name }) => ({
      value: `preset-${id}`,
      label: name ?? id,
      description: m.configuration_from_preset(),
      source: { type: 'preset' as const, presetConfigurationId: id },
      name: name ?? id,
    })),
  ]);

  let selected = $state('');
  let name = $state('');
  let sourceMissing = $state(false);
  let problem = $state<string>();
  let pending = $state(false);

  /**
   * The options when the pilot added the configuration. The new configuration changes the
   * aircraft before its page opens, and the form must not show this change.
   */
  let addedOptions = $state.raw<Option[]>();
  let options = $derived(addedOptions ?? currentOptions);

  /** Without a choice, the form does not ask. */
  let option = $derived(
    options.length === 1 ? options[0] : options.find(({ value }) => value === selected),
  );

  /** Fills in the name from the preset, but keeps a name that the pilot entered. */
  function select(value: string): void {
    let previousName = option?.name ?? '';
    selected = value;
    sourceMissing = false;
    if (name.trim() === '' || name === previousName) {
      name = option?.name ?? '';
      problem = undefined;
    }
  }

  async function add(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    let newName = name.trim();
    if (pending || !newName) return;
    sourceMissing = !option;
    problem = configurationNameProblem(newName, aircraft.configurations);
    if (!option || problem) return;
    pending = true;
    addedOptions = options;
    try {
      await onAdd(newName, option.source);
    } catch {
      addedOptions = undefined;
      problem = m.add_configuration_failed();
    } finally {
      pending = false;
    }
  }
</script>

<form onsubmit={(event) => void add(event)}>
  {#if options.length > 1}
    <RadioList
      name="source"
      legend={m.configuration_source_label()}
      {options}
      value={selected}
      error={sourceMissing ? m.configuration_source_missing() : undefined}
      onChange={select}
    />
  {/if}
  <TextField
    label={m.configuration_name_label()}
    autocomplete="off"
    enterkeyhint="done"
    error={problem}
    oninput={() => (problem = undefined)}
    bind:value={name}
  />
  <Button type="submit" size="large" disabled={!name.trim()} loading={pending}>{m.add()}</Button>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-4);
  }
</style>

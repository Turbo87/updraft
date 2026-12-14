import type { AircraftPreset } from '#lib/protocol/generated/AircraftPreset.js';
import type { AircraftPresetFamily } from '#lib/protocol/generated/AircraftPresetFamily.js';
import type { AircraftSuggestions } from '#lib/protocol/generated/AircraftSuggestions.js';
import type { NewAircraft } from '#lib/protocol/generated/NewAircraft.js';

import { comparisonKey } from '../comparison-key.js';
import { distinctValues, FlarmnetSearch } from '../flarmnet-search.svelte.js';

/** The questions in their order. The progress bars count them. */
const STEPS = [
  'registration',
  'type',
  'type-name',
  'configurations',
  'competition-id',
  'radio-ids',
  'fly',
] as const;

export type Step = (typeof STEPS)[number];
/** `types` is the list of all types. It belongs to the question for the type. */
export type AddAircraftPage = Step | 'types';

export function isAddAircraftPage(value: string): value is AddAircraftPage {
  return value === 'types' || STEPS.some((step) => step === value);
}

/** The answers of the pilot until Updraft adds the aircraft. */
export class AircraftDraft {
  #search: FlarmnetSearch;
  #registration = $state('');
  /** `null` until the catalog arrives. */
  families = $state.raw<AircraftPresetFamily[] | null>(null);
  preset = $state.raw<AircraftPreset | null>(null);
  /** Whether the pilot continues without a preset. */
  withoutPreset = $state(false);
  #typeName = $state<string | null>(null);
  configurationIds = $state.raw<string[]>([]);
  competitionId = $state('');
  radioIds = $state.raw<string[]>([]);
  /** The text in the search of the list of all types. */
  typeSearch = $state('');

  constructor(suggest: (registration: string) => Promise<AircraftSuggestions>) {
    this.#search = new FlarmnetSearch(suggest);
  }

  /** The text in the field. `name` is the registration that Updraft stores. */
  get registration(): string {
    return this.#registration;
  }

  set registration(value: string) {
    // An address belongs to one registration.
    if (comparisonKey(value) !== comparisonKey(this.#registration)) this.radioIds = [];
    this.#registration = value;
    void this.#search.run(value);
  }

  /** `null` until the first search result arrives. */
  get suggestions(): AircraftSuggestions | null {
    return this.#search.suggestions;
  }

  get name(): string {
    return this.#registration.trim().toUpperCase();
  }

  /** The suggested variants. The variants that match the spelling in FlarmNet come first. */
  get suggestedPresets(): AircraftPreset[] {
    let presets = this.families?.flatMap((family) => family.presets) ?? [];
    let ids = this.suggestions?.presetIds ?? [];
    return ids.flatMap((id) => presets.find((preset) => preset.id === id) ?? []);
  }

  /** The families of the suggested variants. */
  get suggestedFamilies(): AircraftPresetFamily[] {
    let ids = this.suggestions?.presetIds ?? [];
    return (this.families ?? []).filter((family) =>
      family.presets.some((preset) => ids.includes(preset.id)),
    );
  }

  /** The name of the type without a preset. The aircraft database supplies the first text. */
  get typeName(): string {
    return this.#typeName ?? this.suggestedTypeNames[0] ?? '';
  }

  set typeName(value: string) {
    this.#typeName = value;
  }

  get suggestedTypeNames(): string[] {
    return distinctValues(this.suggestions?.records ?? [], 'typeName');
  }

  /** The names of the configurations that the new aircraft gets. */
  get configurationNames(): (string | null)[] {
    if (this.withoutPreset) return [null];
    return this.selectedConfigurations.map(({ id, name }) => name ?? id);
  }

  get selectedConfigurations() {
    let configurations = this.preset?.configurations ?? [];
    return configurations.filter(({ id }) => this.configurationIds.includes(id));
  }

  /** The questions for this aircraft. */
  get steps(): Step[] {
    return STEPS.filter((step) => {
      if (step === 'type-name') return this.withoutPreset;
      if (step === 'configurations') return this.#mayHaveConfigurationChoice();
      if (step === 'radio-ids') return (this.suggestions?.records.length ?? 0) > 0;
      return true;
    });
  }

  /** Returns whether the pilot answered the questions that the page depends on. */
  permits(page: AddAircraftPage): boolean {
    if (page === 'registration') return true;
    if (this.name === '') return false;
    if (page === 'type' || page === 'types') return true;
    if (page === 'type-name') return this.withoutPreset;
    if (page === 'configurations') return this.preset !== null;
    return this.withoutPreset || this.configurationIds.length > 0;
  }

  selectPreset(preset: AircraftPreset): void {
    this.withoutPreset = false;
    if (this.preset?.id === preset.id) return;
    this.preset = preset;
    // The pilot selects the configurations. A single one needs no choice.
    let [first, ...others] = preset.configurations;
    this.configurationIds = first && others.length === 0 ? [first.id] : [];
  }

  skipPreset(): void {
    this.preset = null;
    this.configurationIds = [];
    this.withoutPreset = true;
  }

  toggleConfiguration(id: string): void {
    this.configurationIds = toggle(this.configurationIds, id);
  }

  toggleRadioId(id: string): void {
    this.radioIds = toggle(this.radioIds, id);
  }

  /** Returns the values of the new aircraft. `fly` is the index of the configuration that becomes active. */
  newAircraft(fly: number | null): NewAircraft {
    return {
      registration: this.name,
      competitionId: this.competitionId.trim() || null,
      radioIds: this.radioIds,
      typeName: (this.withoutPreset && this.typeName.trim()) || null,
      presetId: this.preset?.id ?? null,
      presetConfigurationIds: this.selectedConfigurations.map(({ id }) => id),
      flyConfiguration: fly,
    };
  }

  /** Guesses until the pilot selects the preset, so that the number of bars rarely changes. */
  #mayHaveConfigurationChoice(): boolean {
    if (this.withoutPreset) return false;
    let presets = this.preset ? [this.preset] : this.suggestedPresets;
    return presets.some((preset) => preset.configurations.length > 1);
  }
}

function toggle(list: string[], id: string): string[] {
  return list.includes(id) ? list.filter((item) => item !== id) : [...list, id];
}

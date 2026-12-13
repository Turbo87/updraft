import type { AircraftPreset } from '#lib/protocol/generated/AircraftPreset.js';
import type { AircraftPresetFamily } from '#lib/protocol/generated/AircraftPresetFamily.js';
import type { AircraftSuggestions } from '#lib/protocol/generated/AircraftSuggestions.js';
import type { NewAircraft } from '#lib/protocol/generated/NewAircraft.js';

import { comparisonKey } from './preset-search.js';

/** The questions in their order. The progress bars count them. */
const STEPS = [
  'registration',
  'type',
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
  #suggest: (registration: string) => Promise<AircraftSuggestions>;
  #registration = $state('');
  /** `null` until the catalog arrives. */
  families = $state.raw<AircraftPresetFamily[] | null>(null);
  /** `null` until the first search result arrives. */
  suggestions = $state.raw<AircraftSuggestions | null>(null);
  preset = $state.raw<AircraftPreset | null>(null);
  configurationIds = $state.raw<string[]>([]);
  competitionId = $state('');
  radioIds = $state.raw<string[]>([]);
  /** The text in the search of the list of all types. */
  typeSearch = $state('');

  constructor(suggest: (registration: string) => Promise<AircraftSuggestions>) {
    this.#suggest = suggest;
  }

  /** The text in the field. `name` is the registration that Updraft stores. */
  get registration(): string {
    return this.#registration;
  }

  set registration(value: string) {
    // An address belongs to one registration.
    if (comparisonKey(value) !== comparisonKey(this.#registration)) this.radioIds = [];
    this.#registration = value;
    void this.#search(value);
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

  get selectedConfigurations() {
    let configurations = this.preset?.configurations ?? [];
    return configurations.filter(({ id }) => this.configurationIds.includes(id));
  }

  /** The questions for this aircraft. */
  get steps(): Step[] {
    return STEPS.filter((step) => {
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
    if (page === 'configurations') return this.preset !== null;
    return this.configurationIds.length > 0;
  }

  selectPreset(preset: AircraftPreset): void {
    if (this.preset?.id === preset.id) return;
    this.preset = preset;
    // The pilot selects the configurations. A single one needs no choice.
    let [first, ...others] = preset.configurations;
    this.configurationIds = first && others.length === 0 ? [first.id] : [];
  }

  toggleConfiguration(id: string): void {
    this.configurationIds = toggle(this.configurationIds, id);
  }

  toggleRadioId(id: string): void {
    this.radioIds = toggle(this.radioIds, id);
  }

  /** Returns the values of the new aircraft. `fly` is the configuration that becomes active. */
  newAircraft(fly: string | null): NewAircraft {
    if (!this.preset) throw new Error('The new aircraft has no preset');
    return {
      registration: this.name,
      competitionId: this.competitionId.trim() || null,
      radioIds: this.radioIds,
      presetId: this.preset.id,
      presetConfigurationIds: this.selectedConfigurations.map(({ id }) => id),
      flyPresetConfigurationId: fly,
    };
  }

  /** Guesses until the pilot selects the preset, so that the number of bars rarely changes. */
  #mayHaveConfigurationChoice(): boolean {
    let presets = this.preset ? [this.preset] : this.suggestedPresets;
    return presets.some((preset) => preset.configurations.length > 1);
  }

  async #search(registration: string): Promise<void> {
    let suggestions: AircraftSuggestions;
    try {
      suggestions = await this.#suggest(registration);
    } catch (error) {
      console.error('Could not search FlarmNet', error);
      suggestions = { databaseAvailable: false, records: [], presetIds: [], unknownTypes: [] };
    }
    if (registration === this.#registration) this.suggestions = suggestions;
  }
}

function toggle(list: string[], id: string): string[] {
  return list.includes(id) ? list.filter((item) => item !== id) : [...list, id];
}

import type { AircraftSuggestionRecord } from '#lib/protocol/generated/AircraftSuggestionRecord.js';
import type { AircraftSuggestions } from '#lib/protocol/generated/AircraftSuggestions.js';

/** The FlarmNet search for the registration of one aircraft. */
export class FlarmnetSearch {
  #suggest: (registration: string) => Promise<AircraftSuggestions>;
  #registration: string | undefined;
  /** `null` until the first search result arrives. */
  suggestions = $state.raw<AircraftSuggestions | null>(null);

  constructor(suggest: (registration: string) => Promise<AircraftSuggestions>) {
    this.#suggest = suggest;
  }

  /** Searches a registration. A result for an earlier registration is ignored. */
  async run(registration: string): Promise<void> {
    this.#registration = registration;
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

/** Returns the different values of one field, in the order of the records. */
export function distinctValues(
  records: AircraftSuggestionRecord[],
  field: 'typeName' | 'competitionId',
): string[] {
  let values = records.flatMap((record) => record[field] ?? []);
  return values.filter((value, index) => values.indexOf(value) === index);
}

import type { AircraftPresetFamily } from '#lib/protocol/generated/AircraftPresetFamily.js';
import type { AircraftSuggestions } from '#lib/protocol/generated/AircraftSuggestions.js';

/** Returns a small part of the built-in preset catalog. */
export function presetFamiliesFixture(): AircraftPresetFamily[] {
  let single = [{ id: 'default', name: null }];
  return [
    {
      name: 'ASK 21',
      presets: [
        { id: 'ask-21', name: 'ASK 21', alternativeNames: ['K 21'], configurations: single },
        { id: 'ask-21-mi', name: 'ASK 21 Mi', alternativeNames: [], configurations: single },
      ],
    },
    {
      name: 'ASK 23',
      presets: [{ id: 'ask-23', name: 'ASK 23', alternativeNames: [], configurations: single }],
    },
    {
      name: 'Glasflügel 304',
      presets: [{ id: 'h-304', name: 'H 304', alternativeNames: [], configurations: single }],
    },
    {
      name: 'LS 8',
      presets: [
        {
          id: 'ls-8',
          name: 'LS 8',
          alternativeNames: [],
          configurations: [
            { id: '15m', name: '15 m' },
            { id: '15m-neo', name: '15 m neo winglets' },
            { id: '18m', name: '18 m' },
          ],
        },
        {
          id: 'ls-8-t',
          name: 'LS 8-t',
          alternativeNames: [],
          configurations: [
            { id: '15m', name: '15 m' },
            { id: '18m', name: '18 m' },
          ],
        },
      ],
    },
  ];
}

/** Returns suggestions from a FlarmNet database without a matching record. */
export function suggestionsFixture(values: Partial<AircraftSuggestions> = {}): AircraftSuggestions {
  return { databaseAvailable: true, records: [], presetIds: [], unknownTypes: [], ...values };
}

/** Returns suggestions from a record with a type that has no preset. */
export function ka8SuggestionsFixture(): AircraftSuggestions {
  return suggestionsFixture({
    records: [{ radioId: 'DD0022', competitionId: null, typeName: 'Ka-8' }],
    unknownTypes: ['Ka-8'],
  });
}

/** Returns suggestions from two records that name the family LS 8. */
export function ls8SuggestionsFixture(): AircraftSuggestions {
  return suggestionsFixture({
    records: [
      { radioId: '3E0008', competitionId: 'L8', typeName: 'LS-8' },
      { radioId: 'DD0008', competitionId: '4X', typeName: 'LS-8' },
    ],
    presetIds: ['ls-8', 'ls-8-t'],
  });
}

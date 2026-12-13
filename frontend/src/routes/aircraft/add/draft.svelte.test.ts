import { describe, expect, it, vi } from 'vitest';

import {
  ls8SuggestionsFixture,
  presetFamiliesFixture,
  suggestionsFixture,
} from '#lib/aircraft-presets.fixture.js';
import { AircraftDraft } from './draft.svelte.js';

const families = presetFamiliesFixture();
const ask21 = families[0]!.presets[0]!;
const ls8 = families[3]!.presets[0]!;

async function draftWith(suggestions = suggestionsFixture()): Promise<AircraftDraft> {
  let draft = new AircraftDraft(async () => suggestions);
  draft.families = families;
  draft.registration = ' d-0008 ';
  await Promise.resolve();
  return draft;
}

describe('AircraftDraft', () => {
  it('counts only the pages that the aircraft needs', async () => {
    let unknown = await draftWith();
    expect(unknown.steps).toEqual(['registration', 'type', 'competition-id', 'fly']);
    unknown.selectPreset(ls8);
    expect(unknown.steps).toContain('configurations');
    unknown.selectPreset(ask21);
    expect(unknown.steps).not.toContain('configurations');

    let found = await draftWith(ls8SuggestionsFixture());
    expect(found.steps).toEqual([
      'registration',
      'type',
      'configurations',
      'competition-id',
      'radio-ids',
      'fly',
    ]);
  });

  it('permits a page only after the answers that it needs', async () => {
    let draft = new AircraftDraft(async () => suggestionsFixture());
    expect(draft.permits('registration')).toBe(true);
    expect(draft.permits('type')).toBe(false);
    draft.registration = 'D-0008';
    expect(draft.permits('types')).toBe(true);
    expect(draft.permits('configurations')).toBe(false);
    draft.selectPreset(ls8);
    expect(draft.permits('configurations')).toBe(true);
    expect(draft.permits('fly')).toBe(false);
    draft.toggleConfiguration('18m');
    expect(draft.permits('fly')).toBe(true);
  });

  it('collects the values of the new aircraft in the order of the preset', async () => {
    let draft = await draftWith(ls8SuggestionsFixture());
    draft.selectPreset(ls8);
    draft.toggleConfiguration('18m');
    draft.toggleConfiguration('15m');
    draft.competitionId = ' aB ';
    draft.toggleRadioId('DD0008');

    expect(draft.newAircraft('18m')).toEqual({
      registration: 'D-0008',
      competitionId: 'aB',
      radioIds: ['DD0008'],
      presetId: 'ls-8',
      presetConfigurationIds: ['15m', '18m'],
      flyPresetConfigurationId: '18m',
    });
  });

  it('selects a single configuration and leaves out empty values', async () => {
    let draft = await draftWith();
    draft.selectPreset(ask21);

    expect(draft.newAircraft(null)).toEqual({
      registration: 'D-0008',
      competitionId: null,
      radioIds: [],
      presetId: 'ask-21',
      presetConfigurationIds: ['default'],
      flyPresetConfigurationId: null,
    });
  });

  it('keeps the configurations when the pilot selects the same preset again', async () => {
    let draft = await draftWith();
    draft.selectPreset(ls8);
    draft.toggleConfiguration('18m');
    draft.selectPreset(ls8);
    expect(draft.configurationIds).toEqual(['18m']);
  });

  it('discards the radio IDs of another registration', async () => {
    let draft = await draftWith(ls8SuggestionsFixture());
    draft.toggleRadioId('DD0008');
    draft.registration = 'D0008';
    expect(draft.radioIds).toEqual(['DD0008']);
    draft.registration = 'D-0009';
    expect(draft.radioIds).toEqual([]);
  });

  it('ignores suggestions for an older registration', async () => {
    let replies: ((value: ReturnType<typeof suggestionsFixture>) => void)[] = [];
    let draft = new AircraftDraft(() => new Promise((resolve) => replies.push(resolve)));
    draft.registration = 'D-0008';
    draft.registration = 'D-0009';
    replies[1]!(suggestionsFixture());
    replies[0]!(ls8SuggestionsFixture());
    await vi.waitFor(() => expect(draft.suggestions).not.toBeNull());
    await Promise.resolve();
    expect(draft.suggestions!.records).toEqual([]);
  });

  it('continues without suggestions when the search fails', async () => {
    let error = new Error('driver stopped');
    let log = vi.spyOn(console, 'error').mockImplementation(() => {});
    let draft = new AircraftDraft(() => Promise.reject(error));
    draft.registration = 'D-0008';
    await vi.waitFor(() => expect(draft.suggestions).not.toBeNull());
    expect(draft.suggestions!.databaseAvailable).toBe(false);
    expect(log).toHaveBeenCalledWith('Could not search FlarmNet', error);
    log.mockRestore();
  });
});

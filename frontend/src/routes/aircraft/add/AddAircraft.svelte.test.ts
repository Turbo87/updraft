import type { AddAircraftPage } from './draft.svelte.js';

import { describe, expect, it, vi } from 'vitest';
import { cleanup, render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import {
  ka8SuggestionsFixture,
  ls8SuggestionsFixture,
  presetFamiliesFixture,
  suggestionsFixture,
} from '#lib/aircraft-presets.fixture.js';
import AddAircraft from './AddAircraft.svelte';
import { AircraftDraft } from './draft.svelte.js';

const families = presetFamiliesFixture();
const ls8 = families[3]!.presets[0]!;

async function renderPage(
  addAircraftPage: AddAircraftPage,
  { suggestions = suggestionsFixture(), registration = 'D-0008', loadingFailed = false } = {},
) {
  let draft = new AircraftDraft(async () => suggestions);
  if (!loadingFailed) draft.families = families;
  if (registration) draft.registration = registration;
  await Promise.resolve();
  let props = {
    draft,
    page: addAircraftPage,
    knownRegistrations: ['D-0818'],
    loadingFailed,
    onRetry: vi.fn(),
    onBack: vi.fn(),
    onOpen: vi.fn(),
    onAdd: vi.fn().mockResolvedValue(undefined),
  };
  render(AddAircraft, props);
  return props;
}

function button(name: string | RegExp) {
  return page.getByRole('button', typeof name === 'string' ? { name, exact: true } : { name });
}

describe('AddAircraft.svelte', () => {
  it('requires a registration and shows the result of the search', async () => {
    let props = await renderPage('registration', {
      registration: '',
      suggestions: ls8SuggestionsFixture(),
    });
    let field = page.getByRole('textbox', { name: 'Registration' });
    await expect.element(field).toHaveFocus();
    await expect.element(field).toHaveAttribute('autocapitalize', 'characters');
    await expect.element(button('Next')).toBeDisabled();

    await field.fill('d0818');
    await expect
      .element(page.getByRole('status'))
      .toHaveTextContent('Aircraft database: LS-8, L8, 4X');
    await expect.element(page.getByText('D0818 is already in your list.')).toBeVisible();
    await button('Next').click();
    expect(props.onOpen).toHaveBeenCalledExactlyOnceWith('type');
  });

  it('suggests the variants of one family', async () => {
    let props = await renderPage('type', { suggestions: ls8SuggestionsFixture() });

    await expect
      .element(page.getByRole('heading', { name: 'Which LS 8 is D-0008?' }))
      .toBeVisible();
    await expect.element(page.getByText('The aircraft database says LS-8.')).toBeVisible();
    await button('Another type').click();
    expect(props.onOpen).toHaveBeenLastCalledWith('types');

    await button('LS 8-t 15 m, 18 m').click();
    expect(props.draft.preset!.id).toBe('ls-8-t');
    expect(props.onOpen).toHaveBeenLastCalledWith('configurations');
  });

  it('opens a family in the list of all types', async () => {
    let props = await renderPage('type');

    await expect
      .element(page.getByText('The aircraft database has no entry for it.'))
      .toBeVisible();
    await button('ASK 23').click();
    expect(props.draft.preset!.id).toBe('ask-23');
    expect(props.onOpen).toHaveBeenLastCalledWith('competition-id');

    await button('ASK 21 2 variants').click();
    await button('ASK 21 Mi').click();
    expect(props.draft.preset!.id).toBe('ask-21-mi');

    await page.getByRole('searchbox', { name: 'Search' }).fill('Ka 8');
    await expect.element(page.getByText('No type for “Ka 8”.')).toBeVisible();
  });

  it('names a type without a preset', async () => {
    let records = [{ radioId: 'DD0022', competitionId: null, typeName: 'Ka-8' }];
    await renderPage('type', {
      suggestions: suggestionsFixture({ records, unknownTypes: ['Ka-8'] }),
    });

    await expect
      .element(page.getByText('The aircraft database says Ka-8. Updraft has no preset for it.'))
      .toBeVisible();
  });

  it('does not mention the aircraft database when the device has none', async () => {
    await renderPage('type', { suggestions: suggestionsFixture({ databaseAvailable: false }) });

    await expect.element(button('ASK 23')).toBeVisible();
    await expect.element(page.getByText(/aircraft database/i)).not.toBeInTheDocument();
  });

  it('allows another attempt when the types do not load', async () => {
    let props = await renderPage('type', { loadingFailed: true });

    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not load the aircraft types.');
    await button('Retry').click();
    expect(props.onRetry).toHaveBeenCalledOnce();
  });

  it('requires at least one configuration', async () => {
    let props = await renderPage('configurations');
    props.draft.selectPreset(ls8);

    let configuration = page.getByRole('checkbox', { name: '18 m' });
    await expect.element(configuration).not.toBeChecked();
    await expect.element(button('Next')).toBeDisabled();
    await configuration.click();
    await expect.element(configuration).toBeChecked();
    await button('Next').click();
    expect(props.onOpen).toHaveBeenCalledExactlyOnceWith('competition-id');
  });

  it('uses a competition ID from the aircraft database or keeps the case of the entered one', async () => {
    let props = await renderPage('competition-id', { suggestions: ls8SuggestionsFixture() });
    let field = page.getByRole('textbox', { name: 'Competition ID' });
    await expect.element(field).toHaveAttribute('autocapitalize', 'characters');
    await expect.element(button('Next')).toBeDisabled();

    await button('Aircraft database: 4X').click();
    await expect.element(field).toHaveValue('4X');
    await field.fill('aB');
    await button('Next').click();
    expect(props.draft.competitionId).toBe('aB');
    expect(props.onOpen).toHaveBeenLastCalledWith('radio-ids');

    await button('It does not have one').click();
    expect(props.draft.competitionId).toBe('');
    expect(props.onOpen).toHaveBeenCalledTimes(2);
  });

  it('lets the pilot select each radio ID', async () => {
    let props = await renderPage('radio-ids', { suggestions: ls8SuggestionsFixture() });
    await expect.element(button('Next')).toBeDisabled();

    await page.getByRole('checkbox', { name: 'DD0008 Aircraft database: LS-8, 4X' }).click();
    expect(props.draft.radioIds).toEqual(['DD0008']);
    await button('Next').click();
    expect(props.onOpen).toHaveBeenLastCalledWith('fly');

    await button('None of these').click();
    expect(props.draft.radioIds).toEqual([]);
  });

  it('adds the aircraft with each answer', async () => {
    let props = await renderPage('fly');
    props.draft.selectPreset(ls8);
    props.draft.toggleConfiguration('15m');
    await expect.element(button('Yes')).toBeVisible();
    props.draft.toggleConfiguration('18m');

    await button('Yes, with 18 m').click();
    expect(props.onAdd).toHaveBeenLastCalledWith(1);
    await button('Not now').click();
    expect(props.onAdd).toHaveBeenLastCalledWith(null);
  });

  it('continues without a preset from the suggestions and from the list', async () => {
    for (let suggestions of [ls8SuggestionsFixture(), ka8SuggestionsFixture()]) {
      let props = await renderPage('type', { suggestions });
      await button('Continue without a preset').click();
      expect(props.draft.withoutPreset).toBe(true);
      expect(props.onOpen).toHaveBeenCalledExactlyOnceWith('type-name');
      await cleanup();
    }
  });

  it('asks for the optional name of the type', async () => {
    let props = await renderPage('type-name', { suggestions: ka8SuggestionsFixture() });
    props.draft.skipPreset();
    let field = page.getByRole('textbox', { name: 'Type' });
    await expect.element(field).toHaveValue('Ka-8');
    await expect.element(button('Skip')).not.toBeInTheDocument();
    await button('Next').click();
    expect(props.onOpen).toHaveBeenLastCalledWith('competition-id');

    await field.fill('');
    await button('Skip').click();
    expect(props.onOpen).toHaveBeenCalledTimes(2);
  });

  it('limits the length of each text', async () => {
    for (let [addAircraftPage, name, limit] of [
      ['registration', 'Registration', 100],
      ['type-name', 'Type', 100],
      ['competition-id', 'Competition ID', 10],
    ] as const) {
      await renderPage(addAircraftPage, { registration: '' });
      let field = page.getByRole('textbox', { name });
      await userEvent.type(field, 'A'.repeat(limit + 1));
      await expect.element(field).toHaveValue('A'.repeat(limit));
      await cleanup();
    }
  });

  it('flies an aircraft without a preset', async () => {
    let props = await renderPage('fly');
    props.draft.skipPreset();
    await button('Yes').click();
    expect(props.onAdd).toHaveBeenLastCalledWith(0);
  });

  it('adds the aircraft only once and reports a failure', async () => {
    let props = await renderPage('fly');
    let reject: (error: Error) => void = () => {};
    props.onAdd.mockReturnValueOnce(new Promise((_, fail) => (reject = fail)));

    await button('Not now').click();
    await expect.element(button('Not now')).toBeDisabled();
    reject(new Error('driver stopped'));
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not add the aircraft. Try again.');
    await expect.element(button('Not now')).toBeEnabled();
  });
});

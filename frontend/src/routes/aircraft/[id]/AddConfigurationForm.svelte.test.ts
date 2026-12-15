import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import AddConfigurationForm from './AddConfigurationForm.svelte';

const [ls8, ask21] = fleetFixture().aircraft;
const neo = { id: '15m-neo', name: '15 m neo winglets' };
const name = page.getByRole('textbox', { name: 'Name' });
const addButton = page.getByRole('button', { name: 'Add' });
const copy = page.getByRole('radio', { name: 'Copy of 15 m' });
const preset = page.getByRole('radio', { name: '15 m neo winglets' });

function renderForm(aircraft = ls8!, presetConfigurations = [neo]) {
  let onAdd = vi.fn().mockResolvedValue(undefined);
  render(AddConfigurationForm, { aircraft, presetConfigurations, units: metricUnits, onAdd });
  return onAdd;
}

describe('AddConfigurationForm.svelte', () => {
  it('copies a configuration of the aircraft', async () => {
    let onAdd = renderForm();

    await expect.element(addButton).toBeDisabled();
    await copy.click();
    await expect.element(addButton).toBeDisabled();
    await name.fill(' Competition ');
    await addButton.click();

    let configurationId = ls8!.configurations[0]!.id;
    expect(onAdd.mock.calls).toEqual([['Competition', { type: 'copy', configurationId }]]);
  });

  it('adds a configuration of the preset with its name', async () => {
    let onAdd = renderForm();

    await preset.click();
    await expect.element(name).toHaveValue('15 m neo winglets');
    await addButton.click();

    expect(onAdd.mock.calls).toEqual([
      ['15 m neo winglets', { type: 'preset', presetConfigurationId: '15m-neo' }],
    ]);
  });

  it('keeps the options while the new configuration opens', async () => {
    let onAdd = vi.fn();
    let added = { ...ls8!.configurations[0]!, id: 'added', name: '15 m neo winglets' };
    let { rerender } = await render(AddConfigurationForm, {
      aircraft: ls8!,
      presetConfigurations: [neo],
      units: metricUnits,
      onAdd: async () => {
        onAdd();
        await rerender({
          aircraft: { ...ls8!, configurations: [...ls8!.configurations, added] },
          presetConfigurations: [],
        });
      },
    });

    await preset.click();
    await addButton.click();
    await expect.poll(() => onAdd).toHaveBeenCalled();

    await expect.element(preset).toBeChecked();
    await expect
      .element(page.getByRole('radio', { name: 'Copy of 15 m neo winglets' }))
      .not.toBeInTheDocument();
  });

  it('removes the name of the preset when the pilot selects a copy instead', async () => {
    renderForm();

    await preset.click();
    await copy.click();

    await expect.element(name).toHaveValue('');
  });

  it('keeps the name that the pilot entered', async () => {
    renderForm();

    await name.fill('Neo');
    await preset.click();
    await expect.element(name).toHaveValue('Neo');
    await copy.click();
    await expect.element(name).toHaveValue('Neo');
  });

  it('asks for the values to start with', async () => {
    let onAdd = renderForm();

    await name.fill('Competition');
    await addButton.click();

    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Select what the configuration starts with.');
    expect(onAdd).not.toHaveBeenCalled();

    await copy.click();
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  });

  it('copies the only configuration without a question', async () => {
    let onAdd = renderForm(ask21!, []);

    await expect.element(page.getByRole('radio')).not.toBeInTheDocument();
    await name.fill('Club');
    await userEvent.keyboard('{Enter}');

    let configurationId = ask21!.configurations[0]!.id;
    expect(onAdd.mock.calls).toEqual([['Club', { type: 'copy', configurationId }]]);
  });

  it('rejects the name of another configuration', async () => {
    let onAdd = renderForm(ask21!, []);

    await name.fill('standard');
    await addButton.click();

    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Another configuration of this aircraft has this name.');
    expect(onAdd).not.toHaveBeenCalled();
  });

  it('keeps the name when the core rejects the configuration', async () => {
    let onAdd = renderForm(ask21!, []);
    onAdd.mockRejectedValue(new Error('driver stopped'));

    await name.fill('Club');
    await addButton.click();

    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not add the configuration. Try again.');
    await expect.element(name).toHaveValue('Club');
    await expect.element(addButton).toBeEnabled();
  });
});

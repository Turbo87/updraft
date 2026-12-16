import type { PolarValues } from '#lib/protocol/generated/PolarValues.js';
import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../../../app.css';
import 'virtual:uno.css';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { LS8_15M_POLAR, LS8_18M_POLAR, previewPolarFixture } from '#lib/polar.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import PolarScreen from './PolarScreen.svelte';

const preset = fleetFixture().aircraft[0]!.configurations[0]!;
const own = { ...preset, polar: LS8_18M_POLAR };
const withoutValues = {
  ...preset,
  polar: null,
  presetPolar: null,
  wingArea: null,
  presetWingArea: null,
};

const button = (name: string) => page.getByRole('button', { name, exact: true });
const field = (name: string) => page.getByRole('textbox', { name });
const speed = (point: number) => field(`Speed of point ${point}`);
const sink = (point: number) => field(`Sink of point ${point}`);
const legend = page.getByRole('list');
const question = page.getByRole('alertdialog', { name: 'Discard the changes?' });

async function renderScreen(configuration: PublishedAircraftConfiguration) {
  let props = {
    configuration,
    subtitle: 'D-0008, 15 m',
    units: metricUnits,
    backLabel: 'Back to the configuration',
    onLeave: vi.fn(),
    previewPolar: async (polar: PolarValues) => previewPolarFixture(polar),
    onChange: vi.fn().mockResolvedValue(undefined),
  };
  return { ...props, props, ...(await render(PolarScreen, props)) };
}

afterEach(() => applyLocaleSetting('en'));

describe('PolarScreen.svelte', () => {
  it('shows the polar of the preset without a button', async () => {
    await renderScreen(preset);

    await expect.element(speed(1)).toHaveValue('90');
    await expect.element(sink(3)).toHaveValue('1.92');
    await expect.element(field('Reference mass')).toHaveValue('346.5');
    await expect
      .element(page.getByText('Best glide 44 at 102 km/h', { exact: true }))
      .toBeVisible();
    await expect
      .element(page.getByText('Minimum sink 0.59 m/s at 84 km/h', { exact: true }))
      .toBeVisible();
    await expect.element(legend).toHaveTextContent(/^Preset$/);
    for (let name of ['Use preset', 'Discard changes', 'Save']) {
      await expect.element(button(name)).not.toBeInTheDocument();
    }
  });

  it('uses the decimal comma for the minimum sink in German', async () => {
    applyLocaleSetting('de');
    await renderScreen(preset);

    await expect
      .element(page.getByText('Geringstes Sinken 0,59 m/s bei 84 km/h', { exact: true }))
      .toBeVisible();
  });

  it('uses the decimal comma in the fields in German', async () => {
    applyLocaleSetting('de');
    let { onChange } = await renderScreen({ ...preset, wingArea: 10.9 });

    await expect.element(field('Sinken von Punkt 3')).toHaveValue('1,92');
    await expect.element(field('Bezugsmasse')).toHaveValue('346,5');
    await expect.element(button('Speichern')).not.toBeInTheDocument();
    await expect.element(field('Flügelfläche')).toHaveValue('10,9');

    await button('„10,5“ aus der Vorlage verwenden').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'wingArea',
      configurationId: preset.id,
      wingArea: null,
    });
  });

  it('saves the polar only with the button', async () => {
    let { onChange, props, rerender } = await renderScreen(preset);

    await speed(2).fill('140');
    await sink(2).fill('1,1');
    await expect.element(legend).toHaveTextContent('New Saved (preset)');
    await expect
      .element(page.getByRole('status'))
      .toHaveTextContent('Not saved. Updraft still uses the saved polar.');
    expect(onChange).not.toHaveBeenCalled();

    await button('Save').click();
    let values = structuredClone(LS8_15M_POLAR.values);
    values.points[1] = { speedMetersPerSecond: 140 / 3.6, sinkMetersPerSecond: 1.1 };
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'polar',
      configurationId: preset.id,
      polar: {
        ...values,
        points: [
          values.points[0],
          { speedMetersPerSecond: expect.closeTo(140 / 3.6, 9), sinkMetersPerSecond: 1.1 },
          values.points[2],
        ],
      },
    });

    let polar = onChange.mock.calls[0]![0].polar;
    await rerender({
      ...props,
      configuration: {
        ...preset,
        polar: { values: polar, evaluation: previewPolarFixture(polar).evaluation! },
      },
    });
    await expect.element(button('Save')).not.toBeInTheDocument();
    await expect.element(sink(2)).toHaveValue('1.10');
    await expect.element(legend).toHaveTextContent('Saved Preset');
  });

  it('offers either the preset or the saved polar', async () => {
    let { onChange } = await renderScreen(own);
    await expect.element(legend).toHaveTextContent('Saved Preset');

    await sink(1).fill('0.6');
    await expect.element(button('Use preset')).not.toBeInTheDocument();
    await expect.element(legend).toHaveTextContent('New Saved');
    await button('Discard changes').click();
    await expect.element(sink(1)).toHaveValue('0.53');

    await button('Use preset').click();
    await expect.element(field('Reference mass')).toHaveValue('346.5');
    await expect.element(legend).toHaveTextContent('New (preset) Saved');
    expect(onChange).not.toHaveBeenCalled();
    await button('Save').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'polar',
      configurationId: preset.id,
      polar: LS8_15M_POLAR.values,
    });
  });

  it('does not save an incomplete or unusable polar', async () => {
    await renderScreen(preset);

    await speed(2).fill('');
    await expect
      .element(page.getByRole('status'))
      .toHaveTextContent('Enter all three points and the reference mass.');
    await expect.element(button('Save')).toBeDisabled();

    await speed(2).fill('90');
    await expect.element(page.getByRole('alert')).toHaveTextContent('Check the numbers.');
    await expect.element(legend).toHaveTextContent('Unusable Saved (preset)');
    await expect.element(page.getByText(/^Best glide/)).not.toBeInTheDocument();
    await expect.element(button('Save')).toBeDisabled();

    await speed(2).fill('120');
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
    await expect.element(button('Save')).toBeEnabled();
  });

  it('keeps the values when the change fails', async () => {
    let { onChange } = await renderScreen(preset);
    onChange.mockRejectedValue(new Error('driver stopped'));

    await sink(1).fill('0.7');
    await button('Save').click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not save the change. Try again.');
    await expect.element(sink(1)).toHaveValue('0.7');
    await expect.element(button('Save')).toBeEnabled();
  });

  it('asks before it discards the changes', async () => {
    let { onLeave } = await renderScreen(preset);

    await sink(1).fill('0.7');
    await button('Back to the configuration').click();
    await question.getByRole('button', { name: 'Keep editing' }).click();
    await expect.element(question).not.toBeInTheDocument();
    await expect.element(sink(1)).toHaveValue('0.7');
    expect(onLeave).not.toHaveBeenCalled();

    await button('Back to the configuration').click();
    await question.getByRole('button', { name: 'Discard changes' }).click();
    expect(onLeave).toHaveBeenCalledOnce();
  });

  it('leaves without a question when nothing changed', async () => {
    let { onLeave } = await renderScreen(own);
    await button('Back to the configuration').click();
    expect(onLeave).toHaveBeenCalledOnce();
  });

  it('keeps the changes of the polar when the wing area changes', async () => {
    let { props, onChange, rerender } = await renderScreen(preset);
    await sink(1).fill('0.7');

    await field('Wing area').fill('10,9');
    await page.getByRole('heading', { name: 'Polar', exact: true }).click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'wingArea',
      configurationId: preset.id,
      wingArea: 10.9,
    });
    await rerender({
      ...props,
      configuration: { ...structuredClone(preset), wingArea: 10.9 },
    });
    await expect.element(sink(1)).toHaveValue('0.7');

    await button('Use “10.5” from the preset').click();
    expect(onChange).toHaveBeenLastCalledWith({
      type: 'wingArea',
      configurationId: preset.id,
      wingArea: null,
    });
  });

  it('rejects a wing area that is not above 0', async () => {
    let { onChange } = await renderScreen(preset);
    for (let text of ['0', '-10', 'abc']) {
      await field('Wing area').fill(text);
      await page.getByRole('heading', { name: 'Polar', exact: true }).click();
      await expect.element(page.getByText('Enter a number above 0.')).toBeVisible();
    }
    expect(onChange).not.toHaveBeenCalled();
  });

  it('accepts values for an unknown preset', async () => {
    let { onChange } = await renderScreen(withoutValues);
    await expect.element(page.getByText(/does not know the preset/)).toBeVisible();
    await expect
      .element(page.getByText('Without a polar, Updraft shows no netto and no arrival heights.'))
      .toBeVisible();

    for (let [index, values] of [
      ['90', '0.6'],
      ['130', '0.97'],
      ['170', '1.92'],
    ].entries()) {
      await speed(index + 1).fill(values[0]!);
      await sink(index + 1).fill(values[1]!);
    }
    await expect.element(button('Save')).toBeDisabled();
    await field('Reference mass').fill('346.5');
    await button('Save').click();
    expect(onChange).toHaveBeenCalledOnce();
  });

  it('removes an own polar that has no preset', async () => {
    let { onChange } = await renderScreen({ ...withoutValues, polar: LS8_15M_POLAR });
    for (let point of [1, 2, 3]) {
      await speed(point).fill('');
      await sink(point).fill('');
    }
    await field('Reference mass').fill('');
    await button('Save').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'polar',
      configurationId: preset.id,
      polar: null,
    });
  });
});

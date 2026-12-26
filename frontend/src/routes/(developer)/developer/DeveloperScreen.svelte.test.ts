import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import { settingsFixture } from '#lib/settings.fixture.js';
import DeveloperScreen from './DeveloperScreen.svelte';

it('disables developer mode and blocks the button until the change ends', async () => {
  let { promise, resolve } = Promise.withResolvers<void>();
  let changeSetting = vi.fn(() => promise);
  render(DeveloperScreen, {
    settings: settingsFixture(),
    ognStatus: null,
    canDisable: true,
    changeSetting,
  });
  let disable = page.getByRole('button', { name: 'Disable developer mode' });

  await disable.click();

  expect(changeSetting).toHaveBeenCalledExactlyOnceWith({ type: 'developerMode', enabled: false });
  await expect.element(disable).toBeDisabled();
  resolve();
  await expect.element(disable).toBeEnabled();
});

it('shows an error when developer mode stays on and accepts another tap', async () => {
  let changeSetting = vi.fn().mockRejectedValueOnce(new Error()).mockResolvedValueOnce(undefined);
  render(DeveloperScreen, {
    settings: settingsFixture(),
    ognStatus: null,
    canDisable: true,
    changeSetting,
  });
  let disable = page.getByRole('button', { name: 'Disable developer mode' });

  await disable.click();
  let error = page.getByRole('alert');
  await expect.element(error).toHaveTextContent('Could not change developer mode.');

  await disable.click();
  await expect.element(error).not.toBeInTheDocument();
});

it('has no button while developer mode cannot be disabled', async () => {
  render(DeveloperScreen, {
    settings: settingsFixture(),
    ognStatus: null,
    canDisable: false,
    changeSetting: async () => {},
  });

  await expect.element(page.getByRole('link', { name: 'Debug recordings' })).toBeVisible();
  await expect
    .element(page.getByRole('button', { name: 'Disable developer mode' }))
    .not.toBeInTheDocument();
});

it.each(['Log files', 'Debug recordings'])(
  'shows the link "%s" above all switches',
  async (name) => {
    render(DeveloperScreen, {
      settings: settingsFixture(),
      ognStatus: null,
      canDisable: true,
      changeSetting: async () => {},
    });
    let link = page.getByRole('link', { name });
    await expect.element(link).toBeVisible();

    let position = link
      .element()
      .compareDocumentPosition(page.getByRole('switch').first().element());
    expect(position).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
  },
);

it.each([
  { type: 'debugPanel', name: 'Debug panel' },
  { type: 'tileBoundaries', name: 'Tile boundaries' },
  { type: 'hitAreas', name: 'Hit areas of traffic and waypoints' },
  { type: 'collisionBoxes', name: 'Label collision boxes' },
  { type: 'mapPadding', name: 'Map padding' },
  { type: 'overdraw', name: 'Overdraw Hides the normal map colours.' },
  { type: 'continuousRedraw', name: 'Continuous redraw Uses more battery.' },
] as const)('turns $type on and off', async ({ type, name }) => {
  let { promise, resolve } = Promise.withResolvers<void>();
  let changeSetting = vi.fn().mockReturnValueOnce(promise).mockRejectedValueOnce(new Error());
  let view = await render(DeveloperScreen, {
    settings: settingsFixture(),
    ognStatus: null,
    canDisable: true,
    changeSetting,
  });
  let option = page.getByRole('switch', { name });
  await expect.element(option).not.toBeChecked();

  await option.click();

  expect(changeSetting).toHaveBeenLastCalledWith({ type, enabled: true });
  await expect.element(option).toBeDisabled();
  await expect.element(option).not.toBeChecked();
  await view.rerender({ settings: settingsFixture({ [type]: true }) });
  resolve();
  await expect.element(option).toBeEnabled();
  await expect.element(option).toBeChecked();
  expect(page.getByRole('switch', { checked: true }).elements()).toHaveLength(1);

  await option.click();

  expect(changeSetting).toHaveBeenLastCalledWith({ type, enabled: false });
  await expect.element(page.getByRole('alert')).toHaveTextContent('Could not save the change.');
  await expect.element(option).toBeChecked();
});

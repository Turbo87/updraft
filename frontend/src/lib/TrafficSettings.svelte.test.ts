import type { ComponentProps } from 'svelte';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import TrafficSettings from './TrafficSettings.svelte';

type Props = ComponentProps<typeof TrafficSettings>;

const correction = page.getByRole('group', { name: 'FLARM position correction' });
const ognTraffic = page.getByRole('group', { name: 'WeGlide Live traffic' });

function props(overrides: Partial<Props> = {}): Props {
  return {
    enabled: true,
    setEnabled: vi.fn(),
    ognTraffic: true,
    setOgnTraffic: vi.fn(),
    relativeAltitudeDistance: 10_000,
    distanceUnit: 'km',
    setRelativeAltitudeDistance: vi.fn(),
    trailMode: 'vario',
    setTrailMode: vi.fn(),
    ...overrides,
  };
}

it('restores correction after failure and accepts both modes', async () => {
  let setEnabled = vi.fn().mockRejectedValueOnce(new Error('driver stopped'));
  let screen = await render(TrafficSettings, props({ setEnabled }));
  let enabled = correction.getByRole('radio', { name: /^Enabled/ });
  let disabled = correction.getByRole('radio', { name: 'Disabled', exact: true });
  await expect.element(enabled).toBeChecked();
  await disabled.click();
  await expect
    .element(page.getByRole('alert'))
    .toHaveTextContent('Could not change FLARM position correction.');
  await expect.element(enabled).toBeChecked();
  expect(setEnabled).toHaveBeenCalledExactlyOnceWith(false);
  setEnabled.mockResolvedValue(undefined);
  await disabled.click();
  await screen.rerender({ enabled: false });
  await expect.element(disabled).toBeChecked();
  await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  await enabled.click();
  await screen.rerender({ enabled: true });
  await expect.element(enabled).toBeChecked();
  expect(setEnabled).toHaveBeenLastCalledWith(true);
});

it('keeps a pending disabled choice selected until its command settles', async () => {
  let completion = Promise.withResolvers<void>();
  await render(TrafficSettings, props({ setEnabled: () => completion.promise }));
  let enabled = correction.getByRole('radio', { name: /^Enabled/ });
  let disabled = correction.getByRole('radio', { name: 'Disabled', exact: true });
  await disabled.click();
  await expect.element(disabled).toBeChecked();
  await expect.element(enabled).toBeDisabled();
  completion.resolve();
  await expect.element(enabled).toBeChecked();
  await expect.element(disabled).toBeEnabled();
});

it('changes the mode of the traffic trails and reports a failure', async () => {
  let setTrailMode = vi.fn().mockResolvedValueOnce(undefined);
  let screen = await render(TrafficSettings, props({ setTrailMode }));
  let trails = page.getByRole('group', { name: 'Traffic trails' });

  await expect.element(trails.getByRole('radio', { name: 'Climb and sink' })).toBeChecked();
  await trails.getByRole('radio', { name: 'One colour' }).click();
  expect(setTrailMode).toHaveBeenCalledExactlyOnceWith('solid');
  await screen.rerender({ trailMode: 'solid' });
  await expect.element(trails.getByRole('radio', { name: 'One colour' })).toBeChecked();

  setTrailMode.mockRejectedValue(new Error('driver stopped'));
  await trails.getByRole('radio', { name: 'Off' }).click();
  expect(setTrailMode).toHaveBeenLastCalledWith('off');
  await expect
    .element(page.getByRole('alert'))
    .toHaveTextContent('Could not change the traffic trails.');
});

it('turns WeGlide Live traffic off and reports a failure', async () => {
  let setOgnTraffic = vi.fn().mockRejectedValue(new Error('driver stopped'));
  await render(TrafficSettings, props({ setOgnTraffic }));

  await expect.element(ognTraffic.getByRole('radio', { name: /^Enabled/ })).toBeChecked();
  await ognTraffic.getByRole('radio', { name: 'Disabled', exact: true }).click();
  expect(setOgnTraffic).toHaveBeenCalledExactlyOnceWith(false);
  await expect
    .element(page.getByRole('alert'))
    .toHaveTextContent('Could not change the WeGlide Live traffic.');
});

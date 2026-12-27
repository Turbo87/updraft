import type { ComponentProps } from 'svelte';
import type { ReceivedValues } from '#lib/protocol/generated/ReceivedValues.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../../../app.css';

import { enteredValues } from '#lib/traffic.fixture.js';
import { withViewport } from '#lib/viewport.fixture.js';
import EditTraffic from './EditTraffic.svelte';

const received: ReceivedValues = {
  competitionId: { text: 'AB', source: 'ogn' },
  registration: { text: 'D-1234', source: 'database' },
  aircraftModel: { text: 'LS 8', source: 'broadcast' },
  frequency: { text: '123.5', source: 'database' },
};

async function renderRow(props: Partial<ComponentProps<typeof EditTraffic>> = {}) {
  let onSave = vi.fn().mockResolvedValue(undefined);
  let view = await render(EditTraffic, { name: 'AB', received, onSave, ...props });
  return { onSave, ...view };
}

const row = page.getByRole('button', { name: 'Edit data' });
const dialog = page.getByRole('dialog', { name: 'Edit AB' });
const save = dialog.getByRole('button', { name: 'Save' });

function field(name: string) {
  return dialog.getByRole('textbox', { name });
}

/** Returns the text of each field, with its placeholder and its hint or error in brackets. */
function readFields(): Record<string, string> {
  let labels = [...dialog.element().querySelectorAll('label')];
  return Object.fromEntries(
    labels.map((label) => {
      let input = label.querySelector('input')!;
      let description = document.getElementById(input.getAttribute('aria-describedby') ?? '');
      let details = [input.placeholder, description?.textContent.trim()].filter(Boolean);
      let suffix = details.length > 0 ? ` [${details.join(', ')}]` : '';
      return [label.querySelector('.label')!.textContent, `${input.value}${suffix}`];
    }),
  );
}

it('lists the fields that the pilot changed', async () => {
  let { rerender } = await renderRow();
  await expect.element(row).toHaveTextContent('Pilot, frequency, note');

  await rerender({ entered: enteredValues({ note: 'Tow pilot', competitionId: 'XY' }) });
  await expect.element(row).toHaveTextContent('From you: Competition ID, Note');

  // The received values became equal to the entered ones.
  let equal = enteredValues({ competitionId: 'AB', frequency: '123.500' });
  await rerender({ entered: equal });
  await expect.element(row).toHaveTextContent('Pilot, frequency, note');
});

it('shows the entered values, else the received values', async () => {
  await renderRow({ entered: enteredValues({ competitionId: 'XY', pilot: 'Jane Doe' }) });
  await row.click();

  expect(readFields()).toEqual({
    'Competition ID': 'XY [AB, WeGlide Live: AB]',
    Pilot: 'Jane Doe',
    Registration: 'D-1234 [D-1234]',
    Aircraft: 'LS 8 [LS 8]',
    Frequency: '123.5 [123.5]',
    Note: '',
  });

  await field('Competition ID').clear();
  await field('Registration').fill('D-5678');
  await field('Aircraft').fill('LS 8 neo');
  await field('Frequency').fill('123,500');
  expect(readFields()).toMatchObject({
    'Competition ID': ' [AB]',
    Registration: 'D-5678 [D-1234, FlarmNet: D-1234]',
    Aircraft: 'LS 8 neo [LS 8, FLARM: LS 8]',
    Frequency: '123,500 [123.5]',
  });
});

it('shows the pilot from WeGlide and saves only another name', async () => {
  let withPilot = { ...received, pilot: { text: 'Lena Vogt', source: 'weglide' as const } };
  let { onSave } = await renderRow({ received: withPilot });
  await row.click();
  expect(readFields()).toMatchObject({ Pilot: 'Lena Vogt [Lena Vogt]' });

  await save.click();
  expect(onSave).toHaveBeenLastCalledWith(enteredValues());

  await row.click();
  await field('Pilot').fill('Leni');
  expect(readFields()).toMatchObject({ Pilot: 'Leni [Lena Vogt, WeGlide: Lena Vogt]' });
  await save.click();
  expect(onSave).toHaveBeenLastCalledWith(enteredValues({ pilot: 'Leni' }));
});

it('saves the entered values without the received values', async () => {
  let entered = enteredValues({ competitionId: 'XY', pilot: 'Jane Doe', note: 'Tow pilot' });
  let { onSave } = await renderRow({ entered });
  await row.click();
  await field('Competition ID').clear();
  await field('Frequency').fill('122,2');
  await field('Note').fill(' Flies on Saturdays ');
  await save.click();

  expect(onSave).toHaveBeenCalledExactlyOnceWith(
    enteredValues({ pilot: 'Jane Doe', frequency: '122.200', note: 'Flies on Saturdays' }),
  );
  await expect.element(dialog).not.toBeInTheDocument();

  // A canceled edit is not in the next one.
  await row.click();
  await expect.element(field('Pilot')).toHaveValue('Jane Doe');
  await field('Pilot').fill('John');
  await dialog.getByRole('button', { name: 'Close' }).click();
  await row.click();
  await expect.element(field('Pilot')).toHaveValue('Jane Doe');
});

it('follows a new received value except in a field that the pilot changed', async () => {
  let { onSave, rerender } = await renderRow();
  await row.click();
  await field('Registration').fill('D-5678');
  await rerender({
    received: {
      competitionId: { text: 'CD', source: 'broadcast' },
      registration: { text: 'D-9999', source: 'broadcast' },
    },
  });

  expect(readFields()).toMatchObject({
    'Competition ID': 'CD [CD]',
    Registration: 'D-5678 [D-9999, FLARM: D-9999]',
  });
  await save.click();
  expect(onSave).toHaveBeenCalledExactlyOnceWith(enteredValues({ registration: 'D-5678' }));
});

it('does not save a frequency outside the band', async () => {
  let { onSave } = await renderRow();
  await row.click();

  for (let text of ['117.995', '137', 'abc']) {
    await field('Frequency').fill(text);
    await field('Note').fill('Tow pilot');
    await save.click();
    await expect
      .element(dialog.getByRole('alert'))
      .toHaveTextContent('Enter a frequency from 118.000 to 136.990.');
    await expect.element(field('Frequency')).toHaveFocus();
  }
  expect(onSave).not.toHaveBeenCalled();

  await field('Frequency').fill('136.990');
  await expect.element(dialog.getByRole('alert')).not.toBeInTheDocument();
  await save.click();
  expect(onSave).toHaveBeenCalledExactlyOnceWith(
    enteredValues({ frequency: '136.990', note: 'Tow pilot' }),
  );
});

it('keeps the texts when the change fails', async () => {
  let onSave = vi.fn().mockRejectedValueOnce(new Error('stopped')).mockResolvedValue(undefined);
  await renderRow({ onSave });
  await row.click();
  await field('Pilot').fill('Jane Doe');
  await save.click();

  let alert = dialog.getByRole('alert');
  await expect.element(alert).toHaveTextContent('Could not save the change. Try again.');
  await expect.element(field('Pilot')).toHaveValue('Jane Doe');

  await save.click();
  await expect.element(dialog).not.toBeInTheDocument();
});

it('moves to the next field with Enter and saves after the last one', async () => {
  let { onSave } = await renderRow();
  await row.click();
  await field('Frequency').click();
  await userEvent.keyboard('{Enter}');
  await expect.element(field('Note')).toHaveFocus();
  await userEvent.keyboard('Tow pilot{Enter}');

  expect(onSave).toHaveBeenCalledExactlyOnceWith(enteredValues({ note: 'Tow pilot' }));
});

it('keeps an open form when the row is disabled', async () => {
  let { rerender } = await renderRow();
  await row.click();
  await field('Pilot').fill('Jane Doe');
  await rerender({ disabled: true });
  await expect.element(field('Pilot')).toHaveValue('Jane Doe');

  await dialog.getByRole('button', { name: 'Close' }).click();
  await expect.element(row).toBeDisabled();
});

it('fits the form in a narrow window with large text', async () => {
  await withViewport(async (root) => {
    await page.viewport(360, 780);
    root.style.fontSize = '200%';
    await renderRow({ entered: enteredValues({ competitionId: 'XY' }) });
    await row.click();
    await expect.element(dialog).toBeVisible();
    let { scrollWidth, clientWidth } = dialog.element();
    expect(scrollWidth).toBe(clientWidth);
  });
});

/** Returns the space above the label of the field and the space between the field and the button. */
function spaceAround(input: Element): [number, number] {
  let label = input.closest('label')!.getBoundingClientRect();
  let { bottom } = input.getBoundingClientRect();
  let { top } = save.element().getBoundingClientRect();
  return [label.top - dialog.element().getBoundingClientRect().top, top - bottom];
}

it.each([
  ['portrait', 360, 780],
  ['portrait with a keyboard', 360, 470],
  ['landscape', 780, 360],
  ['landscape with a keyboard', 780, 151],
])('keeps the focused field visible in %s', async (_, width, height) => {
  await withViewport(async () => {
    await page.viewport(412, 915);
    await renderRow();
    await row.click();
    for (let name of ['Competition ID', 'Aircraft', 'Frequency', 'Note']) {
      await page.viewport(412, 915);
      dialog.element().scrollTop = 0;
      let input = field(name).element() as HTMLInputElement;
      input.focus();
      await page.viewport(width, height);
      let space = () =>
        Math.min(...spaceAround(input), height - input.getBoundingClientRect().bottom);
      await expect.poll(space, { message: name }).toBeGreaterThan(0);
    }
  });
});

it('scrolls to a half-hidden field after a tap on it', async () => {
  await withViewport(async () => {
    await page.viewport(360, 420);
    await renderRow();
    await row.click();
    await field('Competition ID').click();
    let input = field('Note').element() as HTMLInputElement;
    dialog.element().scrollTop = 0;
    let bottom = () => save.element().getBoundingClientRect().top;
    dialog.element().scrollTop = input.getBoundingClientRect().top - bottom() + 20;
    expect(spaceAround(input)[1]).toBeLessThan(0);

    // The browser does not scroll when a tap moves the focus.
    input.focus({ preventScroll: true });
    await expect.poll(() => spaceAround(input)[1]).toBeGreaterThan(0);
  });
});

it('shows the save button in a bar at the bottom edge of a sheet', async () => {
  await withViewport(async () => {
    await page.viewport(360, 470);
    await renderRow();
    await row.click();
    let sheet = dialog.element();
    let bar = save.element().parentElement!;
    let edges = () => {
      let { left, right, bottom } = bar.getBoundingClientRect();
      return [left, right, bottom].map(Math.round);
    };
    await expect.poll(edges).toEqual([0, 360, 470]);
    sheet.scrollTop = sheet.scrollHeight;
    await expect.poll(edges).toEqual([0, 360, 470]);
  });
});

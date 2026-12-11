import type { ComponentProps } from 'svelte';
import type { AirspaceOperatingPeriod, AirspaceProperties } from '#lib/airspace.js';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
import AirspaceReference from './AirspaceReference.svelte';

const complete: AirspaceProperties = AIRSPACE_BROWSER_FIXTURE.features[0].properties;
const minimal: AirspaceProperties = AIRSPACE_BROWSER_FIXTURE.features[1].properties;

/** Renders the section and returns each row as its label and its values, plus the source line. */
async function rows(
  properties: AirspaceProperties,
  props: Partial<ComponentProps<typeof AirspaceReference>> = {},
) {
  let { container } = await render(AirspaceReference, {
    properties,
    altitudeUnit: 'm',
    qnh: 1008,
    locale: 'en',
    ...props,
  });
  let text = (element: Element) => element.textContent.replace(/\s+/g, ' ').trim();
  return {
    rows: [...container.querySelectorAll('dl > div')].map((row) => [...row.children].map(text)),
    source: text(container.querySelector('p')!),
  };
}

/** Returns an operating period from 07:00 to 16:00, or with other values from `values`. */
function operatingPeriod(
  dayOfWeek: number,
  values: Partial<AirspaceOperatingPeriod> = { startTime: '07:00', endTime: '16:00' },
): AirspaceOperatingPeriod {
  return {
    byNotam: false,
    dayOfWeek,
    publicHolidaysExcluded: false,
    sunrise: false,
    sunset: false,
    ...values,
  };
}

/** Renders the section and returns the lines of the operating hours. */
async function hoursLines(
  hoursOfOperation: AirspaceProperties['hoursOfOperation'],
  properties: Partial<AirspaceProperties> = {},
) {
  let { container } = await render(AirspaceReference, {
    properties: { ...minimal, ...properties, hoursOfOperation },
    altitudeUnit: 'm',
    qnh: 1008,
    locale: 'en',
  });
  let label = [...container.querySelectorAll('dt')].find(
    (element) => element.textContent === 'Operating hours',
  )!;
  return [...label.nextElementSibling!.children].map((line) =>
    line.textContent.replace(/\s+/g, ' ').trim(),
  );
}

describe('AirspaceReference.svelte', () => {
  it('shows every field of a complete airspace', async () => {
    expect(await rows(complete)).toMatchInlineSnapshot(`
      {
        "rows": [
          [
            "Name",
            "Düsseldorf CTR",
          ],
          [
            "Upper limit",
            "5000 ft 1524 m max. FL 120 ≈ 3614 m (QNH 1008)",
          ],
          [
            "Lower limit",
            "GND min. 500 ft AGL 152 m AGL",
          ],
          [
            "Operating hours",
            "Sunday Sunrise–Sunset Public holidays excluded DAYLIGHT HOURS LOCAL TIME",
          ],
          [
            "Activation",
            "On demandBy NOTAMCompliance requested",
          ],
          [
            "Active from",
            "Apr 12, 2026, 8:30 AM",
          ],
          [
            "Active until",
            "Apr 12, 2026, 5:45 PM",
          ],
          [
            "Activity",
            "Hang gliding or paragliding",
          ],
          [
            "Frequency",
            "123.450 MHz TOWER EMERGENCIES ONLY121.500 MHz GUARD",
          ],
          [
            "Transponder",
            "0123 WHEN ACTIVE",
          ],
          [
            "Remarks",
            "ACTIVE DURING GLIDER EVENTS",
          ],
        ],
        "source": "Source: browser-fixture.txt",
      }
    `);
  });

  it('shows only the fields that the source has', async () => {
    expect(await rows(minimal)).toMatchInlineSnapshot(`
      {
        "rows": [
          [
            "Name",
            "Köln RMZ",
          ],
          [
            "Upper limit",
            "UNL",
          ],
          [
            "Lower limit",
            "GND",
          ],
        ],
        "source": "Source: browser-fixture.txt",
      }
    `);
  });

  it('does not show an activity value that means no activity', async () => {
    let { rows: result } = await rows({ ...minimal, activity: 0 });

    expect(result.map(([label]) => label)).not.toContain('Activity');
  });

  it('shows the operating hours of several days', async () => {
    let weekday = {
      startTime: '07:00',
      endTime: '16:00',
      publicHolidaysExcluded: true,
      remarks: 'ACTIVE FOR GLIDING',
    };
    let saturday = { startTime: '08:00', endTime: '12:00', publicHolidaysExcluded: true };

    expect(
      await hoursLines({
        operatingHours: [
          ...[0, 1, 2, 3, 4].map((day) => operatingPeriod(day, weekday)),
          operatingPeriod(5, saturday),
        ],
        remarks: 'LOCAL TIME',
      }),
    ).toMatchInlineSnapshot(`
      [
        "Monday 07:00–16:00",
        "Public holidays excluded",
        "ACTIVE FOR GLIDING",
        "Tuesday 07:00–16:00",
        "Public holidays excluded",
        "ACTIVE FOR GLIDING",
        "Wednesday 07:00–16:00",
        "Public holidays excluded",
        "ACTIVE FOR GLIDING",
        "Thursday 07:00–16:00",
        "Public holidays excluded",
        "ACTIVE FOR GLIDING",
        "Friday 07:00–16:00",
        "Public holidays excluded",
        "ACTIVE FOR GLIDING",
        "Saturday 08:00–12:00",
        "Public holidays excluded",
        "LOCAL TIME",
      ]
    `);
  });

  it('shows the by-NOTAM flag of the airspace only once', async () => {
    let period = { ...complete.hoursOfOperation!.operatingHours[0], byNotam: true };
    let hoursOfOperation = { operatingHours: [period] };

    let withFlag = await rows({ ...minimal, byNotam: true, hoursOfOperation });
    expect(JSON.stringify(withFlag.rows).match(/By NOTAM/g)).toHaveLength(1);
    expect(withFlag.rows.map(([label]) => label)).toContain('Activation');

    let withoutFlag = await rows({ ...minimal, hoursOfOperation });
    expect(JSON.stringify(withoutFlag.rows).match(/By NOTAM/g)).toHaveLength(1);
  });

  it('shows which operating periods are by NOTAM', async () => {
    let hoursOfOperation = {
      operatingHours: [operatingPeriod(4), operatingPeriod(5, { byNotam: true })],
    };

    expect(await hoursLines(hoursOfOperation, { byNotam: true })).toMatchInlineSnapshot(`
      [
        "Friday 07:00–16:00",
        "Saturday",
      ]
    `);
  });

  it('fits a narrow screen', async () => {
    await page.viewport(320, 600);
    await render(AirspaceReference, {
      properties: complete,
      altitudeUnit: 'm',
      qnh: 1013.25,
      locale: 'de',
    });

    expect(document.documentElement.scrollWidth).toBe(320);
  });
});

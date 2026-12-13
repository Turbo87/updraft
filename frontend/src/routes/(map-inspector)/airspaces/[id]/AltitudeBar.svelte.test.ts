import type { ComponentProps } from 'svelte';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';

import '../../../../app.css';

import AltitudeBar from './AltitudeBar.svelte';

const at = (meters: number, stale = false) => ({ meters, stale });

const PROPS: ComponentProps<typeof AltitudeBar> = {
  limits: { lower: at(300), upper: at(800) },
  altitudeAgl: at(1200),
  outlineColor: '#1d4ed8',
  fillColor: '#dc2626',
};

/** Renders the bar and returns its band, its ownship mark, and its ground. */
async function parts(props: Partial<typeof PROPS> = {}) {
  let { container } = await render(AltitudeBar, { ...PROPS, ...props });
  return {
    text: container.textContent.trim(),
    band: container.querySelector('.band'),
    ownship: container.querySelector('.ownship'),
    ground: container.querySelector('.ground'),
  };
}

describe('AltitudeBar.svelte', () => {
  it('shows the ownship below the band', async () => {
    let { band, ownship, ground } = await parts();
    expect(ownship!.getBoundingClientRect().top).toBeGreaterThan(
      band!.getBoundingClientRect().bottom,
    );
    expect(ground).toBeNull();
  });

  it('shows the ground at the lower limit of an airspace from the ground', async () => {
    let { band, ground } = await parts({ limits: { lower: at(-Infinity), upper: at(800) } });
    expect(ground!.getBoundingClientRect().top).toBeCloseTo(
      band!.getBoundingClientRect().bottom,
      0,
    );
  });

  it('shows the ground if it is less than 600 m below the lower limit', async () => {
    expect((await parts({ altitudeAgl: at(299) })).ground).not.toBeNull();
    expect((await parts({ altitudeAgl: at(300) })).ground).toBeNull();
  });

  it('shows the top of an unlimited airspace as open', async () => {
    let { band } = await parts({ limits: { lower: at(300), upper: at(Infinity) } });
    expect(band!.classList).toContain('open-top');
    expect(band!.getBoundingClientRect().height).toBeGreaterThan(0);
  });

  it('marks a stale ownship altitude', async () => {
    let { ownship } = await parts({ limits: { lower: at(300, true), upper: at(800, true) } });
    expect(ownship!.classList).toContain('stale');
  });

  it('marks a stale ground', async () => {
    let { ownship } = await parts({
      limits: { lower: at(-Infinity), upper: at(800) },
      altitudeAgl: at(1200, true),
    });
    expect(ownship!.classList).toContain('stale');
  });

  it('needs no ground for an airspace without a limit above ground level', async () => {
    let { band, ground } = await parts({ altitudeAgl: null });
    expect(band).not.toBeNull();
    expect(ground).toBeNull();
  });

  it.each<Partial<typeof PROPS>>([
    { limits: { lower: null, upper: at(800) } },
    { limits: { lower: at(300), upper: null } },
    { limits: { lower: at(-Infinity), upper: at(800) }, altitudeAgl: null },
  ])('shows a dash if it cannot place %j', async (props) => {
    let { text, band } = await parts(props);
    expect(text).toBe('–');
    expect(band).toBeNull();
  });
});

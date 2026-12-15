import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';

import SpeedSymbols from './SpeedSymbols.svelte';

describe('SpeedSymbols.svelte', () => {
  it('puts the index of each symbol into a subscript', async () => {
    let { container } = await render(SpeedSymbols, { text: 'VS, VRA wie VA, höher als VNE' });

    expect(container.textContent).toBe('VS, VRA wie VA, höher als VNE');
    let indices = [...container.querySelectorAll('sub')].map((element) => element.textContent);
    expect(indices).toEqual(['S', 'RA', 'A', 'NE']);
  });

  it('keeps other words', async () => {
    let { container } = await render(SpeedSymbols, { text: 'Vario, VARIO, NOVA, VAT' });

    expect(container.textContent).toBe('Vario, VARIO, NOVA, VAT');
    expect(container.querySelector('sub')).toBeNull();
  });
});

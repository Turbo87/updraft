import { createRawSnippet } from 'svelte';
import { expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';

import '../app.css';

import { withViewport } from '#lib/viewport.fixture.js';
import SheetHeader from './SheetHeader.svelte';

it('animates only the space below the row', async () => {
  await withViewport(async (root) => {
    // A transition of this length is still active when the test checks for it.
    root.style.setProperty('--duration-base', '60s');
    let { rerender } = await render(SheetHeader, {
      compact: false,
      children: createRawSnippet(() => ({ render: () => '<h1>Title</h1>' })),
      onClose: () => {},
    });
    let transitions = () =>
      document.getAnimations().map((animation) => (animation as CSSTransition).transitionProperty);

    // This also computes the first styles. Without them, a change would start no transition.
    expect(transitions()).toEqual([]);

    await rerender({ back: { label: 'Back', onclick: () => {} } });
    expect(transitions()).toEqual([]);

    await rerender({ compact: true });
    expect(transitions()).toEqual(['padding-bottom']);
  });
});

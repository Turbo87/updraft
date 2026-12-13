import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../app.css';

import ScreenScaffold from './ScreenScaffold.svelte';
import { withViewport } from './viewport.fixture.js';

const children = createRawSnippet(() => ({ render: () => '<p>Screen content</p>' }));
const actions = createRawSnippet(() => ({ render: () => '<button>Save changes</button>' }));

describe('ScreenScaffold.svelte', () => {
  it.each([
    { bottomInset: 0, hasActions: false },
    { bottomInset: 48, hasActions: false },
    { bottomInset: 0, hasActions: true },
    { bottomInset: 48, hasActions: true },
  ])(
    'reserves bottom safe area with $bottomInset px and actions=$hasActions',
    ({ bottomInset, hasActions }) => {
      render(ScreenScaffold, {
        ...(hasActions && { actions }),
        backHref: '/settings',
        backLabel: 'Back to settings',
        children: createRawSnippet(() => ({
          render: () => '<div style="height: 600px">Scrollable content</div>',
        })),
        title: 'Settings',
      });

      let main = page.getByRole('main').element();
      let scaffold = main.parentElement!;
      scaffold.style.height = '300px';
      scaffold.style.setProperty('--safe-area-bottom', `${bottomInset}px`);
      main.scrollTop = main.scrollHeight;

      let content = page.getByText('Scrollable content').element();
      expect(main.scrollTop).toBeGreaterThan(0);
      expect(main.getBoundingClientRect().bottom - content.getBoundingClientRect().bottom).toBe(
        24 + (hasActions ? 0 : bottomInset),
      );
      if (hasActions) {
        expect(getComputedStyle(page.getByRole('contentinfo').element()).paddingBottom).toBe(
          `${12 + bottomInset}px`,
        );
      }
    },
  );

  it('scrolls the actions with the content above an open keyboard in landscape', async () => {
    await withViewport(async () => {
      await page.viewport(800, 150);
      render(ScreenScaffold, {
        actions,
        backHref: '/settings',
        backLabel: 'Back to settings',
        children: createRawSnippet(() => ({
          render: () =>
            '<div><div style="height: 300px"></div><input aria-label="Port" style="height: 48px" /></div>',
        })),
        title: 'Settings',
      });
      let scaffold = page.getByRole('main').element().parentElement!;
      scaffold.style.height = '150px';

      let field = page.getByRole('textbox', { name: 'Port' }).element();
      field.scrollIntoView({ block: 'nearest' });
      expect(field.getBoundingClientRect().bottom).toBeLessThanOrEqual(150);
      let { left, top, bottom } = field.getBoundingClientRect();
      for (let y of [top + 2, bottom - 2]) {
        expect(document.elementFromPoint(left + 20, y)).toBe(field);
      }

      let save = page.getByRole('button', { name: 'Save changes' }).element();
      save.scrollIntoView({ block: 'nearest' });
      expect(save.getBoundingClientRect().bottom).toBeLessThanOrEqual(150);
    });
  });

  it('renders a link return control and a scrolling content region', async () => {
    render(ScreenScaffold, {
      backHref: '/settings',
      backLabel: 'Back to settings',
      children,
      title: 'Units',
    });

    let back = page.getByRole('link', { name: 'Back to settings' });
    let content = page.getByRole('main');

    await expect.element(back).toHaveAttribute('href', '/settings');
    await expect.element(page.getByRole('heading', { level: 1, name: 'Units' })).toBeVisible();
    await expect.element(content).toHaveAttribute('tabindex', '0');
    expect(getComputedStyle(back.element()).height).toBe('56px');
    expect(getComputedStyle(content.element()).overflowY).toBe('auto');
  });

  it('renders a callback return control', async () => {
    let onBack = vi.fn();
    render(ScreenScaffold, {
      backLabel: 'Back',
      children,
      onBack,
      title: 'Traffic details',
    });

    let back = page.getByRole('button', { name: 'Back' });
    await back.click();

    expect(onBack).toHaveBeenCalledOnce();
    await expect.element(back).toHaveAttribute('type', 'button');
  });

  it('truncates a long title without horizontal overflow', () => {
    render(ScreenScaffold, {
      backLabel: 'Back',
      children,
      onBack: () => {},
      title: 'LF-R196A1 TEST GAP (NOTAM) '.repeat(10),
    });

    let scaffold = page.getByRole('heading', { level: 1 }).element().closest('.screen-scaffold');
    expect(scaffold).not.toBeNull();
    expect(scaffold!.scrollWidth).toBe(scaffold!.clientWidth);
  });

  it('renders an optional fixed action bar outside the scrolling region', async () => {
    render(ScreenScaffold, {
      actions,
      backHref: '/settings',
      backLabel: 'Back to settings',
      children,
      title: 'Units',
    });

    let content = page.getByRole('main').element();
    let actionBar = page.getByRole('contentinfo').element();

    await expect.element(page.getByRole('button', { name: 'Save changes' })).toBeVisible();
    expect(actionBar.parentElement).toBe(content.parentElement);
    expect(content.contains(actionBar)).toBe(false);
  });
});

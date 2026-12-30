import { createRawSnippet } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../app.css';

import { withViewport } from '#lib/viewport.fixture.js';
import MapSheet from './MapSheet.svelte';

const props = {
  label: 'Nearby',
  header: createRawSnippet(() => ({ render: () => '<h2 style="margin: 0">Header</h2>' })),
  children: createRawSnippet(() => ({
    render: () =>
      `<div>${Array.from({ length: 40 }, (_, row) => `<p>Row ${row + 1}</p>`).join('')}</div>`,
  })),
  actions: createRawSnippet(() => ({ render: () => '<button type="button">Act</button>' })),
};

/**
 * Renders the sheet on a 400×800 screen with a 20-pixel top safe area.
 *
 * The sheet has no height transition, so each size change shows in the next
 * layout. A transition needs animation frames, and the browser can skip them
 * for a second or more when the CPU is busy.
 */
async function renderSheet(
  run: (
    onCoveredArea: ReturnType<typeof vi.fn>,
    rendered: Awaited<ReturnType<typeof render<typeof MapSheet>>>,
  ) => Promise<void>,
  extraProps: { scrollTop?: number } = {},
) {
  await withViewport(async (root) => {
    await page.viewport(400, 800);
    root.style.setProperty('--safe-area-top', '20px');
    root.style.setProperty('--duration-base', '0s');
    let onCoveredArea = vi.fn();
    let rendered = await render(MapSheet, {
      ...props,
      ...extraProps,
      size: 'half',
      onCoveredArea,
    });
    await run(onCoveredArea, rendered);
  });
}

/**
 * Waits until the size observers of the sheet have the current layout.
 *
 * The browser calls size observers in the order of their creation, so the
 * observers of the sheet run before this one.
 */
function measured(): Promise<void> {
  return new Promise((resolve) => {
    let observer = new ResizeObserver(() => {
      observer.disconnect();
      resolve();
    });
    observer.observe(document.body);
  });
}

/** Waits until size observers and scroll events had time to run several times. */
function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 200));
}

/** Returns the CSS properties that change in a transition at this moment. */
function activeTransitions(): string[] {
  return document
    .getAnimations()
    .flatMap((animation) =>
      animation instanceof CSSTransition ? [animation.transitionProperty] : [],
    );
}

function sheetHeight(): number {
  return page.getByRole('region', { name: 'Nearby' }).element().getBoundingClientRect().height;
}

function list(): HTMLElement {
  return page.getByText('Row 1', { exact: true }).element().parentElement!.parentElement!;
}

function listHeight(): number {
  return list().getBoundingClientRect().height;
}

/** Dispatches a one-finger touch event at `y` and returns it. */
function touch(type: string, target: Element, y: number): TouchEvent {
  let point = new Touch({ identifier: 1, target, clientX: 200, clientY: y });
  let event = new TouchEvent(type, {
    touches: type === 'touchend' ? [] : [point],
    changedTouches: [point],
    bubbles: true,
    cancelable: true,
  });
  target.dispatchEvent(event);
  return event;
}

/** Drags one finger from `from` to `to` and returns the last move event. */
function touchDrag(target: Element, from: number, to: number): TouchEvent {
  touch('touchstart', target, from);
  touch('touchmove', target, from + Math.sign(to - from) * 10);
  let move = touch('touchmove', target, to);
  touch('touchend', target, to);
  return move;
}

function mouse(type: string, target: EventTarget, y: number) {
  target.dispatchEvent(
    new PointerEvent(type, { pointerType: 'mouse', button: 0, clientY: y, bubbles: true }),
  );
}

function wheel(target: Element, deltaY: number): WheelEvent {
  let event = new WheelEvent('wheel', { deltaY, bubbles: true, cancelable: true });
  target.dispatchEvent(event);
  return event;
}

describe('MapSheet.svelte', () => {
  it('opens at half of the screen and reports the covered map height', async () => {
    await renderSheet(async (onCoveredArea) => {
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 440, left: 0 }]);
      await expect.poll(sheetHeight).toBe(440);
    });
  });

  it('cycles the size with the grabber', async () => {
    await renderSheet(async (onCoveredArea) => {
      let grabber = page.getByRole('button', { name: 'Resize panel' });

      // Full stops 24 pixels below the top safe area.
      await grabber.click();
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 756, left: 0 }]);
      await expect.poll(sheetHeight).toBe(756);

      // Peek shows the header and the actions but no list.
      await grabber.click();
      let peek = onCoveredArea.mock.lastCall![0].bottom;
      await expect.poll(sheetHeight).toBe(peek);
      expect(listHeight()).toBe(0);

      await grabber.click();
      await expect.poll(sheetHeight).toBe(440);
    });
  });

  it('resizes with a touch drag on the list below full height', async () => {
    await renderSheet(async (onCoveredArea) => {
      await expect.poll(sheetHeight).toBe(440);

      let move = touchDrag(page.getByText('Row 2', { exact: true }).element(), 600, 400);
      expect(move.defaultPrevented).toBe(true);
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 756, left: 0 }]);
    });
  });

  it('scrolls the list at full height and collapses from the top of the list', async () => {
    await renderSheet(async (onCoveredArea, { rerender }) => {
      await rerender({ size: 'full' });
      await expect.poll(sheetHeight).toBe(756);
      let row = page.getByText('Row 2', { exact: true }).element();

      expect(touchDrag(row, 600, 400).defaultPrevented).toBe(false);

      list().scrollTop = 100;
      expect(touchDrag(row, 400, 600).defaultPrevented).toBe(false);

      list().scrollTop = 0;
      expect(touchDrag(row, 300, 700).defaultPrevented).toBe(true);
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 440, left: 0 }]);
    });
  });

  it('resizes with a mouse drag and ignores the click that ends it', async () => {
    let onclick = vi.fn();
    await renderSheet(async (onCoveredArea, { rerender }) => {
      await rerender({
        actions: createRawSnippet(() => ({
          render: () => '<button type="button">Act</button>',
          setup: (button) => {
            button.addEventListener('click', onclick);
          },
        })),
      });
      let button = page.getByRole('button', { name: 'Act' }).element();

      mouse('pointerdown', button, 700);
      mouse('pointermove', window, 690);
      mouse('pointermove', window, 500);
      mouse('pointerup', window, 500);
      button.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 756, left: 0 }]);
      expect(onclick).not.toHaveBeenCalled();

      await page.getByRole('button', { name: 'Act' }).click();
      expect(onclick).toHaveBeenCalledOnce();
    });
  });

  it('changes the size with the mouse wheel before the list scrolls', async () => {
    await renderSheet(async (onCoveredArea) => {
      await expect.poll(sheetHeight).toBe(440);
      let row = page.getByText('Row 2', { exact: true }).element();

      expect(wheel(row, 100).defaultPrevented).toBe(true);
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 756, left: 0 }]);

      list().scrollTop = 100;
      expect(wheel(row, -100).defaultPrevented).toBe(false);

      list().scrollTop = 0;
      expect(wheel(row, -100).defaultPrevented).toBe(true);
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 440, left: 0 }]);
    });
  });

  it('is centered with a limited width on a tablet in portrait', async () => {
    await withViewport(async (root) => {
      await page.viewport(800, 1280);
      root.style.setProperty('--duration-base', '0s');
      let onCoveredArea = vi.fn();
      await render(MapSheet, { ...props, size: 'half', onCoveredArea });

      await expect.poll(sheetHeight).toBe(704);
      let bounds = page.getByRole('region', { name: 'Nearby' }).element().getBoundingClientRect();
      expect([bounds.left, bounds.top, bounds.width]).toEqual([128, 576, 544]);
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 704, left: 0 }]);
    });
  });

  it('shows a full-height side panel in landscape', async () => {
    await withViewport(async (root) => {
      await page.viewport(800, 400);
      root.style.setProperty('--safe-area-left', '30px');
      let onCoveredArea = vi.fn();
      await render(MapSheet, { ...props, size: 'peek', onCoveredArea });
      let sheet = page.getByRole('region', { name: 'Nearby' });

      // The panel is 46 % of the screen wide and 8 pixels from the screen edges.
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 0, left: 406 }]);
      let bounds = sheet.element().getBoundingClientRect();
      expect([bounds.left, bounds.top, bounds.width, bounds.height]).toEqual([38, 8, 368, 384]);
      // The header keeps the space that the grabber takes in portrait.
      expect(page.getByText('Header').element().getBoundingClientRect().top).toBe(16);
      await expect
        .element(page.getByRole('button', { name: 'Resize panel' }))
        .not.toBeInTheDocument();

      let row = page.getByText('Row 2', { exact: true }).element();
      expect(touchDrag(row, 300, 100).defaultPrevented).toBe(false);
      expect(wheel(row, 100).defaultPrevented).toBe(false);
    });
  });

  it('makes the header compact while the scrolled list is at full size', async () => {
    await renderSheet(async (_onCoveredArea, { rerender }) => {
      await rerender({
        size: 'full',
        header: createRawSnippet((state: () => { compact: boolean }) => ({
          render: () => '<h2></h2>',
          setup: (heading) => {
            $effect(() => {
              heading.textContent = state().compact ? 'Compact header' : 'Header';
            });
          },
        })),
      });
      await expect.poll(sheetHeight).toBe(756);

      list().scrollTop = 100;
      await expect.element(page.getByText('Compact header')).toBeInTheDocument();

      // Leaving full size scrolls the list back to its top.
      await rerender({ size: 'half' });
      await expect.element(page.getByText('Header', { exact: true })).toBeInTheDocument();
      expect(list().scrollTop).toBe(0);
    });
  });

  it.each([
    { name: 'with a size', size: 'half' as const },
    { name: 'without a size', size: undefined },
  ])('keeps the header compact at the end of a short list $name', async ({ size }) => {
    let compactChanges: boolean[] = [];
    await withViewport(async () => {
      await page.viewport(800, 400);
      await render(MapSheet, {
        ...props,
        header: createRawSnippet((state: () => { compact: boolean }) => ({
          render: () => '<div style="height: 88px"></div>',
          setup: (element) => {
            $effect(() => {
              let { compact } = state();
              compactChanges.push(compact);
              (element as HTMLElement).style.height = compact ? '48px' : '88px';
            });
          },
        })),
        // The list is 287 pixels high. It overflows by less than the 40 pixels that the header loses.
        children: createRawSnippet(() => ({
          render: () => '<div style="height: 310px">Content</div>',
        })),
        actions: undefined,
        size,
        onCoveredArea: () => {},
      });
      let content = page.getByText('Content').element();
      let list = content.parentElement!;
      await expect.poll(() => list.scrollHeight - list.clientHeight).toBe(23);

      await measured();
      list.scrollTop = list.scrollHeight;
      // The scroll event waits for an animation frame, which can take longer than `settle()`.
      await expect.poll(() => compactChanges).toEqual([false, true]);
      await settle();
      expect(compactChanges).toEqual([false, true]);
      expect(list.scrollTop).toBe(23);
      // The space above the header collapses too.
      await expect.poll(() => list.previousElementSibling!.clientHeight).toBe(48);
      expect(sheetHeight()).toBe(384);
    });
  });

  it('starts a new sheet at the given scroll position', async () => {
    let header = createRawSnippet((state: () => { compact: boolean }) => ({
      render: () => `<h2>${state().compact ? 'Compact header' : 'Header'}</h2>`,
    }));
    await withViewport(async () => {
      for (let [width, height] of [
        [400, 800],
        [800, 400],
      ]) {
        await page.viewport(width, height);
        let { unmount } = await render(MapSheet, {
          ...props,
          header,
          size: 'full',
          scrollTop: 100,
          onCoveredArea: () => {},
        });
        await expect.poll(() => list().scrollTop).toBe(100);
        await expect.element(page.getByText('Compact header')).toBeInTheDocument();
        await unmount();
      }
    });
  });

  it('keeps the scroll position when the browser reports a scroll after the sheet closed', async () => {
    let scrollTop = 0;
    await withViewport(async () => {
      await page.viewport(400, 800);
      let { unmount } = await render(MapSheet, {
        ...props,
        size: 'full',
        onCoveredArea: () => {},
        get scrollTop() {
          return scrollTop;
        },
        set scrollTop(value) {
          scrollTop = value;
        },
      });
      await settle();
      let element = list();
      element.scrollTop = 100;
      await expect.poll(() => scrollTop).toBe(100);

      await unmount();
      element.dispatchEvent(new Event('scroll'));
      expect(scrollTop).toBe(100);
    });
  });

  it('starts a new sheet at the end of its list with a compact header', async () => {
    let header = createRawSnippet((state: () => { compact: boolean }) => ({
      render: () => '<div></div>',
      setup: (element) => {
        $effect(() => {
          (element as HTMLElement).style.height = state().compact ? '48px' : '88px';
        });
      },
    }));
    await withViewport(async (root) => {
      await page.viewport(400, 800);
      root.style.setProperty('--duration-base', '0s');
      let sheetProps = { ...props, header, size: 'full' as const, onCoveredArea: () => {} };
      let first = await render(MapSheet, sheetProps);
      await measured();
      let topHeight = () => list().previousElementSibling!.getBoundingClientRect().height;
      let expandedHeaderHeight = topHeight();
      list().scrollTop = list().scrollHeight;
      await expect.poll(topHeight).toBe(expandedHeaderHeight - 40);
      let end = list().scrollTop;
      await first.unmount();

      await render(MapSheet, { ...sheetProps, scrollTop: end, expandedHeaderHeight });
      await expect.poll(topHeight).toBe(expandedHeaderHeight - 40);
      await settle();
      expect(list().scrollTop).toBe(end);
    });
  });

  it('starts with a compact header without an animation in landscape', async () => {
    await withViewport(async (root) => {
      await page.viewport(800, 400);
      // A transition of this length is still active when the test checks for it.
      root.style.setProperty('--duration-base', '60s');
      await render(MapSheet, {
        ...props,
        size: 'half',
        scrollTop: 100,
        onCoveredArea: () => {},
      });
      let padding = () => getComputedStyle(list().previousElementSibling!).paddingTop;
      await expect.poll(padding).toBe('0px');
      await settle();
      expect(activeTransitions()).toEqual([]);

      // The header still animates when the user scrolls. The browser sends its own event only with
      // the next animation frame, which it can skip for a second or more when the CPU is busy.
      list().scrollTop = 0;
      list().dispatchEvent(new Event('scroll'));
      await expect.poll(activeTransitions).toEqual(['padding-top']);
    });
  });

  it('starts a new sheet below full size at the top', async () => {
    await renderSheet(
      async () => {
        await expect.poll(sheetHeight).toBe(440);
        await page.getByRole('button', { name: 'Resize panel' }).click();
        await expect.poll(sheetHeight).toBe(756);
        expect(list().scrollTop).toBe(0);
      },
      { scrollTop: 100 },
    );
  });

  it('grows to full size to keep a list that a script scrolled', async () => {
    await renderSheet(async (_onCoveredArea, { component }) => {
      await expect.poll(sheetHeight).toBe(440);
      component.keepScrollPosition();
      await settle();
      expect(sheetHeight()).toBe(440);

      let scroller = component.scroller()!;
      scroller.scrollTop = 100;
      await settle();
      expect([sheetHeight(), scroller.scrollTop]).toEqual([440, 100]);
      component.keepScrollPosition();
      await expect.poll(sheetHeight).toBe(756);
      await settle();
      expect(scroller.scrollTop).toBe(100);
    });
  });

  it('keeps its size when a script scrolls the list of a side panel', async () => {
    await withViewport(async () => {
      let size = 'half';
      await page.viewport(800, 400);
      let { component } = await render(MapSheet, {
        ...props,
        onCoveredArea: () => {},
        get size() {
          return size as 'half';
        },
        set size(value) {
          size = value;
        },
      });
      await expect.poll(sheetHeight).toBe(384);
      component.scroller()!.scrollTop = 100;
      component.keepScrollPosition();
      expect(size).toBe('half');
    });
  });

  it('keeps a focused field in view when the on-screen keyboard makes the screen lower', async () => {
    let children = createRawSnippet(() => ({
      render: () => '<div><p>Row 1</p><div style="height: 500px"></div><input></div>',
    }));
    await renderSheet(async (_onCoveredArea, { rerender }) => {
      await rerender({ children, size: 'full' });
      await expect.poll(sheetHeight).toBe(756);
      let field = page.getByRole('textbox').element() as HTMLInputElement;
      field.focus();
      await page.viewport(400, 500);
      await expect.poll(sheetHeight).toBe(456);
      let bottom = (element: Element) => Math.round(element.getBoundingClientRect().bottom);
      await expect.poll(() => bottom(field)).toBeLessThanOrEqual(bottom(list()));
      expect(list().scrollTop).toBeGreaterThan(0);

      // The pilot can still scroll away from the field, also when this changes the height of the header.
      list().scrollTop = 0;
      await settle();
      expect(list().scrollTop).toBe(0);
    });
  });

  it('keeps the header above the bottom safe area without an action bar', async () => {
    await withViewport(async (root) => {
      await page.viewport(400, 800);
      root.style.setProperty('--safe-area-bottom', '30px');
      root.style.setProperty('--duration-base', '0s');
      await render(MapSheet, {
        ...props,
        actions: undefined,
        size: 'peek',
        onCoveredArea: () => {},
      });
      let header = page.getByText('Header').element();
      await expect.poll(() => header.getBoundingClientRect().bottom).toBe(770);
    });
  });

  it('follows a size change from the parent', async () => {
    await renderSheet(async (onCoveredArea, { rerender }) => {
      await expect.poll(sheetHeight).toBe(440);

      await rerender({ size: 'full' });
      await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 756, left: 0 }]);
      await expect.poll(sheetHeight).toBe(756);
    });
  });

  describe('without a size', () => {
    /** Renders a sheet whose list content has the given height, in CSS pixels. */
    async function renderContentSheet(
      [width, height]: [number, number],
      contentHeight: number,
      run: (
        onCoveredArea: ReturnType<typeof vi.fn>,
        rerender: (contentHeight: number) => Promise<void>,
      ) => Promise<void>,
    ) {
      let children = (contentHeight: number) =>
        createRawSnippet(() => ({
          render: () => `<div style="height: ${contentHeight}px">Content</div>`,
        }));
      await withViewport(async (root) => {
        await page.viewport(width, height);
        root.style.setProperty('--safe-area-top', '20px');
        root.style.setProperty('--safe-area-bottom', '10px');
        let onCoveredArea = vi.fn();
        let { rerender } = await render(MapSheet, {
          label: props.label,
          header: createRawSnippet(() => ({ render: () => '<div style="height: 49px"></div>' })),
          children: children(contentHeight),
          onCoveredArea,
        });
        await run(onCoveredArea, (contentHeight) =>
          rerender({ children: children(contentHeight) }),
        );
      });
    }

    function bounds(): number[] {
      let sheet = page.getByRole('region', { name: 'Nearby' }).element();
      let { left, top, width, height } = sheet.getBoundingClientRect();
      return [left, top, width, height];
    }

    it('is as high as its content at the bottom in portrait', async () => {
      await renderContentSheet([400, 800], 200, async (onCoveredArea, rerender) => {
        // 8 pixels above the header, the header with its line, the content, and the safe area.
        await expect.poll(bounds).toEqual([0, 532, 400, 268]);
        await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 268, left: 0 }]);
        await expect
          .element(page.getByRole('button', { name: 'Resize panel' }))
          .not.toBeInTheDocument();

        await rerender(300);
        await expect.poll(bounds).toEqual([0, 432, 400, 368]);
        await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 368, left: 0 }]);
      });
    });

    it('stops below the top safe area and scrolls the rest of its content', async () => {
      await renderContentSheet([400, 800], 1000, async (onCoveredArea) => {
        await expect.poll(bounds).toEqual([0, 44, 400, 756]);
        await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 756, left: 0 }]);

        let list = page.getByText('Content').element().parentElement!;
        list.scrollTop = 5000;
        expect(list.scrollTop).toBe(1000 - list.clientHeight);
      });
    });

    it.each([
      ['portrait', [400, 800]],
      ['landscape', [800, 400]],
    ] as [string, [number, number]][])(
      'shows the line below the header only when the content scrolls in %s',
      async (_name, viewport) => {
        await renderContentSheet(viewport, 200, async (_onCoveredArea, rerender) => {
          let top = page.getByText('Content').element().parentElement!.previousElementSibling!;
          let lineColor = () => getComputedStyle(top).borderBottomColor;
          await expect.poll(lineColor).toBe('rgba(0, 0, 0, 0)');
          await rerender(1000);
          await expect.poll(lineColor).not.toBe('rgba(0, 0, 0, 0)');
          await rerender(200);
          await expect.poll(lineColor).toBe('rgba(0, 0, 0, 0)');
        });
      },
    );

    it('does not resize with a drag or the mouse wheel', async () => {
      await renderContentSheet([400, 800], 200, async () => {
        await expect.poll(bounds).toEqual([0, 532, 400, 268]);
        let content = page.getByText('Content').element();

        expect(touchDrag(content, 700, 500).defaultPrevented).toBe(false);
        expect(wheel(content, 100).defaultPrevented).toBe(false);
        expect(bounds()).toEqual([0, 532, 400, 268]);
      });
    });

    it('is a panel on the left of a low screen in landscape', async () => {
      await renderContentSheet([800, 400], 200, async (onCoveredArea, rerender) => {
        // The panel is 8 pixels above the bottom safe area, and has 8 pixels above its header.
        await expect.poll(bounds).toEqual([8, 124, 368, 258]);
        await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 0, left: 376 }]);

        await rerender(1000);
        await expect.poll(bounds).toEqual([8, 28, 368, 354]);
      });
    });

    it('reports only the area of the panel while it opens', async () => {
      await renderContentSheet([800, 400], 200, async (onCoveredArea) => {
        await settle();
        for (let [area] of onCoveredArea.mock.calls) expect(area).toEqual({ bottom: 0, left: 376 });
      });
    });

    it('stays at the bottom center of a high screen in landscape', async () => {
      await renderContentSheet([1280, 800], 200, async (onCoveredArea) => {
        await expect.poll(bounds).toEqual([368, 532, 544, 268]);
        await expect.poll(() => onCoveredArea.mock.lastCall).toEqual([{ bottom: 268, left: 0 }]);
      });
    });
  });
});

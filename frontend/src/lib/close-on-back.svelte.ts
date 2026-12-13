import type { BeforeNavigate } from '$app/navigation';

/** The close functions of the open layers. The topmost layer is the last one. */
const openLayers: (() => void)[] = [];

/**
 * Makes the system Back call `close` while `isOpen` returns `true`.
 *
 * A layer is a dialog, or a screen inside a page that has no route of its own.
 * Back calls only the function of the layer that opened last, and the page
 * stays. It also stays when `close` leaves the layer open.
 *
 * Call this function while a component initializes.
 */
export function closeOnBack(isOpen: () => boolean, close: () => void) {
  // The derived value keeps the order of the layers when `isOpen` runs again with the same result.
  let open = $derived(isOpen());
  $effect(() => {
    if (!open) return;
    openLayers.push(close);
    return () => {
      openLayers.splice(openLayers.indexOf(close), 1);
    };
  });
}

/**
 * Stops a Back navigation while a layer is open, and closes the topmost layer.
 *
 * Only the root layout passes this function to `beforeNavigate()`. SvelteKit
 * calls every registered callback, so a second one could close two layers with
 * one Back.
 */
export function closeTopmostLayer(navigation: BeforeNavigate) {
  let close = openLayers.at(-1);
  if (navigation.type !== 'popstate' || !close) return;
  navigation.cancel();
  close();
}

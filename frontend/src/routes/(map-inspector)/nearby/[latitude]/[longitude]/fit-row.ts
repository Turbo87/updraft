/**
 * The most passes that scale the large values. Each pass corrects the error of
 * the previous pass, which comes from the unscaled gaps and pixel rounding.
 */
const MAX_SCALE_PASSES = 5;

/**
 * Fits the inspector header row into its width without horizontal scrolling.
 *
 * The row first hides its `.secondary` column. If the row still does not fit,
 * the `.primary` values scale down with the `--fit-zoom` property.
 *
 * The `data-fitting` attribute turns off the transitions of the row during a
 * fit. Otherwise a changed zoom would start a transition, the measurement would
 * read the old size, and each `transitionend` would start a new fit.
 *
 * The state is in data attributes instead of classes, because Svelte replaces
 * all classes of the row when its `class` attribute changes.
 */
export function fitRow(row: HTMLElement) {
  function fits() {
    return row.scrollWidth <= row.clientWidth;
  }

  function fit() {
    row.dataset.fitting = '';
    delete row.dataset.withoutSecondary;
    row.style.removeProperty('--fit-zoom');
    if (row.clientWidth && !fits()) {
      row.dataset.withoutSecondary = '';
      let zoom = 1;
      for (let pass = 0; pass < MAX_SCALE_PASSES && !fits(); pass++) {
        zoom = Math.floor((zoom * row.clientWidth * 1000) / row.scrollWidth) / 1000;
        row.style.setProperty('--fit-zoom', String(zoom));
      }
    }
    // Applies the new style before the transitions return, so that they do not
    // animate the change.
    void row.offsetWidth;
    delete row.dataset.fitting;
  }

  // A fit changes only the row height. A fit in the next frame keeps that
  // change out of the resize notification, which would otherwise report a loop.
  let frame = 0;
  let width = row.clientWidth;
  let resize = new ResizeObserver(() => {
    if (row.clientWidth === width) return;
    width = row.clientWidth;
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(fit);
  });
  resize.observe(row);
  let content = new MutationObserver(fit);
  content.observe(row, { childList: true, characterData: true, subtree: true });
  // The compact header animates the font size of the values.
  row.addEventListener('transitionend', fit);
  document.fonts.addEventListener('loadingdone', fit);
  fit();

  return () => {
    cancelAnimationFrame(frame);
    resize.disconnect();
    content.disconnect();
    row.removeEventListener('transitionend', fit);
    document.fonts.removeEventListener('loadingdone', fit);
  };
}

/**
 * Moves the focus to the next text field after Enter. On the last text field, Enter keeps its effect,
 * so that it submits a form. Use this function as the `keydown` handler of an element around the fields.
 */
export function focusNextField(event: KeyboardEvent): void {
  if (event.key !== 'Enter' || !(event.currentTarget instanceof HTMLElement)) return;
  let fields = [...event.currentTarget.querySelectorAll<HTMLInputElement>('input[type=text]')];
  let index = fields.findIndex((field) => field === event.target);
  let next = index < 0 ? undefined : fields[index + 1];
  if (!next) return;
  event.preventDefault();
  next.focus();
}

/** Selects the text of a field, so that the first key replaces it. Use this function on focus. */
export function selectText(event: FocusEvent & { currentTarget: HTMLInputElement }): void {
  event.currentTarget.select();
}

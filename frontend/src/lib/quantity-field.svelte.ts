import type { Quantity } from './quantity.js';

import { formatDisplayQuantity, parseQuantity } from './quantity.js';

/** The text of a field for one number in a display unit. */
export class QuantityField {
  #filled = $state.raw<{ value: number; text: string } | null>(null);
  text = $state('');

  constructor(readonly quantity: Quantity) {}

  /** The value in SI units or liters, or `null` if the text is not a number. */
  get value(): number | null {
    // The text is rounded. An unchanged text keeps the exact value.
    if (this.#filled?.text === this.text) return this.#filled.value;
    return parseQuantity(this.text, this.quantity);
  }

  /** Whether the field has a text that does not stand for the stored value. */
  differsFrom(stored: number | null | undefined): boolean {
    return this.text.trim() !== '' && (this.value === null || this.value !== stored);
  }

  fill(value: number | null | undefined): void {
    this.#filled =
      value == null ? null : { value, text: formatDisplayQuantity(value, this.quantity) };
    this.text = this.#filled?.text ?? '';
  }
}

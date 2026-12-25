import type { HTMLInputAttributes } from 'svelte/elements';
import type { EnteredValues } from '#lib/protocol/generated/EnteredValues.js';
import type { ReceivedValues } from '#lib/protocol/generated/ReceivedValues.js';
import type { ReceivedValueSource } from '#lib/protocol/generated/ReceivedValueSource.js';

import { m } from '#lib/paraglide/messages.js';
import { MAX_COMPETITION_ID_LENGTH, MAX_NAME_LENGTH } from '#lib/text-limits.js';

export type FieldKey = keyof EnteredValues;

/** The origin of a value that the pilot did not enter. The core does not know the WeGlide data. */
export type ValueSource = ReceivedValueSource | 'weglide';
type SourcedValue = { text: string; source: ValueSource };
/** The received values from the core, and the pilot from WeGlide if the core has none. */
export type SourcedValues = { [Key in keyof ReceivedValues]: SourcedValue };

type Field = {
  key: FieldKey;
  label: () => string;
  attributes: Pick<HTMLInputAttributes, 'autocapitalize' | 'inputmode' | 'maxlength'>;
};

/** The fields of the form in their order. */
export const FIELDS: Field[] = [
  {
    key: 'competitionId',
    label: m.competition_id_label,
    attributes: { maxlength: MAX_COMPETITION_ID_LENGTH, autocapitalize: 'characters' },
  },
  {
    key: 'pilot',
    label: m.pilot_heading,
    attributes: { maxlength: MAX_NAME_LENGTH, autocapitalize: 'words' },
  },
  {
    key: 'registration',
    label: m.registration_label,
    attributes: { maxlength: MAX_NAME_LENGTH, autocapitalize: 'characters' },
  },
  {
    key: 'aircraftModel',
    label: m.aircraft_title,
    attributes: { maxlength: MAX_NAME_LENGTH, autocapitalize: 'words' },
  },
  {
    key: 'frequency',
    label: m.frequency_label,
    attributes: { maxlength: 7, inputmode: 'decimal' },
  },
  {
    key: 'note',
    label: m.note_label,
    attributes: { maxlength: 120, autocapitalize: 'sentences' },
  },
];

/** Returns the received value of a field, or `undefined` without one. A note has none. */
export function receivedValue(key: FieldKey, received: SourcedValues): SourcedValue | undefined {
  return key === 'note' ? undefined : received[key];
}

/** Returns whether the pilot sees another value than the received one. */
export function isChanged(key: FieldKey, text: string, received: SourcedValues): boolean {
  let normalize = (text = '') => (key === 'frequency' && formatFrequency(text)) || text.trim();
  return normalize(text) !== normalize(receivedValue(key, received)?.text);
}

/**
 * Formats a frequency in MHz with three decimal places. The text can have a decimal comma. Returns
 * `null` for a text that is not a frequency in the aeronautical band.
 */
export function formatFrequency(text: string): string | null {
  let megahertz = Number(text.replace(',', '.'));
  return megahertz >= 118 && megahertz < 136.9995 ? megahertz.toFixed(3) : null;
}

import { getLocale } from './paraglide/runtime.js';

function format(value: number, unit: string) {
  return new Intl.NumberFormat(getLocale(), {
    style: 'unit',
    unit,
    maximumFractionDigits: 1,
  })
    .format(value)
    .replaceAll(' ', '\u00a0');
}

export function formatDataSize(bytes: number) {
  return format(bytes / 1_000_000, 'megabyte');
}

/** Uses smaller decimal units for recordings that would round to zero megabytes. */
export function formatRecordingSize(bytes: number) {
  if (bytes < 1000) return format(bytes, 'byte');
  if (bytes < 50_000) return format(bytes / 1000, 'kilobyte');
  return formatDataSize(bytes);
}

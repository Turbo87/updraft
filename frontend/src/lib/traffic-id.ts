/** Formats the ID of a traffic target for the UI, such as `RANDOM ABC123` for `random:ABC123`. */
export function formatTrafficId(id: string): string {
  let separator = id.indexOf(':');
  return separator === -1
    ? id
    : `${id.slice(0, separator).toUpperCase()} ${id.slice(separator + 1)}`;
}

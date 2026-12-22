/** The state of the internal GPS. `reason` is a technical text in English for the developers. */
export type InternalGpsStatus =
  | { status: 'running' }
  | { status: 'permissionDenied' }
  | { status: 'locationOff' }
  | { status: 'unavailable'; reason: string };

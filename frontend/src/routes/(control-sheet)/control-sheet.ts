import { createContext } from 'svelte';

/** Connects the `MapSheet` of a control sheet page to the layout of the route group. */
export type ControlSheet = {
  /** Receives the screen area that the sheet covers, in CSS pixels from the bottom and the left edge. */
  readonly setCoveredArea: (area: { bottom: number; left: number }) => void;
};

export const [getControlSheet, setControlSheet] = createContext<ControlSheet>();

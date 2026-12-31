// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
declare global {
  /* eslint-disable prefer-let/prefer-let -- Vite replaces these immutable build constants. */
  const __BUILD_COMMIT_SHA__: string | undefined;
  const __BUILD_TIMESTAMP__: string;
  /* eslint-enable prefer-let/prefer-let */

  namespace App {
    // interface Error {}
    // interface Locals {}
    // interface PageData {}
    interface PageState {
      /** A shallow map entry lets Android Back close the microphone panel. */
      audioPanel?: boolean;
      /**
       * Tells whether the history entry before this one is the Flight View or
       * the map inspector. Only the Main Menu, the control sheets, the task
       * editor, the weather view, the results of the map inspector, and the area details from the task panel
       * set it. For the results and the area details, it is always the Flight View.
       */
      openedFromMap?: boolean;
      /**
       * Tells whether the entry of `openedFromMap` is the map inspector. Only the Main Menu, the control
       * sheets, the task editor, and the weather view set it.
       */
      openedFromInspector?: boolean;
      /**
       * Tells whether the history entry before this one is the list of the map
       * inspector. Only the details in the map inspector set it.
       */
      openedFromList?: boolean;
      /** The map zoom at the tap that opened the results of the map inspector. */
      tapZoom?: number;
      /**
       * Tells whether the flight setup opened the page. Only the pages with values of an
       * aircraft use it.
       */
      openedFromFlightSetup?: boolean;
      /** The number of history entries since the first page for adding an aircraft. */
      addAircraftDepth?: number;
    }
    // interface Platform {}
  }
}

export {};

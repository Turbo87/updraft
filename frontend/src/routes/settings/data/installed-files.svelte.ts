import type { BasemapStatus, ManagedFileDetails, TerrainStatus } from '#lib/client/index.js';

import { untrack } from 'svelte';

type InstalledFilesContext = {
  basemaps: BasemapStatus | null;
  terrain: TerrainStatus | null;
  onReadBasemapDetails: (name: string) => Promise<ManagedFileDetails>;
  onReadTerrainDetails: (name: string) => Promise<ManagedFileDetails>;
};

/**
 * Reads the size and the date of all installed basemap and terrain files.
 *
 * It reads them again after each change of an inventory. Create it during the initialization of
 * a component, because it uses an effect.
 */
export class InstalledFiles {
  /**
   * The details by source name. A file has no entry until the app has read it, and `null` after an
   * error.
   */
  details = $state.raw<Record<string, ManagedFileDetails | null>>({});
  #retries = $state(0);

  constructor(context: () => InstalledFilesContext) {
    // Each value has its own `$derived`, so that a change of another property does not read the
    // files again.
    let basemaps = $derived(context().basemaps);
    let terrain = $derived(context().terrain);
    let readBasemapDetails = $derived(context().onReadBasemapDetails);
    let readTerrainDetails = $derived(context().onReadTerrainDetails);

    $effect(() => {
      let inventories = [
        { sources: basemaps?.sources ?? [], read: readBasemapDetails },
        { sources: terrain?.sources ?? [], read: readTerrainDetails },
      ];
      void this.#retries;
      let active = true;
      this.details = {};
      for (let { sources, read } of inventories)
        for (let { sourceName: name } of sources)
          untrack(() => read(name)).then(
            (details) => {
              if (active) this.details = { ...this.details, [name]: details };
            },
            () => {
              if (active) this.details = { ...this.details, [name]: null };
            },
          );
      return () => {
        active = false;
      };
    });
  }

  /** Reads all files again, also those without an error. */
  retry() {
    this.#retries++;
  }
}

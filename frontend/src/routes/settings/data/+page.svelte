<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import DataLibrary from '#lib/DataLibrary.svelte';

  const {
    client,
    airspace,
    basemaps,
    terrain,
    waypoints,
    dataActivation,
    enrouteCatalog,
    enrouteDownloads,
  } = getAppContext();
</script>

<DataLibrary
  downloads={enrouteDownloads.current}
  downloadError={enrouteDownloads.error}
  onDownload={(paths) => client.downloadEnrouteFiles(paths)}
  onCancelDownload={(path) => client.cancelEnrouteDownload(path)}
  catalog={enrouteCatalog.current}
  catalogError={enrouteCatalog.error}
  updateCheckError={enrouteCatalog.updateError}
  updates={enrouteCatalog.updates}
  onRetryCatalog={() => client.refreshEnrouteCatalog()}
  onCheckBasemapUpdates={() => client.getEnrouteBasemapUpdates()}
  onCheckTerrainUpdates={() => client.getEnrouteTerrainUpdates()}
  onReadBasemapDetails={(name) => client.getBasemapFileDetails(name)}
  onReadTerrainDetails={(name) => client.getTerrainFileDetails(name)}
  basemaps={basemaps.current}
  basemapError={basemaps.error}
  terrain={terrain.current}
  terrainError={terrain.error}
  importer={client}
  activation={dataActivation}
  airspace={airspace.current}
  waypoints={waypoints.current}
  onRemove={(type, name) =>
    type === 'terrain'
      ? client.removeTerrain(name)
      : type === 'basemap'
        ? client.removeBasemap(name)
        : type === 'airspace'
          ? client.removeAirspace(name)
          : client.removeWaypoints(name)}
/>

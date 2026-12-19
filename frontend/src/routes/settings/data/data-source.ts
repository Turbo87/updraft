import type {
  BasemapStatus,
  EnrouteCatalogStatus,
  EnrouteDownloadStatus,
  TerrainStatus,
} from '#lib/client/index.js';
import type { AirspaceStatus } from '#lib/protocol/generated/AirspaceStatus.js';
import type { WaypointStatus } from '#lib/protocol/generated/WaypointStatus.js';

import { formatDataSize } from '#lib/data-size.js';
import { m } from '#lib/paraglide/messages.js';
import { getLocale } from '#lib/paraglide/runtime.js';

export type DatasetType = 'airspace' | 'waypoints' | 'basemap' | 'terrain';

export type DataSource =
  | AirspaceStatus['sources'][number]
  | WaypointStatus['sources'][number]
  | BasemapStatus['sources'][number]
  | TerrainStatus['sources'][number];

export type CatalogEntry = NonNullable<EnrouteCatalogStatus['cached']>['entries'][number];

/** Returns whether the app downloads files of this type. The pilot imports the other types. */
export function isManaged(type: DatasetType): boolean {
  return type === 'basemap' || type === 'terrain';
}

/** Returns whether a path in the Enroute catalog is a file of this type. */
export function matchesType(path: string, type: DatasetType): boolean {
  return (
    (type === 'basemap' && path.endsWith('.mbtiles')) ||
    (type === 'terrain' && path.endsWith('.terrain'))
  );
}

/**
 * Returns the name that the Data library shows for a file.
 *
 * A downloaded file has the name of its country. It also has the name of the region if the
 * catalog has several files for the country. An imported file keeps its file name.
 */
export function datasetName(
  sourceName: string,
  type: DatasetType,
  catalogEntries: CatalogEntry[],
  countryNames: Intl.DisplayNames,
): string {
  if (!isManaged(type)) return sourceName;
  let region = sourceName
    .slice(sourceName.lastIndexOf('/') + 1)
    .replace(/\.(mbtiles|terrain)$/, '');
  let entries = catalogEntries.filter((entry) => matchesType(entry.path, type));
  let entry = entries.find((entry) => `enroute/${entry.path}` === sourceName);
  if (!entry) return region;
  let country = countryNames.of(entry.countryCode)!;
  return entries.filter((candidate) => candidate.countryCode === entry.countryCode).length === 1
    ? country
    : `${country} · ${region}`;
}

/**
 * Returns the state of a download with its progress. A queued download has the date and the size
 * from the catalog instead.
 */
export function downloadStatus(
  download: EnrouteDownloadStatus,
  catalogEntries: CatalogEntry[],
): string {
  if (download.type === 'failed') return m.data_download_failed();
  if (download.type === 'downloading')
    return `${m.data_downloading()} · ${m.data_download_progress({ done: formatDataSize(download.downloaded), total: formatDataSize(download.total) })}`;
  let entry = catalogEntries.find((entry) => entry.path === download.path);
  if (!entry) return m.data_queued();
  let date = new Intl.DateTimeFormat(getLocale(), {
    dateStyle: 'medium',
    timeZone: 'UTC',
  }).format(new Date(entry.publicationDate));
  return `${m.data_queued()} · ${date} · ${formatDataSize(entry.size)}`;
}

/**
 * Returns the content of an imported file, the reason why a file is not available, or an empty
 * string for a disabled imported file.
 */
export function sourceStatus(source: DataSource, type: DatasetType, enabled: boolean): string {
  if (isManaged(type))
    return enabled && source.type === 'unavailable' ? m.data_load_failed() : m.data_on_device();
  if (!enabled || source.type === 'disabled') return '';
  if (source.type === 'unavailable' && 'error' in source) {
    switch (source.error) {
      case 'readFailed':
        return m.data_read_failed();
      case 'parseFailed':
        return m.data_parse_failed();
      case 'geometryFailed':
        return m.data_geometry_failed();
    }
  }
  let count: string;
  if ('airspaceCount' in source) {
    count =
      source.airspaceCount === 1
        ? m.data_airspace_one()
        : m.data_airspaces({ count: source.airspaceCount });
  } else if ('waypointCount' in source) {
    count =
      source.waypointCount === 1
        ? m.data_waypoint_one()
        : m.data_waypoints({ count: source.waypointCount });
    if (source.warnings.length) {
      count += ` · ${source.warnings.length === 1 ? m.data_warning_one() : m.data_warnings({ count: source.warnings.length })}`;
    }
  } else return '';
  return count;
}

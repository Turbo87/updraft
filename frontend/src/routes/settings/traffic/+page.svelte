<script lang="ts">
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import TrafficSettings from '#lib/TrafficSettings.svelte';

  const { client, settings } = getAppContext();
</script>

<ScreenScaffold
  backHref={resolve('/settings')}
  backLabel={m.back_to_settings()}
  title={m.traffic_settings_heading()}
>
  <TrafficSettings
    enabled={settings.current.flarmPositionCorrection}
    setEnabled={(enabled) => client.changeSetting({ type: 'flarmPositionCorrection', enabled })}
    ognTraffic={settings.current.ognTraffic}
    setOgnTraffic={(enabled) => client.changeSetting({ type: 'ognTraffic', enabled })}
    relativeAltitudeDistance={settings.current.relativeAltitudeDistance}
    distanceUnit={settings.current.units.distance}
    setRelativeAltitudeDistance={(distance) =>
      client.changeSetting({ type: 'relativeAltitudeDistance', distance })}
    trailMode={settings.current.trafficTrailMode}
    setTrailMode={(mode) => client.changeSetting({ type: 'trafficTrailMode', mode })}
  />
</ScreenScaffold>

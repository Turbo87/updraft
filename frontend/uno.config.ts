import flags from '@iconify-json/circle-flags/icons.json';
import { defineConfig, presetIcons } from 'unocss';

// The airspeed increases to the right and the sink rate increases downwards.
// The grid and the line width match the Material Design Icons.
const polarIcon = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="currentColor" d="M2 2h20v2H4v18H2z"/>
  <path fill="none" stroke="currentColor" stroke-width="2" d="M6.5 13C7 10.3 8.3 9 10.5 9C14.8 9 18.6 12 22 17"/>
</svg>`;

// A wing profile with a lowered flap behind it.
const flapsIcon = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path fill="currentColor" d="M1 10.5C1 6.5 4.5 4.5 8 4.5C10.5 4.5 13 5.4 14.5 6.3V14H4.5C2.3 14 1 12.8 1 10.5Z"/>
  <path fill="currentColor" d="M16.5 7.6C19.8 10 22 14 23 20L16.5 14.6Z"/>
</svg>`;

// A play symbol in the replay arrow of the Material Design Icons.
const replayIcon = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <g fill="currentColor" transform="translate(1.2 .9) scale(.9)">
    <path d="M12 4V0L7 5l5 5V6a7 7 0 1 1-7 7H3a9 9 0 1 0 9-9z"/>
    <path d="M9.8 9.4v7.2l5.8-3.6z"/>
  </g>
</svg>`;

export default defineConfig({
  // UnoCSS's top-level-await HMR can race SvelteKit module initialization in
  // Tauri's WKWebView, leaving page components uninitialized at startup.
  hmrTopLevelAwait: false,
  presets: [
    presetIcons({
      collections: { updraft: { polar: polarIcon, flaps: flapsIcon, replay: replayIcon } },
    }),
  ],
  safelist: Object.keys(flags.icons)
    .filter((code) => /^[a-z]{2}$/.test(code))
    .map((code) => `i-circle-flags-${code}`),
});

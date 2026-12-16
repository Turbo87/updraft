// The error overlay of Vite for one broken test file also covers the pages of other tests. A test
// click on it opens the broken file in the editor of the developer. `server.hmr.overlay` has no
// effect, because Vitest sets `server.hmr` to `false`.
//
// Each test runs in a frame. The overlay can be in this frame and in the page around it.
// https://github.com/vitest-dev/vitest/issues/8554
for (let { document } of new Set([window, window.parent])) {
  let style = document.createElement('style');
  style.textContent = 'vite-error-overlay { display: none; }';
  document.head.append(style);
}

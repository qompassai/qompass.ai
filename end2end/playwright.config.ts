import { defineConfig } from '@playwright/test';

// cargo-leptos serves the freshly built site on its configured
// site-addr (127.0.0.1:3000, see [package.metadata.leptos] in the
// workspace Cargo.toml) for the duration of `cargo leptos end-to-end`.
// BASE_URL points the same suite elsewhere, e.g. at the deployed site.
//
// The webServer below is a second, static server for the prerendered
// dist/ tree (see end2end/serve-dist.mjs): prerender redirect stubs
// (/contact, /on-ai, …) exist only in dist/, so the tests that fetch a
// stub address run against it — the production serving shape — while
// the rest of the suite keeps running against the dev server. The
// generous timeout covers the first-run prerender build.
export default defineConfig({
  testDir: './tests',
  timeout: 30_000,
  workers: 1,
  use: {
    baseURL: process.env.BASE_URL ?? 'http://127.0.0.1:3000',
  },
  webServer: {
    command: 'node ./serve-dist.mjs',
    url: 'http://127.0.0.1:3002/on-ai',
    timeout: 1_200_000,
    reuseExistingServer: !process.env.CI,
  },
});

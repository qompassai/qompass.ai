// Temporary override (not committed): the compass checks against a
// local release server started by Playwright.
import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './tests-live',
  timeout: 30_000,
  workers: 1,
  use: { baseURL: 'http://127.0.0.1:3000' },
  webServer: { command: 'target/release/qompass-ai', cwd: '..', url: 'http://127.0.0.1:3000', reuseExistingServer: false },
});

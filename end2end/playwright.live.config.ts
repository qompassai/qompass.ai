// Temporary override (not committed): the compass checks against the
// live site.
import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: './tests-live',
  timeout: 30_000,
  workers: 1,
  use: { baseURL: 'https://qompass.ai' },
});

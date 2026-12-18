// Temporary visual check (not committed).
import { test } from '@playwright/test';

for (const [name, width, height] of [
  ['desktop', 1280, 900],
  ['phone', 390, 844],
] as const) {
  test(`shot ${name}`, async ({ browser }) => {
    const context = await browser.newContext({ viewport: { width, height }, reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.goto('/');
    await page.getByRole('slider', { name: 'Service bearing' }).waitFor();
    await page.getByRole('button', { name: 'Set bearing to 045 degrees — NE', exact: true }).click();
    await page.locator('.hero').screenshot({ path: `/tmp/cs-shot-${name}-hero.png` });
    await page.locator('.services-band').screenshot({ path: `/tmp/cs-shot-${name}-band.png` });
    await context.close();
  });
}

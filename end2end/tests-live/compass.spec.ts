// Targeted checks for the Four Cardinal Services compass (temporary, not committed).
import { test, expect, type Page, type BrowserContext } from '@playwright/test';
import { NORTH, EAST, SOUTH, WEST } from './audited';

const PLATE = 'FIXED POINT · SPOKANE — 47.66° N, 117.43° W';
const OLD_STRIP = '47.66° N · 117.43° W — SPOKANE, FIXED';
const BRIEFS = [
  'NIST-compliant security solutions — post-quantum cryptography, red-team tooling, and privacy infrastructure, built in the open.',
  'Empowering education solutions — learning tools that live in the editor, and PathFinders, our internship program for new builders.',
  'Quality deployment solutions — dotfiles, configuration, and release tooling that carry a project from first checkout to production.',
  'Efficient infrastructure solutions — Nix packaging, a signed binary cache, and the network plumbing the rest of the fleet runs on.',
];

const readout = (page: Page) => page.locator('.compass-services-readout');
const names = (page: Page) => readout(page).locator('.cs-r-name').allTextContents();
const shares = (page: Page) => readout(page).locator('.cs-r-share').allTextContents();
const hrefs = (page: Page) =>
  readout(page).locator('a').evaluateAll((as) => as.map((a) => a.getAttribute('href')));
const slider = (page: Page) => page.getByRole('slider', { name: 'Service bearing' });
const tickButton = (page: Page, deg: string, wind: string) =>
  page.getByRole('button', { name: `Set bearing to ${deg} degrees — ${wind}`, exact: true });
// A pointer on the instrument pauses the sweep, as it does for a visitor,
// so the tick holds still for Playwright's stability check.
const tick = (page: Page, deg: string, wind: string) => ({
  click: async () => {
    // Centered, so the sticky header never sits over a tick.
    await page.locator('.cs-instrument').evaluate((el) => el.scrollIntoView({ block: 'center' }));
    await page.locator('.cs-instrument').hover({ position: { x: 5, y: 5 } });
    await tickButton(page, deg, wind).click({ timeout: 6000 });
  },
});

async function ready(page: Page) {
  await page.goto('/');
  await expect(slider(page)).toBeVisible();
}

test('1. bearing 000: Security only, North hrefs in order', async ({ page }) => {
  await ready(page);
  await tick(page, '000', 'N').click();
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '0');
  await expect(readout(page).locator('.cs-r-bearing')).toHaveText('000° — N');
  expect(await names(page)).toEqual(['Security']);
  expect(await shares(page)).toEqual(['100%']);
  expect(await hrefs(page)).toEqual(NORTH);
});

test('2. bearing 045: Security then Education at 50/50', async ({ page }) => {
  await ready(page);
  await tick(page, '045', 'NE').click();
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '45');
  await expect(slider(page)).toHaveAttribute('aria-valuetext', '045 degrees — NE — Security and Education');
  expect(await names(page)).toEqual(['Security', 'Education']);
  expect(await shares(page)).toEqual(['50%', '50%']);
  expect(await hrefs(page)).toEqual([...NORTH, ...EAST]);
});

test('3. bearings 090 / 180 / 270: one service each', async ({ page }) => {
  await ready(page);
  for (const [deg, wind, name, group] of [
    ['090', 'E', 'Education', EAST],
    ['180', 'S', 'Deployment', SOUTH],
    ['270', 'W', 'Infrastructure', WEST],
  ] as const) {
    await tick(page, deg, wind).click();
    await expect(readout(page).locator('.cs-r-bearing')).toHaveText(`${deg}° — ${wind}`);
    expect(await names(page)).toEqual([name]);
    expect(await hrefs(page)).toEqual(group);
  }
});

test('4. keyboard: ArrowRight +1, Shift+ArrowRight +10, ArrowLeft wraps', async ({ page }) => {
  await ready(page);
  await tick(page, '000', 'N').click();
  await slider(page).focus();
  await page.keyboard.press('ArrowRight');
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '1');
  await page.keyboard.press('Shift+ArrowRight');
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '11');
  await expect(readout(page).locator('.cs-r-bearing')).toHaveText('011° — N');
  expect(await names(page)).toEqual(['Security', 'Education']);
  await page.keyboard.press('Shift+ArrowLeft');
  await page.keyboard.press('Shift+ArrowLeft');
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '351');
  // West is 81° off at 351, past the 80° readout limit; one more degree brings it in.
  expect(await names(page)).toEqual(['Security']);
  await page.keyboard.press('ArrowLeft');
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '350');
  expect(await names(page)).toEqual(['Security', 'Infrastructure']);
});

async function noJs(browser: import('@playwright/test').Browser): Promise<[BrowserContext, Page]> {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto('/');
  return [context, page];
}

test('5. no-JS: full directory, static compass and plate, no hero strip', async ({ browser }) => {
  const [context, page] = await noJs(browser);
  const dir = page.locator('.cs-directory');
  for (const brief of BRIEFS) {
    await expect(dir.getByText(brief, { exact: true })).toBeVisible();
    expect(await page.getByText(brief, { exact: true }).count()).toBeGreaterThanOrEqual(1);
  }
  const dirHrefs = await dir.locator('a').evaluateAll((as) => as.map((a) => a.getAttribute('href')));
  expect(dirHrefs).toEqual([...NORTH, ...EAST, ...SOUTH, ...WEST]);
  for (const a of await dir.locator('a').all()) await expect(a).toBeVisible();
  expect(await dir.locator('h2').allTextContents()).toEqual(['Security', 'Education', 'Deployment', 'Infrastructure']);
  await expect(page.locator('.cs-instrument')).toBeVisible();
  await expect(page.locator('.cs-hub-value')).toHaveText('000° — N');
  expect(await names(page)).toEqual(['Security']);
  expect(await shares(page)).toEqual(['100%']);
  await expect(page.getByText(PLATE, { exact: true })).toBeVisible();
  expect(await page.locator('.hero-bearing').count()).toBe(0);
  await context.close();
});

test('6. coordinates: plate once and visible (JS and no-JS), strip gone', async ({ page, browser }) => {
  await ready(page);
  expect(await page.locator('.hero-bearing').count()).toBe(0);
  expect(await page.content()).not.toContain(OLD_STRIP);
  await expect(page.getByText(PLATE, { exact: true })).toHaveCount(1);
  await expect(page.getByText(PLATE, { exact: true })).toBeVisible();
  const body = await page.locator('body').innerText();
  expect(body.split('47.66').length - 1).toBe(1);
  const [context, nojs] = await noJs(browser);
  expect(await nojs.locator('.hero-bearing').count()).toBe(0);
  expect(await nojs.content()).not.toContain(OLD_STRIP);
  await expect(nojs.getByText(PLATE, { exact: true })).toHaveCount(1);
  await expect(nojs.getByText(PLATE, { exact: true })).toBeVisible();
  await context.close();
});

test('7a. idle sweep moves the bearing; the first interaction stops it', async ({ page }) => {
  await ready(page);
  await page.mouse.move(0, 0);
  const a = Number(await slider(page).getAttribute('aria-valuenow'));
  await page.waitForTimeout(1500);
  const b = Number(await slider(page).getAttribute('aria-valuenow'));
  expect(b).not.toBe(a);
  await tick(page, '090', 'E').click();
  await page.mouse.move(0, 0);
  await page.waitForTimeout(1200);
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '90');
});

test('7b. reduced motion: no sweep, no transition, bearing still steers', async ({ browser }) => {
  const context = await browser.newContext({ reducedMotion: 'reduce' });
  const page = await context.newPage();
  await ready(page);
  await page.mouse.move(0, 0);
  await page.waitForTimeout(1500);
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '0');
  const duration = await page
    .locator('.cs-card')
    .first()
    .evaluate((el) => getComputedStyle(el).transitionDuration);
  expect(duration).toBe('0s');
  await tick(page, '135', 'SE').click();
  await expect(slider(page)).toHaveAttribute('aria-valuenow', '135');
  expect(await names(page)).toEqual(['Education', 'Deployment']);
  await context.close();
});

test('8. phone 390x844: fits, stacks, and drag turns the card', async ({ browser }) => {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true });
  const page = await context.newPage();
  await ready(page);
  await tick(page, '000', 'N').click();
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
  const dial = await page.locator('.cs-instrument').boundingBox();
  const out = await readout(page).boundingBox();
  if (!dial || !out) throw new Error('no boxes');
  expect(dial.width).toBeLessThanOrEqual(390);
  expect(out.y).toBeGreaterThan(dial.y + dial.height - 1);
  const plate = await page.getByText(PLATE, { exact: true }).boundingBox();
  if (!plate) throw new Error('no plate');
  expect(plate.x).toBeGreaterThanOrEqual(0);
  expect(plate.x + plate.width).toBeLessThanOrEqual(390);
  // Drag the card a quarter turn clockwise: the bearing backs off to ~270.
  const cx = dial.x + dial.width / 2;
  const cy = dial.y + dial.height / 2;
  const r = dial.width * 0.4;
  await page.mouse.move(cx, cy - r);
  await page.mouse.down();
  for (let i = 1; i <= 12; i++) {
    const t = (i / 12) * (Math.PI / 2);
    await page.mouse.move(cx + r * Math.sin(t), cy - r * Math.cos(t));
  }
  await page.mouse.up();
  const now = Number(await slider(page).getAttribute('aria-valuenow'));
  expect(Math.abs(now - 270)).toBeLessThanOrEqual(3);
  expect(await names(page)).toEqual(['Infrastructure']);
  await context.close();
});

test('10. West is Infrastructure everywhere; no Servers group', async ({ page }) => {
  await ready(page);
  await tick(page, '270', 'W').click();
  expect(await names(page)).toEqual(['Infrastructure']);
  const titles = await page.locator('.cs-directory h2, .cs-r-name, .cs-service-name').allTextContents();
  expect(titles.some((t) => /servers/i.test(t))).toBe(false);
  expect(titles.filter((t) => /infrastructure/i.test(t)).length).toBeGreaterThanOrEqual(3);
});

test('binding line and hero CTAs point at live flow pages', async ({ page, request }) => {
  await ready(page);
  const binding = page.locator('.cs-binding');
  await expect(binding).toHaveCount(1);
  expect(await binding.locator('a').evaluateAll((as) => as.map((a) => a.getAttribute('href')))).toEqual([
    '/standards',
    '/analysis',
    '/field-notes',
  ]);
  const ctas = page.locator('.hero .hero-ctas a');
  expect(await ctas.allTextContents()).toEqual(['Start with the Standards', 'See the solutions']);
  expect(await ctas.evaluateAll((as) => as.map((a) => [a.className, a.getAttribute('href')]))).toEqual([
    ['cta cta-brass', '/standards'],
    ['cta cta-quiet', '/solutions'],
  ]);
  for (const path of ['/standards', '/analysis', '/field-notes', '/solutions']) {
    expect((await request.get(path)).status(), path).toBe(200);
  }
});

test('no console errors or CSP violations while steering', async ({ page }) => {
  const errors: string[] = [];
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text());
  });
  page.on('pageerror', (e) => errors.push(e.message));
  await ready(page);
  await tick(page, '045', 'NE').click();
  await slider(page).focus();
  await page.keyboard.press('Shift+ArrowRight');
  await page.waitForTimeout(400);
  expect(errors).toEqual([]);
});

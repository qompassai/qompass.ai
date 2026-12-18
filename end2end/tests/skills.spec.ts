import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

import { expect, test } from '@playwright/test';

// The Skills Registry oracle. Counts come from the census snapshot and
// the profiles in registry/, never from numbers typed in here, and are
// held against the prerendered pages production serves.

const ROOT = join(__dirname, '..', '..');
const DIST = join(ROOT, 'dist');
const DIST_URL = process.env.DIST_URL ?? 'http://127.0.0.1:3002';
const read = (path: string) => JSON.parse(readFileSync(join(ROOT, path), 'utf8'));

type Profile = {
  category: { primary: string; secondary: string[] };
  audit: { status: string; skill_md_sha256: string | null; review: { date: string } | null };
  demo: { none?: string; file: string; poster: string; bytes: number; sha256: string };
};
type Entry = { name: string; verification: { status: string } };

const snapshot = read('registry/skills-snapshot.json') as { entries: Entry[] };
const { profiles, categories, demo_cap_bytes: cap } = read('registry/skill-profiles.json') as {
  profiles: Record<string, Profile>;
  categories: Record<string, { name: string }>;
  demo_cap_bytes: number;
};
const names = snapshot.entries
  .filter((e) => e.verification.status === 'well-formed')
  .map((e) => e.name)
  .sort();
const page = (route: string) => readFileSync(join(DIST, route, 'index.html'), 'utf8');
const links = (html: string) =>
  [...new Set([...html.matchAll(/href="\/solutions\/skills\/([a-z0-9-]+)"/g)].map((m) => m[1]))].sort();

test('census, machine index, index page and skill pages agree', async () => {
  const machine = read('public/registry/skills/v1/index.json') as { entries: { name: string }[] };
  expect(machine.entries.map((e) => e.name)).toEqual(names);
  expect(links(page('solutions/skills'))).toEqual(names);
  const dirs = readdirSync(join(DIST, 'solutions/skills'), { withFileTypes: true })
    .filter((d) => d.isDirectory() && d.name !== 'category')
    .map((d) => d.name)
    .sort();
  expect(dirs).toEqual(names);
});

test('every skill route resolves with its audit, demo and record', async ({ request }) => {
  test.setTimeout(180_000);
  for (const name of names) {
    const res = await request.get(`${DIST_URL}/solutions/skills/${name}`);
    expect(res.status(), name).toBe(200);
    const html = (await res.text()).replaceAll('<!>', '').replaceAll('<!---->', '');
    expect(html, name).toContain(`<h1>${name}</h1>`);
    expect(html, name).not.toContain('Off chart');
    expect(html, name).toContain('id="audit"');
    expect(html, name).toContain('id="demo"');
    expect(html, name).toContain(`/registry/skills/v1/${name}.json`);
    const { audit, demo, category } = profiles[name];
    expect(html, name).toContain(`/solutions/skills/category/${category.primary}"`);
    if (audit.review) expect(html, name).toContain(`Reviewed ${audit.review.date}`);
    else expect(html, name).toContain('Unaudited');
    if (audit.skill_md_sha256) expect(html, name).toContain(audit.skill_md_sha256);
    if (demo.none) expect(html, name).toContain('There is no recording for this skill.');
    else expect(html, name).toContain(`/registry/skills/demos/${demo.file}`);
    expect((await request.get(`${DIST_URL}/registry/skills/v1/${name}.json`)).status(), name).toBe(200);
  }
});

test('category pages list exactly their members', async () => {
  const used = new Set(names.flatMap((n) => [profiles[n].category.primary, ...profiles[n].category.secondary]));
  expect(readdirSync(join(DIST, 'solutions/skills/category')).sort()).toEqual([...used].sort());
  for (const key of used) {
    const html = page(`solutions/skills/category/${key}`);
    expect(html, key).toContain(`<h1>${categories[key].name}</h1>`);
    const members = names.filter(
      (n) => profiles[n].category.primary === key || profiles[n].category.secondary.includes(key),
    );
    expect(links(html), key).toEqual(members);
  }
});

test('every demo is present, unchanged and within the cap', async () => {
  let demos = 0;
  for (const name of names) {
    const { demo } = profiles[name];
    if (demo.none) continue;
    demos += 1;
    const file = join(DIST, 'registry/skills/demos', demo.file);
    expect(statSync(file).size, name).toBeLessThanOrEqual(cap);
    expect(createHash('sha256').update(readFileSync(file)).digest('hex'), name).toBe(demo.sha256);
    expect(existsSync(join(DIST, 'registry/skills/demos', demo.poster)), name).toBe(true);
  }
  expect(demos).toBeGreaterThan(0);
});

test('no registry page links to an onion address', async () => {
  for (const route of ['', ...names]) {
    expect(page(`solutions/skills/${route}`), route).not.toMatch(/href="[^"]*\.onion/i);
  }
});

test('unknown skills and categories are not dressed up as pages', async ({ request }) => {
  expect((await request.get(`${DIST_URL}/solutions/skills/no-such-skill`)).status()).toBe(404);
  expect(await (await request.get('/solutions/skills/no-such-skill')).text()).toContain('Off chart');
  expect(await (await request.get('/solutions/skills/category/no-such')).text()).toContain('Off chart');
});

test('search, category, audit and demo filters narrow the index', async ({ page: tab }) => {
  await tab.goto('/solutions/skills');
  await tab.waitForFunction(() => (window as unknown as { __qompassHydrated?: boolean }).__qompassHydrated);
  const shown = tab.locator('.skill-card:not([hidden])');
  await expect(shown).toHaveCount(names.length);

  await tab.locator('#skill-search-input').fill('zz-nothing-matches');
  await expect(shown).toHaveCount(0);
  await expect(tab.locator('#skill-search-empty')).toBeVisible();
  await tab.locator('#skill-search-input').fill('');

  const key = profiles[names[0]].category.primary;
  const inCategory = (n: string) =>
    profiles[n].category.primary === key || profiles[n].category.secondary.includes(key);
  await tab.locator(`.reg-chip[data-cat="${key}"]`).click();
  await expect(shown).toHaveCount(names.filter(inCategory).length);
  await tab.locator('.reg-chip[data-cat=""]').click();

  const reviewed = names.filter((n) => profiles[n].audit.status === 'reviewed');
  await tab.locator('.reg-chip[data-flag="audit:reviewed"]').click();
  await expect(shown).toHaveCount(reviewed.length);
  await tab.locator('.reg-chip[data-flag="audit:unaudited"]').click();
  await expect(shown).toHaveCount(names.length - reviewed.length);
  await tab.locator('.reg-chip[data-flag="audit:unaudited"]').click();
  await tab.locator('.reg-chip[data-flag="demo:yes"]').click();
  await expect(shown).toHaveCount(names.filter((n) => !profiles[n].demo.none).length);
});

test('registry pages fit a phone screen', async ({ page: tab }) => {
  await tab.setViewportSize({ width: 390, height: 800 });
  const withDemo = names.find((n) => !profiles[n].demo.none)!;
  const longest = [...names].sort((a, b) => b.length - a.length)[0];
  for (const route of ['', `/${withDemo}`, `/${longest}`, `/category/${profiles[longest].category.primary}`]) {
    await tab.goto(`${DIST_URL}/solutions/skills${route}`);
    const width = await tab.evaluate(() => document.documentElement.scrollWidth);
    expect(width, route).toBeLessThanOrEqual(390);
  }
});

test('a recording loads only when it is opened', async ({ page: tab }) => {
  const name = names.find((n) => !profiles[n].demo.none)!;
  const asked: string[] = [];
  tab.on('request', (r) => asked.push(new URL(r.url()).pathname));
  await tab.goto(`${DIST_URL}/solutions/skills/${name}`);
  await tab.waitForLoadState('networkidle');
  const file = `/registry/skills/demos/${profiles[name].demo.file}`;
  expect(asked).not.toContain(file);
  await tab.locator('.skill-demo summary').click();
  const recording = tab.locator(`img[src="${file}"]`);
  await expect(recording).toBeVisible();
  await expect.poll(() => recording.evaluate((el: HTMLImageElement) => el.naturalWidth)).toBe(960);
  await expect(tab.locator('.skill-demo-poster')).toBeHidden();
});

test('a page shows the source audit on record, or says there is none', async () => {
  const { audits } = read('registry/skill-source-audits.json') as {
    audits: Record<string, { verdict: string; summary: string; sources: unknown[] }>;
  };
  expect(Object.keys(audits).filter((n) => !names.includes(n))).toEqual([]);
  const row = /Audit of outside sources<\/td><td>([^<]*)<\/td>/;
  for (const name of names) {
    const html = page(`solutions/skills/${name}`).replaceAll('<!>', '').replaceAll('<!---->', '');
    expect(html.match(row)?.[1], name).toBe(audits[name]?.summary ?? 'None on record');
  }
  for (const [name, a] of Object.entries(audits)) {
    expect(a.sources.length > 0, name).toBe(a.verdict !== 'NO-SOURCE');
  }
});

test('a renamed skill has one page, which gives the name in its own files', async () => {
  const assigned = read('registry/skill-names.json').names as Record<string, { canonical: string }>;
  const llms = readFileSync(join(ROOT, 'public/llms.txt'), 'utf8');
  expect(Object.keys(assigned).length).toBeGreaterThan(0);
  for (const [own, { canonical }] of Object.entries(assigned)) {
    const html = page(`solutions/skills/${canonical}`).replaceAll('<!>', '').replaceAll('<!---->', '');
    expect(html, canonical).toContain(`Also known as ${own}, the name in its own files.`);
    expect(existsSync(join(DIST, 'solutions/skills', own)), own).toBe(false);
    expect(llms, own).not.toContain(`[${own}]`);
  }
});

test('every page renders the environment on record, verified only with a flake', async () => {
  const { pin, environments } = read('registry/skill-environments.json') as {
    pin: { rev: string };
    environments: Record<string, { flake: boolean; nixpkgs_rev?: string; state: string; reason?: string }>;
  };
  expect(Object.keys(environments).sort()).toEqual([...names].sort());
  const llms = readFileSync(join(ROOT, 'public/llms.txt'), 'utf8');
  for (const name of names) {
    const env = environments[name];
    const html = page(`solutions/skills/${name}`).replaceAll('<!>', '').replaceAll('<!---->', '');
    const block = html.match(/<h2 id="environment">Environment<\/h2>(.*?)<\/table>/s)?.[1] ?? '';
    expect(block.includes('<td>Nix flake</td><td>Yes</td>'), name).toBe(env.flake);
    expect(block.includes(pin.rev), name).toBe(env.flake);
    expect(/<td>Checked<\/td><td>Verified /.test(block), name).toBe(env.state === 'verified');
    if (env.state === 'verified') expect(env.flake, name).toBe(true);
    else expect(env.reason, name).toBeTruthy();
  }
  expect(llms.match(/^ {2}- Environment: /gm)?.length).toBe(names.length);
});

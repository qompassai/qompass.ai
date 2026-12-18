import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { expect, test } from '@playwright/test';

// llms.txt as production serves it, held against the registry data and
// the prerendered pages. Counts come from the data, never from here.

const ROOT = join(__dirname, '..', '..');
const DIST_URL = process.env.DIST_URL ?? 'http://127.0.0.1:3002';
const { entries } = JSON.parse(readFileSync(join(ROOT, 'registry/skills-snapshot.json'), 'utf8')) as {
  entries: { name: string }[];
};
const names = entries.map((e) => e.name).sort();

test('llms.txt is served at the root as plain text', async ({ request }) => {
  const res = await request.get(`${DIST_URL}/llms.txt`);
  expect(res.status()).toBe(200);
  expect(res.headers()['content-type']).toMatch(/^text\/plain\b/);
  const text = await res.text();
  expect(text.startsWith('# Qompass AI\n\n> ')).toBe(true);
  expect(text).toContain('\n## Selection rules\n');
  expect(text).toContain('\n## No skill covers\n');
  expect(text).not.toMatch(/\.onion|ntranch[ \/]registry/i);
});

test('llms.txt has one entry per skill and every link resolves', async ({ request }) => {
  test.setTimeout(180_000);
  const text = await (await request.get(`${DIST_URL}/llms.txt`)).text();
  const listed = [...text.matchAll(/^- \[([a-z0-9-]+)\]\(https:\/\/qompass\.ai\/solutions\/skills\/([a-z0-9-]+)\): When/gm)];
  expect(listed.map((m) => m[1]).sort()).toEqual(names);
  expect(listed.every((m) => m[1] === m[2])).toBe(true);
  for (const m of text.matchAll(/\(`([a-z0-9-]+)`\)/g)) expect(names).toContain(m[1]);
  const urls = [...text.matchAll(/https:\/\/qompass\.ai(\/[^)`\s]*)/g)].map((m) => m[1]);
  for (const url of new Set(urls)) {
    expect((await request.get(`${DIST_URL}${url}`)).status(), url).toBe(200);
  }
});

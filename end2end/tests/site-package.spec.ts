import { expect, test } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

// The 2026-10-15 site package: the home section (a blended compass
// readout until 2026-12-17, the agent-workflow line since), solution
// pages on this site, versions in place of status, the cardinal cards
// on /solutions, and the factory hero. The table below is an independent
// oracle for the 56 solutions — written from the package order, not
// read from src/pages/compass_services.rs. Two carry no version: the
// archived rose.nvim, and the telco-admin quizzes, which live here.
const GH = 'https://github.com/qompassai/';
const LR = 'https://luarocks.org/modules/phaedrusflow/';
const gh = (slug: string, name: string, repo: string) =>
  ({ slug, name, version: '1.00', versionHref: `${GH}${repo}/releases/tag/v1.00` });
const lr = (slug: string, name: string, rock: string, version = '0.1.0-1') =>
  ({ slug, name, version, versionHref: `${LR}${rock}` });

const SOLUTIONS: { slug: string; name: string; version: string | null; versionHref: string | null }[] = [
  gh('diver', 'Diver', 'Diver'),
  { slug: 'rose-nvim', name: 'Rose.nvim', version: null, versionHref: null },
  gh('blaze-ts-nvim', 'Blaze-TS.nvim', 'blaze-ts.nvim'),
  gh('blaze-nvim', 'Blaze.nvim', 'blaze.nvim'),
  gh('pathfinders', 'PathFinders', 'PathFinders'),
  gh('qluv', 'Qluv', 'qluv'),
  gh('tuxtype', 'Tuxtype', 'tuxtype'),
  gh('unreal', 'Unreal', 'unreal'),
  lr('blaze-nvim-luarocks', 'Blaze.nvim (LuaRocks)', 'blaze.nvim', '1.0-1'),
  gh('moonwalk', 'Moonwalk', 'moonwalk'),
  { slug: 'telco-admin-quizzes', name: 'Telco-Admin Practice Quizzes', version: null, versionHref: null },
  gh('qompass-hold', 'Qompass-Hold', 'qompass-hold'),
  gh('qssl', 'Qssl', 'qssl'),
  gh('radar', 'Radar', 'radar'),
  gh('redteam', 'Redteam', 'redteam'),
  gh('tor', 'Tor', 'tor'),
  gh('azimuth', 'Azimuth', 'Azimuth'),
  gh('current', 'Current', 'current'),
  gh('dotfiles', 'Dotfiles', 'dotfiles'),
  gh('qonfig', 'Qonfig', 'qonfig'),
  gh('qudaz', 'Qudaz', 'qudaz'),
  gh('qxet', 'Qxet', 'qxet'),
  gh('rose', 'Rose', 'rose'),
  gh('beacon', 'Beacon', 'beacon'),
  gh('debian', 'Debian', 'debian'),
  gh('network', 'Network', 'network'),
  gh('nur', 'NUR', 'NUR'),
  gh('qjp', 'Qjp', 'qjp'),
  lr('diver-ai', 'Diver-AI', 'diver-ai'),
  lr('diver-comms', 'Diver-Comms', 'diver-comms'),
  lr('diver-config', 'Diver-Config', 'diver-config'),
  lr('diver-dap', 'Diver-DAP', 'diver-dap'),
  lr('diver-dev', 'Diver-Dev', 'diver-dev'),
  lr('diver-games', 'Diver-Games', 'diver-games'),
  lr('diver-lintfmt', 'Diver-Lintfmt', 'diver-lintfmt'),
  lr('diver-research', 'Diver-Research', 'diver-research'),
  lr('diver-security', 'Diver-Security', 'diver-security'),
  lr('diver-utils', 'Diver-Utils', 'diver-utils'),
  lr('hyprlua', 'Hyprlua', 'hyprlua'),
  { slug: 'vongola', name: 'Vongola', version: '1.1.1', versionHref: `${GH}vongola/releases/tag/v1.1.1` },
  gh('bunker', 'Bunker', 'bunker'),
  { slug: 'eigenstyle', name: 'Eigenstyle', version: '1.0.4', versionHref: `${GH}eigenstyle/releases/tag/v1.0.4` },
  { slug: 'fathom', name: 'Fathom', version: '1.0.0', versionHref: `${GH}fathom/releases/tag/v1.0.0` },
  { slug: 'lumen', name: 'Lumen', version: '2.1.1', versionHref: `${GH}lumen/releases/tag/v2.1.1` },
  { slug: 'phlow-mcp-server', name: 'Phlow MCP Server', version: '1.1.2', versionHref: `${GH}phlow/releases/tag/v1.1.2` },
  { slug: 'bloch', name: 'Bloch', version: '1.0.4', versionHref: `${GH}bloch/releases/tag/v1.0.4` },
  { slug: 'broadside', name: 'Broadside', version: '1.0.0', versionHref: `${GH}broadside/releases/tag/v1.0.0` },
  { slug: 'cartone', name: 'Cartone', version: '0.1.0', versionHref: `${GH}cartone/releases/tag/v0.1.0` },
  { slug: 'lupin', name: 'Lupin', version: '1.1.1', versionHref: `${GH}lupin/releases/tag/v1.1.1` },
  { slug: 'meister', name: 'Meister', version: '0.6.1', versionHref: `${GH}meister/releases/tag/v0.6.1` },
  { slug: 'periscope', name: 'Periscope', version: '1.1.1', versionHref: `${GH}periscope/releases/tag/v1.1.1` },
  { slug: 'phaedrus', name: 'Phaedrus', version: '1.0.0', versionHref: `${GH}phaedrus/releases/tag/v1.0.0` },
  { slug: 'seahawk', name: 'Seahawk', version: '1.0.3', versionHref: `${GH}seahawk/releases/tag/v1.0.3` },
  { slug: 'slipway', name: 'Slipway', version: '1.1.1', versionHref: `${GH}slipway/releases/tag/v1.1.1` },
  { slug: 'tackle', name: 'Tackle', version: '0.4.1', versionHref: `${GH}tackle/releases/tag/v0.4.1` },
  { slug: 'theodolite', name: 'Theodolite', version: '1.1.0', versionHref: `${GH}theodolite/releases/tag/v1.1.0` },
  { slug: 'bacchetta', name: 'Bacchetta', version: '0.1.3', versionHref: `${GH}bacchetta/releases/tag/v0.1.3` },
  { slug: 'buccaneer', name: 'Buccaneer', version: '0.1.0', versionHref: `${GH}buccaneer/releases/tag/v0.1.0` },
];

test('(a) home has no static cardinal cards and no In Progress', async ({ page }) => {
  await page.goto('/');
  await expect(page.locator('.cs-directory')).toHaveCount(0);
  await expect(page.locator('.cs-group')).toHaveCount(0);
  await expect(page.locator('.cs-status')).toHaveCount(0);
  expect(await page.locator('body').innerText()).not.toContain('In Progress');
});

test('(a) the workflow line prints every stop with its caption', async ({ page }) => {
  await page.goto('/');
  await expect(page.locator('.wf-station')).toHaveCount(5);
  await expect(page.locator('.wf-node-name')).toHaveText([
    'TASK', 'SKILLS', 'SKILLS OVER MCP', 'SERVERS', 'RESULT',
  ]);
  // The explanation stands in the prerender, not at hydration's gift:
  // every stop's caption is in the page text whether or not the
  // line has gone live. (textContent, not innerText: in the live
  // presentation the in-place captions are clipped to a text-only
  // presence and the well carries the active one visually.)
  const text = (await page.locator('.wf-stations').textContent()) ?? '';
  for (const phrase of [
    'hands over a job in plain words',
    'written know-how',
    'a little at a time',
    'second road to the same know-how',
    'one protocol between the agent',
    'returns along the same line',
  ]) {
    expect(text).toContain(phrase);
  }
  // The corrected model's frame, layer, and seams stand in the same
  // static text: the harness caption, the extensions caption, and
  // all four adapter placements — inside the servers, at the
  // editor's protocols, over phlow's core, and on the model.
  const section = (await page.locator('section.workflow-band').textContent()) ?? '';
  for (const phrase of [
    'runs the whole show',
    'optional extras to the protocol itself',
    'only ever speaks MCP',
    'puts every language toolchain behind one protocol',
    'Diver — the editor this fleet is built in',
    'several faces',
    'surface adapters over one core',
    'stays frozen',
  ]) {
    expect(section).toContain(phrase);
  }
});

test('(a) the line still moves: choosing a stop moves the well and holds it', async ({ page }) => {
  await page.goto('/');
  // The line goes live only after hydration; exactly one stop is
  // lit at any moment.
  await page.waitForSelector('.wf.is-live');
  await expect(page.locator('.wf-station.is-active')).toHaveCount(1);
  // Choose Servers: the well follows and the stop lights.
  await page.getByRole('button', { name: /Stage 4 of 5: SERVERS/ }).click();
  await expect(page.locator('.wf-well-mark')).toHaveText('04 · SERVERS');
  await expect(page.locator('.wf-well-title')).toHaveText('The agent goes to work');
  await expect(page.locator('.wf-station.is-active .wf-node-name')).toHaveText('SERVERS');
  // The choice takes the helm: past another stop's beat, the
  // advance has not resumed.
  await page.waitForTimeout(3_500);
  await expect(page.locator('.wf-well-mark')).toHaveText('04 · SERVERS');
});

test('(b) all 58 solution links point to /solutions/<slug>', async ({ page }) => {
  await page.goto('/solutions');
  const links = page.locator('.cs-directory a.cs-solution');
  await expect(links).toHaveCount(58);
  const got = await links.evaluateAll((as) => as.map((a) => [a.getAttribute('href'), a.textContent?.trim()]));
  expect(got).toEqual(SOLUTIONS.map((s) => [`/solutions/${s.slug}`, s.name]));
  // No solution link escapes to GitHub or LuaRocks.
  const outward = await page.locator('.cs-directory a.cs-solution[href^="http"]').count();
  expect(outward).toBe(0);
});

test('(b) versions on /solutions link to the release; rose.nvim and the quizzes carry none', async ({ page }) => {
  await page.goto('/solutions');
  for (const s of SOLUTIONS) {
    const item = page.locator('.cs-directory li', { has: page.locator(`a.cs-solution[href="/solutions/${s.slug}"]`) });
    const version = item.locator('a.cs-version');
    if (s.version === null) {
      await expect(version).toHaveCount(0);
    } else {
      await expect(version).toHaveText(s.version);
      await expect(version).toHaveAttribute('href', s.versionHref!);
    }
  }
  // No fabricated 1.00 on a LuaRocks entry.
  const rockOnes = await page.locator(`.cs-directory a.cs-version[href^="${LR}"]`, { hasText: '1.00' }).count();
  expect(rockOnes).toBe(0);
});

// Which surface serves each slug. ProjectDispatch
// (src/pages/project.rs) resolves /solutions/<slug> in this order:
// the telco-admin quizzes slug (telco_quizzes::SLUG), a ready study
// page (content/projects/*.toml, ready only — compiled in by
// build.rs), a ready app guide (content/apps/*.toml, ready only),
// then the compass solution page. GUIDE_SLUGS pins the guide-served
// set on purpose: the (b) test below re-derives the ready sets from
// the same content files build.rs compiles and fails if they
// disagree, so a guide or study shipping or retiring (one `ready`
// flag) is a deliberate, visible change to this table — never a
// silent change in what a slug renders. (The archived rose.nvim
// sentence "now lives inside Diver" lives on the compass page,
// which the rose-nvim guide shadows by this design; it is therefore
// no longer asserted here.)
const GUIDE_SLUGS = [
  'diver', 'rose-nvim', 'blaze-ts-nvim', 'blaze-nvim', 'qluv', 'moonwalk',
  'qompass-hold', 'radar', 'azimuth', 'current', 'qonfig', 'qudaz', 'qxet',
  'rose', 'beacon', 'qjp', 'vongola', 'bunker',
];

// The scalar head of a content file: a guide's own fields (slug,
// name, kind_line, repo_url, ready) all sit above the first
// [section]; the `name =` rows further down belong to individual
// configuration options, not to the guide itself.
function contentHead(file: string): Record<string, string> {
  const head = readFileSync(file, 'utf8').split(/^\[/m)[0];
  const fields: Record<string, string> = {};
  for (const m of head.matchAll(/^([a-z_]+)\s*=\s*"([^"]*)"/gm)) fields[m[1]] = m[2];
  const ready = head.match(/^ready\s*=\s*(true|false)/m);
  if (ready) fields.ready = ready[1];
  return fields;
}

// The ready entries of a content directory, keyed by slug — the same
// ready-only set build.rs compiles in.
function readyContent(dir: string): Map<string, Record<string, string>> {
  const out = new Map<string, Record<string, string>>();
  for (const f of readdirSync(dir)) {
    if (!f.endsWith('.toml')) continue;
    const fields = contentHead(join(dir, f));
    if (fields.ready === 'true' && fields.slug) out.set(fields.slug, fields);
  }
  return out;
}

test('(b) every /solutions/<slug> returns 200 with its name and version', async ({ page, request }) => {
  // The loop now runs to completion (it used to abort at the second
  // slug), walking 45 pages with a request and a load apiece, so it
  // gets real room: the per-assertion timeouts still catch a single
  // hung page, this budget only has to cover the whole crawl on a
  // loaded gate machine.
  test.setTimeout(600_000);
  // The repo root, from the config's directory (end2end/) or the
  // working directory, whichever actually holds the content tree.
  const root = [join(test.info().config.rootDir, '..'), process.cwd(), join(process.cwd(), '..')]
    .find((r) => { try { readdirSync(join(r, 'content', 'apps')); return true; } catch { return false; } })!;
  const guides = readyContent(join(root, 'content', 'apps'));
  const studies = readyContent(join(root, 'content', 'projects'));
  // The pinned surface table must match the dispatch data: a ready
  // guide for a solution slug serves the guide page, and a ready
  // study would shadow both the guide and the compass page.
  expect(
    SOLUTIONS.map((s) => s.slug).filter((slug) => guides.has(slug) && !studies.has(slug)),
    'guide-served slugs derived from content/apps disagree with GUIDE_SLUGS',
  ).toEqual(GUIDE_SLUGS);
  expect(
    SOLUTIONS.map((s) => s.slug).filter((slug) => studies.has(slug)),
    'a solution slug gained a ready study page; pin its surface in this test',
  ).toEqual([]);
  for (const s of SOLUTIONS) {
    const res = await request.get(`/solutions/${s.slug}`);
    expect(res.status(), s.slug).toBe(200);
    await page.goto(`/solutions/${s.slug}`);
    const version = page.locator('.study-meta a.cs-version');
    if (GUIDE_SLUGS.includes(s.slug)) {
      // The guide page renders the guide's own identity: its name as
      // heading and title, its kind line as the page bearing, its
      // repo as the source link. Its version link, where the compass
      // entry carries a version, is rendered from that same record.
      const guide = guides.get(s.slug)!;
      await expect(page, s.slug).toHaveTitle(`${guide.name} - Qompass AI`);
      await expect(page.locator('h1'), s.slug).toHaveText(guide.name);
      await expect(page.locator('.study-head .page-bearing'), s.slug).toHaveText(guide.kind_line);
      if (guide.repo_url) {
        await expect(page.locator(`.study-meta a[href="${guide.repo_url}"]`), s.slug)
          .toHaveText('Source on GitHub');
      }
      if (s.version === null) {
        await expect(version, s.slug).toHaveCount(0);
        await expect(page.locator('.project-article'), s.slug).not.toContainText('Version');
      } else {
        await expect(version, s.slug).toHaveText(s.version);
        await expect(version, s.slug).toHaveAttribute('href', s.versionHref!);
      }
    } else {
      await expect(page.locator('h1'), s.slug).toHaveText(s.name);
      if (s.version === null) {
        await expect(version, s.slug).toHaveCount(0);
        // The whole article, not just .study-meta: the quizzes page has none.
        await expect(page.locator('.project-article'), s.slug).not.toContainText('Version');
      } else {
        await expect(version, s.slug).toHaveText(s.version);
        await expect(version, s.slug).toHaveAttribute('href', s.versionHref!);
      }
    }
  }
});

test('(b) an unknown or malformed slug is off chart, never a solution page', async ({ page }) => {
  // (A dot-segment like %2e%2e is normalized away by the browser before
  // it reaches the route, so it is not a slug and is not tried here.)
  for (const slug of ['not-a-solution', 'Diver', 'blaze.nvim', 'rose-nvim-', '..%2fdiver', 'diver%00']) {
    await page.goto(`/solutions/${slug}`);
    await expect(page.locator('.cs-version'), slug).toHaveCount(0);
    await expect(page.locator('.study-meta'), slug).toHaveCount(0);
    const h1Texts = await page.locator('h1').allInnerTexts();
    expect(h1Texts.join(' '), slug).not.toMatch(/^(Diver|blaze\.nvim|Rose\.nvim)$/);
  }
});

test('(c) /solutions shows the four cardinal cards below the eight fleet entries', async ({ page }) => {
  await page.goto('/solutions');
  await expect(page.locator('.entry-list > .entry')).toHaveCount(8);
  const cards = page.locator('.cs-directory > .cs-group');
  await expect(cards).toHaveCount(4);
  await expect(cards.locator('h2')).toHaveText(['Flagship', 'Education', 'Platform', 'MCP']);
  const below = await page.evaluate(() => {
    const list = document.querySelector('.entry-list');
    const dir = document.querySelector('.cs-directory');
    return !!list && !!dir && (list.compareDocumentPosition(dir) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
  });
  expect(below).toBe(true);
  await expect(page.locator('.cs-status')).toHaveCount(0);
  expect(await page.locator('body').innerText()).not.toContain('In Progress');
});

test('(d) the hero canvas is present and the factory runs without errors', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(`console: ${m.text()}`); });
  await page.goto('/');
  const hero = page.locator('canvas#qompass-hero');
  await expect(hero).toBeAttached();
  const box = await hero.boundingBox();
  expect(box && box.width > 0 && box.height > 0).toBe(true);
  // Long enough for several station beats of the factory lap.
  await page.waitForTimeout(6_000);
  expect(errors).toEqual([]);
});

test('(e) the step-by-step explainer advances on a page reached by navigation', async ({ page }) => {
  // Reached by navigation, not by load: the Leptos router inserts
  // the explainer client-side, and the vendored stepper script must
  // enhance it on insertion. (The Fleet 1.0 bug bound only at page
  // load, leaving every routed-to page's stepper dead.)
  await page.goto('/solutions');
  // Let hydration settle so the click below is a client-side
  // navigation, not a full page load.
  await page.waitForLoadState('networkidle');
  await page.click('.cs-directory a.cs-solution[href="/solutions/phlow-mcp-server"]');
  await expect(page.locator('[data-stepper]')).toHaveCount(1);
  const count = page.locator('[data-stepper-count]');
  const total = Number((await count.innerText()).match(/of (\d+)/)?.[1]);
  expect(total).toBeGreaterThanOrEqual(3);
  const prev = page.locator('[data-stepper-prev]');
  const next = page.locator('[data-stepper-next]');
  await expect(count).toHaveText(`Step 1 of ${total}`);
  await expect(prev).toBeDisabled();
  // Next advances one step, and the panel follows the indicator.
  await next.click();
  await expect(count).toHaveText(`Step 2 of ${total}`);
  await expect(page.locator('[data-stepper-panel].is-active .stepper-title')).toHaveText('How it works');
  // A numbered marker jumps straight to the last step.
  await page.locator('button[data-stepper-marker]').nth(total - 1).click();
  await expect(count).toHaveText(`Step ${total} of ${total}`);
  await expect(next).toBeDisabled();
  // Prev steps back one.
  await prev.click();
  await expect(count).toHaveText(`Step ${total - 1} of ${total}`);
  // The slider scrubs back to the first step.
  await page.locator('[data-stepper-range]').evaluate((el) => {
    (el as HTMLInputElement).value = '0';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await expect(count).toHaveText(`Step 1 of ${total}`);
  await expect(prev).toBeDisabled();
});

test('(d) reduced motion: hero present, static, without errors', async ({ browser }) => {
  const context = await browser.newContext({ reducedMotion: 'reduce' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(`console: ${m.text()}`); });
  // The factory hero draws every texture procedurally; it fetches no
  // project marks, under reduced motion or otherwise.
  const marks: string[] = [];
  page.on('request', (r) => { if (r.url().includes('/img/projects/')) marks.push(new URL(r.url()).pathname); });
  await page.goto('/');
  await expect(page.locator('canvas#qompass-hero')).toBeAttached();
  await page.waitForTimeout(2_000);
  expect(errors).toEqual([]);
  expect(marks).toEqual([]);
  await context.close();
});

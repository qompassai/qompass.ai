# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: site.spec.ts >> /on-ai is a noindex meta-refresh onto /analysis, and nothing says On AI
- Location: end2end/tests/site.spec.ts:452:5

# Error details

```
Error: expect(received).toBe(expected) // Object.is equality

Expected: 200
Received: 404
```

# Test source

```ts
  354 |   const errors: string[] = [];
  355 |   page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
  356 |   page.on('console', (message) => {
  357 |     if (message.type() === 'error') {
  358 |       errors.push(`console: ${message.text()}`);
  359 |     }
  360 |   });
  361 |   await page.goto('/standards');
  362 |   await expect(page.getByRole('heading', { name: 'Standards' })).toBeVisible();
  363 |   await expect(page.locator('.ts-subhead')).toHaveText('The orders the work is done under.');
  364 |   await expect(page.locator('.ts-chapter')).toHaveCount(17);
  365 |   // A chapter expands in place (native details, no JS needed).
  366 |   const rust = page.locator('#chapter-rust');
  367 |   await expect(rust.locator('.ts-guide')).toBeHidden();
  368 |   await rust.locator('summary').click();
  369 |   await expect(rust.locator('.ts-guide')).toBeVisible();
  370 |   await expect(rust.locator('.ts-guide')).toContainText('Bound everything');
  371 |   // The full reference is a quiet standalone page linked from the chapter.
  372 |   await expect(rust.locator('.ts-ref-link a')).toHaveAttribute('href', '/standards/rust');
  373 |   await page.goto('/standards/rust');
  374 |   await expect(page.locator('.ts-guide')).toContainText('Tiger Style for Rust');
  375 |   await page.waitForLoadState('networkidle');
  376 |   expect(errors).toEqual([]);
  377 | });
  378 | 
  379 | test('privacy page is linked from the footer and states the policy', async ({ page }) => {
  380 |   const errors: string[] = [];
  381 |   page.on('pageerror', (err) => errors.push(`pageerror: ${err.message}`));
  382 |   await page.goto('/');
  383 |   const link = page.locator('.site-footer a[href="/privacy"]');
  384 |   await expect(link).toHaveCount(1);
  385 |   await link.click();
  386 |   await expect(page).toHaveURL(/\/privacy$/);
  387 |   await expect(page.getByRole('heading', { name: 'Privacy Policy' })).toBeVisible();
  388 |   await expect(page.locator('.prose')).toContainText('collects no personal data');
  389 |   await expect(page.locator('.prose')).toContainText('ai.qompass.lightshow');
  390 |   await expect(page.locator('.prose a[href="mailto:map@qompass.ai"]')).toHaveCount(1);
  391 |   expect(errors).toEqual([]);
  392 | });
  393 | 
  394 | // The flow: Standards (set) -> Analysis (weigh) -> Field Notes (learn),
  395 | // promoted into Research, which returns to revise the Standards.
  396 | const FLOW = [
  397 |   { route: '/standards', step: 'Step One — Set', prev: '/research', next: '/analysis' },
  398 |   { route: '/analysis', step: 'Step Two — Weigh', prev: '/standards', next: '/field-notes' },
  399 |   { route: '/field-notes', step: 'Step Three — Learn', prev: '/analysis', next: '/research' },
  400 |   { route: '/research', step: null, prev: '/field-notes', next: '/standards' },
  401 | ];
  402 | 
  403 | test('the nav carries the flow consecutively: Standards, Analysis, Field Notes', async ({ page }) => {
  404 |   await page.goto('/');
  405 |   const hrefs = await page
  406 |     .locator('.site-nav a')
  407 |     .evaluateAll((links) => links.map((a) => a.getAttribute('href')));
  408 |   const at = hrefs.indexOf('/standards');
  409 |   expect(at, hrefs.join(' ')).toBeGreaterThanOrEqual(0);
  410 |   expect(hrefs.slice(at, at + 3)).toEqual(['/standards', '/analysis', '/field-notes']);
  411 |   await expect(page.locator('.site-nav a[href="/analysis"]')).toHaveText('Analysis');
  412 |   await expect(page.locator('.site-nav a[href="/on-ai"]')).toHaveCount(0);
  413 | });
  414 | 
  415 | test('every flow page carries its step line and its prev/next links', async ({ page }) => {
  416 |   for (const { route, step, prev, next } of FLOW) {
  417 |     await page.goto(route);
  418 |     if (step) await expect(page.locator('.page-bearing').first(), route).toHaveText(step);
  419 |     const links = page.locator('.fn-flow-nav a');
  420 |     await expect(links, route).toHaveCount(2);
  421 |     await expect(links.first(), route).toHaveAttribute('href', prev);
  422 |     await expect(links.nth(1), route).toHaveAttribute('href', next);
  423 |   }
  424 |   // The diagram is framing: one on Analysis, one compact on Research,
  425 |   // and Analysis keeps exactly its four content figures.
  426 |   await page.goto('/analysis');
  427 |   await expect(page.locator('figure.flow-fig')).toHaveCount(1);
  428 |   await expect(page.locator('figure.fig')).toHaveCount(4);
  429 |   await page.goto('/research');
  430 |   await expect(page.locator('figure.flow-fig.flow-fig-compact')).toHaveCount(1);
  431 | });
  432 | 
  433 | test('every flow link resolves to a live page', async ({ page, request }) => {
  434 |   const flowLinks = ['/standards', '/analysis', '/field-notes', '/research']
  435 |     .map((href) => `.page a[href="${href}"]`)
  436 |     .join(', ');
  437 |   const seen = new Set<string>();
  438 |   for (const { route } of FLOW) {
  439 |     await page.goto(route);
  440 |     const hrefs = await page
  441 |       .locator(flowLinks)
  442 |       .evaluateAll((links) => links.map((a) => a.getAttribute('href') ?? ''));
  443 |     hrefs.forEach((h) => seen.add(h));
  444 |   }
  445 |   expect([...seen].sort()).toEqual(['/analysis', '/field-notes', '/research', '/standards']);
  446 |   for (const href of seen) {
  447 |     const res = await request.get(href);
  448 |     expect(res.status(), href).toBe(200);
  449 |   }
  450 | });
  451 | 
  452 | test('/on-ai is a noindex meta-refresh onto /analysis, and nothing says On AI', async ({ page, request }) => {
  453 |   const res = await request.get('/on-ai');
> 454 |   expect(res.status()).toBe(200);
      |                        ^ Error: expect(received).toBe(expected) // Object.is equality
  455 |   const body = await res.text();
  456 |   expect(body).toContain('<meta http-equiv="refresh" content="0; url=/analysis" />');
  457 |   expect(body).toContain('<link rel="canonical" href="https://qompass.ai/analysis" />');
  458 |   expect(body).toContain('<meta name="robots" content="noindex" />');
  459 |   expect(body).not.toContain('On AI');
  460 |   await page.goto('/on-ai');
  461 |   await expect(page).toHaveURL(/\/analysis\/?$/);
  462 |   await expect(page.getByRole('heading', { name: 'Analysis', exact: true })).toBeVisible();
  463 |   for (const route of ['/', '/analysis', '/standards', '/field-notes', '/research']) {
  464 |     await page.goto(route);
  465 |     expect(await page.title(), route).not.toContain('On AI');
  466 |     expect(await page.locator('body').innerText(), route).not.toContain('On AI');
  467 |   }
  468 | });
  469 | 
  470 | test('the flow pulse honors reduced motion; the static diagram stands alone', async ({ browser }) => {
  471 |   for (const reducedMotion of ['reduce', 'no-preference'] as const) {
  472 |     const context = await browser.newContext({ reducedMotion });
  473 |     const page = await context.newPage();
  474 |     await page.goto('/analysis');
  475 |     const fig = page.locator('figure.flow-fig');
  476 |     // The static parts carry the whole meaning: three nodes, the
  477 |     // Research peak, two arc legs, two base arrows.
  478 |     await expect(fig.locator('.fl-node')).toHaveCount(3);
  479 |     await expect(fig.locator('.fl-peak')).toHaveCount(1);
  480 |     await expect(fig.locator('.fl-arc')).toHaveCount(2);
  481 |     await expect(fig.locator('.fl-base')).toHaveCount(2);
  482 |     const pulses = await fig
  483 |       .locator('.fl-pulse')
  484 |       .evaluateAll((els) => els.map((el) => [getComputedStyle(el).animationName, getComputedStyle(el).opacity]));
  485 |     if (reducedMotion === 'reduce') {
  486 |       expect(pulses).toEqual([
  487 |         ['none', '0'],
  488 |         ['none', '0'],
  489 |       ]);
  490 |     } else {
  491 |       expect(pulses.map(([name]) => name)).toEqual(['fl-base', 'fl-arc']);
  492 |     }
  493 |     await context.close();
  494 |   }
  495 | });
  496 | 
```
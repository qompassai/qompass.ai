# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: site.spec.ts >> security headers are set on every route
- Location: end2end/tests/site.spec.ts:208:5

# Error details

```
Error: /contact

expect(received).toBe(expected) // Object.is equality

Expected: 200
Received: 404
```

# Test source

```ts
  111 |     expect(box).not.toBeNull();
  112 |     expect(box!.width).toBeGreaterThan(200);
  113 |     expect(box!.height).toBeGreaterThan(60);
  114 |   }
  115 |   // The stack diagram (second figure) carries all five layers as SVG text.
  116 |   const stackText = await page.locator('figure.fig').nth(1).locator('svg:visible').textContent();
  117 |   for (const layer of ['Models', 'Tools — MCP', 'Agent-to-agent — A2A', 'Payments — AP2', 'Governance']) {
  118 |     expect(stackText).toContain(layer);
  119 |   }
  120 |   // Filter interaction: Law & Policy only.
  121 |   await page.locator('.tl-filter[data-filter="law"]').click();
  122 |   await expect(page.locator('.tl-entry[data-track="law"]').first()).toBeVisible();
  123 |   await expect(page.locator('.tl-entry[data-track="models"]').first()).toBeHidden();
  124 |   await expect(page.locator('.tl-entry[data-track="protocols"]').first()).toBeHidden();
  125 |   await page.locator('.tl-filter[data-filter="all"]').click();
  126 |   await expect(page.locator('.tl-entry[data-track="models"]').first()).toBeVisible();
  127 |   await page.waitForLoadState('networkidle');
  128 |   expect(errors).toEqual([]);
  129 | });
  130 | 
  131 | test('analysis diagrams stay legible at phone width', async ({ page }) => {
  132 |   const errors: string[] = [];
  133 |   page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
  134 |   page.on('console', (message) => {
  135 |     if (message.type() === 'error') {
  136 |       errors.push(`console: ${message.text()}`);
  137 |     }
  138 |   });
  139 |   await page.setViewportSize({ width: 390, height: 844 });
  140 |   await page.goto('/analysis');
  141 |   // Narrow variants swap in: still exactly four visible diagram SVGs.
  142 |   await expect(page.locator('figure.fig svg:visible')).toHaveCount(4);
  143 |   const overflow = await page.evaluate(
  144 |     () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  145 |   );
  146 |   expect(overflow).toBeLessThanOrEqual(0);
  147 |   // Effective label size: authored font size scaled by the rendered
  148 |   // width over viewBox width must stay at reading size on the phone.
  149 |   const minEffective = await page.evaluate(() => {
  150 |     let min = Number.POSITIVE_INFINITY;
  151 |     document.querySelectorAll<SVGSVGElement>('figure.fig svg, figure.flow-fig svg').forEach((svg) => {
  152 |       const rendered = svg.getBoundingClientRect().width;
  153 |       if (rendered === 0) return;
  154 |       const scale = rendered / svg.viewBox.baseVal.width;
  155 |       svg.querySelectorAll('text').forEach((t) => {
  156 |         const size = parseFloat(getComputedStyle(t).fontSize);
  157 |         min = Math.min(min, size * scale);
  158 |       });
  159 |     });
  160 |     return min;
  161 |   });
  162 |   expect(minEffective).toBeGreaterThanOrEqual(10.8);
  163 |   expect(errors).toEqual([]);
  164 | });
  165 | 
  166 | test('about page closes with the Phaedrus coda', async ({ page }) => {
  167 |   const errors: string[] = [];
  168 |   page.on('pageerror', (err) => errors.push(err.message));
  169 |   page.on('console', (msg) => {
  170 |     if (msg.type() === 'error') errors.push(msg.text());
  171 |   });
  172 |   await page.goto('/about');
  173 |   await expect(page).toHaveTitle(/About/);
  174 |   const coda = page.locator('.cv-coda');
  175 |   await expect(coda).toBeVisible();
  176 |   await expect(coda.locator('.page-bearing')).toHaveText('OFF THE CHART');
  177 |   const img = coda.locator('.phaedrus-img');
  178 |   await img.scrollIntoViewIfNeeded();
  179 |   await expect(img).toBeVisible();
  180 |   await expect
  181 |     .poll(async () => img.evaluate((el: HTMLImageElement) => el.naturalWidth))
  182 |     .toBeGreaterThan(0);
  183 |   await expect(coda.locator('.phaedrus-name')).toContainText('Phaedrus');
  184 |   await expect(coda.locator('.phaedrus-name')).toContainText('Milwaukee-Eight 117');
  185 |   await expect(coda.locator('.phaedrus-ring')).toHaveCount(1);
  186 |   await expect(coda.locator('.phaedrus-route path')).toHaveCount(1);
  187 |   const anim = await coda
  188 |     .locator('.phaedrus-ring')
  189 |     .evaluate((el) => getComputedStyle(el).animationName);
  190 |   expect(anim).toContain('phaedrus-spin');
  191 |   expect(errors).toEqual([]);
  192 | });
  193 | 
  194 | const ALL_ROUTES = [
  195 |   '/',
  196 |   '/research',
  197 |   '/solutions',
  198 |   '/solutions/phlow',
  199 |   '/analysis',
  200 |   '/standards',
  201 |   '/standards/rust',
  202 |   '/standards/lua',
  203 |   '/about',
  204 |   '/contact',
  205 |   '/privacy',
  206 | ];
  207 | 
  208 | test('security headers are set on every route', async ({ request }) => {
  209 |   for (const route of ALL_ROUTES) {
  210 |     const res = await request.get(route);
> 211 |     expect(res.status(), route).toBe(200);
      |                                 ^ Error: /contact
  212 |     const h = res.headers();
  213 |     expect(h['strict-transport-security'], route).toContain('max-age=31536000');
  214 |     expect(h['x-content-type-options'], route).toBe('nosniff');
  215 |     expect(h['x-frame-options'], route).toBe('DENY');
  216 |     expect(h['referrer-policy'], route).toBe('strict-origin-when-cross-origin');
  217 |     expect(h['cross-origin-opener-policy'], route).toBe('same-origin');
  218 |     expect(h['cross-origin-resource-policy'], route).toBe('same-origin');
  219 |     expect(h['permissions-policy'], route).toContain('camera=()');
  220 |     expect(h['permissions-policy'], route).toContain('interest-cohort=()');
  221 |     const csp = h['content-security-policy'] ?? '';
  222 |     for (const directive of [
  223 |       "default-src 'self'",
  224 |       "object-src 'none'",
  225 |       "base-uri 'self'",
  226 |       "form-action 'self'",
  227 |       "frame-ancestors 'none'",
  228 |       "img-src 'self' data:",
  229 |       "font-src 'self'",
  230 |       "connect-src 'self' https://pub.orcid.org",
  231 |     ]) {
  232 |       expect(csp, `${route}: ${directive}`).toContain(directive);
  233 |     }
  234 |     // Script injection stays impossible: the script-src directive itself
  235 |     // carries no unsafe-* escape hatches (style attributes are the one
  236 |     // scoped exception, and they live in style-src-attr, not here).
  237 |     const scriptSrc = csp
  238 |       .split(';')
  239 |       .map((s) => s.trim())
  240 |       .find((s) => s.startsWith('script-src'));
  241 |     expect(scriptSrc, route).toBeDefined();
  242 |     // Quoted tokens: 'wasm-unsafe-eval' is present on evidence and must
  243 |     // not trip these — the bare 'unsafe-eval'/'unsafe-inline' sources are
  244 |     // what is forbidden.
  245 |     expect(scriptSrc, route).not.toContain("'unsafe-inline'");
  246 |     expect(scriptSrc, route).not.toContain("'unsafe-eval'");
  247 |   }
  248 | });
  249 | 
  250 | test('no CSP violations on any route, including interactions', async ({ page }) => {
  251 |   const violations: string[] = [];
  252 |   const pageErrors: string[] = [];
  253 |   let where = '';
  254 |   page.on('console', (message) => {
  255 |     if (message.type() === 'error' && /content security policy/i.test(message.text())) {
  256 |       violations.push(`${where}: ${message.text()}`);
  257 |     }
  258 |   });
  259 |   page.on('pageerror', (error) => pageErrors.push(`${where}: ${error.message}`));
  260 |   await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
  261 | 
  262 |   const sweep = async (route: string, interact?: () => Promise<void>) => {
  263 |     where = route;
  264 |     await page.goto(route);
  265 |     await page.waitForLoadState('networkidle');
  266 |     if (interact) await interact();
  267 |     await page.waitForLoadState('networkidle');
  268 |   };
  269 | 
  270 |   await sweep('/', async () => {
  271 |     // Quickstart is hydration-driven: the active chip moving proves the
  272 |     // WASM bundle instantiated and hydrated under the CSP.
  273 |     const chips = page.locator('.qs-chip');
  274 |     await chips.nth(1).click();
  275 |     await expect(chips.nth(1)).toHaveClass(/qs-chip-active/);
  276 |     await page.locator('.qs-copy').click();
  277 |     await expect(page.locator('#qompass-hero')).toBeAttached();
  278 |   });
  279 |   await sweep('/research', async () => {
  280 |     // The ORCID software list refreshes from pub.orcid.org (connect-src).
  281 |     await page.waitForTimeout(2000);
  282 |     await expect(page.locator('#orcid-software')).toBeAttached();
  283 |   });
  284 |   await sweep('/solutions');
  285 |   await sweep('/solutions/phlow', async () => {
  286 |     const slider = page.locator('.ix-slider');
  287 |     await slider.fill('2');
  288 |     await expect(page.locator('[data-ix="success"]')).toHaveText('0.774 ± 0.006');
  289 |     await slider.fill('0');
  290 |     await page.locator('[data-ix="noise"]').check();
  291 |   });
  292 |   await sweep('/analysis', async () => {
  293 |     await page.locator('.tl-filter[data-filter="law"]').click();
  294 |     await page.locator('.tl-filter[data-filter="all"]').click();
  295 |   });
  296 |   await sweep('/standards', async () => {
  297 |     await page.locator('#chapter-rust summary').click();
  298 |     await expect(page.locator('#chapter-rust .ts-guide')).toBeVisible();
  299 |   });
  300 |   await sweep('/standards/rust');
  301 |   await sweep('/standards/lua');
  302 |   await sweep('/about', async () => {
  303 |     await page.locator('.cv-coda').scrollIntoViewIfNeeded();
  304 |   });
  305 |   await sweep('/contact');
  306 | 
  307 |   expect(violations).toEqual([]);
  308 |   expect(pageErrors).toEqual([]);
  309 | });
  310 | 
  311 | test('phlow explorer passes data to the DOM only as text', async ({ page }) => {
```
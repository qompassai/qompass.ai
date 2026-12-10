// Static server for the prerendered site (dist/), started by
// playwright.config.ts as a webServer alongside the cargo-leptos dev
// server on :3000.
//
// Why this exists: several site addresses are prerender redirect stubs
// (scripts/prerender.sh write_redirect — /contact, /on-ai, /cv,
// /projects, /tiger-style, /field-service, …). They exist only as
// files in dist/; the dev server has no route for them and 404s, while
// production serves the stubs. Tests that fetch a stub address
// therefore run against this server (the production serving shape)
// instead of the dev server. Everything else in the suite keeps
// running against the dev server.
//
// The dist tree is built with the tree's own prerender path
// (scripts/prerender.sh) the first time this server starts with no
// dist/ present; delete dist/ (or restart with a fresh tree) to force
// a rebuild. prerender.sh starts the site binary on :3000 to scrape
// it — under `cargo leptos end-to-end` the dev server already holds
// :3000 and serves the same routes, so the scrape runs against it.
//
// Responses carry the production security headers, copied verbatim
// from deploy/Caddyfile (the edge's source of truth, mirrored by the
// SSR server in src/main.rs) — KEEP THE VALUES IN SYNC with both.
// That is what lets the security-headers test assert the full header
// set on stub routes exactly as it does on dev-server routes: the
// production edge sets these headers on every response, stubs
// included, so the test server must too.

import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const DIST = join(ROOT, 'dist');
const PORT = 3002;

if (!existsSync(join(DIST, 'index.html'))) {
  console.log('serve-dist: no dist/ yet — running scripts/prerender.sh');
  execFileSync('bash', [join(ROOT, 'scripts', 'prerender.sh')], {
    cwd: ROOT,
    stdio: 'inherit',
  });
}

const CONTENT_SECURITY_POLICY =
  "default-src 'self'; script-src 'self' 'wasm-unsafe-eval' " +
  "'sha256-wPIO+TI8cXP4Sh8ke0MT/MJalUobgfA9G1qLB/rr89Q=' " +
  "'sha256-2e+rGxtst+bbxdLf6Dp32aL0uyPdikvr0awq53hVU58=' " +
  "'sha256-PEoA+SZ6ZbFCusLsUEMftpXvTp6Abhw9kvgQnCC8l3U=' " +
  "'sha256-47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU='; " +
  "object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'; " +
  "img-src 'self' data:; font-src 'self'; style-src 'self'; style-src-elem 'self'; " +
  "style-src-attr 'unsafe-inline'; connect-src 'self' https://pub.orcid.org; " +
  "worker-src 'self'; manifest-src 'self'";

const SECURITY_HEADERS = {
  'content-security-policy': CONTENT_SECURITY_POLICY,
  'cross-origin-opener-policy': 'same-origin',
  'cross-origin-resource-policy': 'same-origin',
  'permissions-policy':
    'camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()',
  'referrer-policy': 'strict-origin-when-cross-origin',
  'strict-transport-security': 'max-age=31536000; includeSubDomains',
  'x-content-type-options': 'nosniff',
  'x-frame-options': 'DENY',
};

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.wasm': 'application/wasm',
  '.css': 'text/css',
  '.json': 'application/json',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.webp': 'image/webp',
  '.gif': 'image/gif',
  '.avif': 'image/avif',
  '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml',
};

const server = createServer((req, res) => {
  const url = new URL(req.url, `http://127.0.0.1:${PORT}`);
  let path = normalize(decodeURIComponent(url.pathname)).replace(/^[/\\]+/, '');
  let file = join(DIST, path);
  if (file !== DIST && !file.startsWith(DIST + sep)) {
    res.writeHead(403, SECURITY_HEADERS);
    res.end();
    return;
  }
  if (existsSync(file) && statSync(file).isDirectory()) {
    file = join(file, 'index.html');
  } else if (existsSync(`${file}.html`)) {
    file = `${file}.html`;
  }
  if (!existsSync(file) || !statSync(file).isFile()) {
    res.writeHead(404, { ...SECURITY_HEADERS, 'content-type': 'text/plain; charset=utf-8' });
    res.end('not found');
    return;
  }
  const body = readFileSync(file);
  res.writeHead(200, {
    ...SECURITY_HEADERS,
    'content-type': MIME[extname(file)] ?? 'application/octet-stream',
    'content-length': body.length,
  });
  res.end(req.method === 'HEAD' ? undefined : body);
});

server.listen(PORT, '127.0.0.1', () => {
  console.log(`serve-dist: dist/ on http://127.0.0.1:${PORT}`);
});

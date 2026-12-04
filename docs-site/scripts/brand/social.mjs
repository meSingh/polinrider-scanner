// Renders the site's social preview, public/social-preview.jpg, and the
// README's banner, docs/img/readme-banner.png, in headless Chrome (macOS
// path; set CHROME to override). Both match the site and the page cards
// (src/pages/og/[...slug].astro): a dark bar with the logo and the Active
// threat tag, the headline on the cream ground, the three places it cleans
// in one box. The preview adds the domain at the bottom; the banner is
// shorter, has rounded corners on a transparent page and is drawn at 2x.
//
//   node scripts/brand/social.mjs                 # the social preview
//   node scripts/brand/social.mjs banner          # the README banner (run from docs-site)
import { spawn } from 'node:child_process';
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const banner = process.argv[2] === 'banner';
const out = banner ? '../docs/img/readme-banner.png' : process.argv[2] ?? 'public/social-preview.jpg';
const W = banner ? 1280 : 1200;
const H = banner ? 500 : 630;
const scale = banner ? 2 : 1;
const font = resolve('src/assets/fonts/geist-variable.woff2');
const logo = readFileSync('src/assets/brand/logo-dark.svg', 'utf8').replace(/ role="img" aria-label="[^"]*"/, '');
const icon = (paths) =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${paths}</svg>`;
// The three places it cleans, with the site's own icons (src/components/Icon.astro).
const places = [
  ['computer', '<rect x="3" y="4" width="18" height="12" rx="1.5"/><path d="M8 20h8M12 16v4"/>'],
  ['GitHub account', '<circle cx="12" cy="8" r="4"/><path d="M4.5 20a7.5 7.5 0 0 1 15 0"/>'],
  ['GitHub organisation', '<rect x="4" y="3" width="16" height="18" rx="1.5"/><path d="M9 7h1M14 7h1M9 11h1M14 11h1M9 15h1M14 15h1M10 21v-3h4v3"/>'],
];

const html = `<!doctype html><html><head><meta charset="utf-8"><style>
@font-face { font-family: Geist; src: url('file://${font}') format('woff2'); font-weight: 100 900; }
* { box-sizing: border-box; }
body { margin: 0; }
p { margin: 0; }
.c { display: flex; flex-direction: column; width: ${W}px; height: ${H}px; overflow: hidden; background: #f5efe4; color: #1b1714; font-family: Geist, system-ui, sans-serif; }
.bar { display: flex; flex: none; align-items: center; justify-content: space-between; height: 96px; padding: 0 72px; background: #1b1714; }
.bar svg { flex: none; width: 334px; height: 42px; }
.tag { display: inline-flex; align-items: center; gap: 12px; color: #f5efe4; font-size: 20px; font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; }
.tag i { width: 12px; height: 12px; border-radius: 50%; background: #f2594b; }
.mid { display: flex; flex: 1; flex-direction: column; justify-content: center; gap: 16px; padding: 0 72px; }
.eyebrow { color: #1d5a44; font-size: 21px; font-weight: 650; letter-spacing: 0.08em; text-transform: uppercase; }
.h { font-weight: 750; text-wrap: balance; }
.home-h { font-size: 84px; letter-spacing: -0.04em; line-height: 1.02; }
.h span { display: block; color: #1d5a44; }
.places { display: grid; flex: none; grid-template-columns: repeat(3, minmax(0, 1fr)); margin: 0 72px 30px; padding: 0; overflow: hidden; border: 1.5px solid #c9bca8; border-radius: 16px; background: #fbf7ef; list-style: none; }
.places li { display: flex; align-items: center; gap: 16px; padding: 16px 22px; font-size: 24px; font-weight: 650; letter-spacing: -0.015em; line-height: 1.2; white-space: nowrap; }
.places li + li { border-left: 1.5px solid #e0d6c5; }
.places small { display: block; color: #675c50; font-size: 17px; font-weight: 500; letter-spacing: 0; }
.pi { display: grid; flex: none; place-items: center; width: 48px; height: 48px; border-radius: 10px; background: #1b1714; color: #f5efe4; }
.pi svg { width: 26px; height: 26px; }
.foot { display: flex; flex: none; align-items: baseline; justify-content: space-between; margin: 0 72px; padding: 22px 0 30px; border-top: 1.5px solid #e0d6c5; color: #675c50; font-size: 24px; font-weight: 500; }
.foot b { color: #1b1714; font-weight: 650; }
</style></head><body><div class="c">
<div class="bar">${logo}<span class="tag"><i></i>Active threat</span></div>
<div class="mid">
  <p class="eyebrow">Free, open source scanner and cleaner</p>
  <p class="h home-h">Find PolinRider malware. <span>Remove it safely.</span></p>
</div>
<ul class="places">${places.map(([name, p]) => `<li><span class="pi">${icon(p)}</span><span><small>From your</small>${name}</span></li>`).join('')}</ul>
<p class="foot"><b>polinriderscanner.com</b><span>macOS, Windows and Linux</span></p>
</div></body></html>`;

// The banner: the preview without its footer, shorter, as a rounded card.
const bannerHtml = `<!doctype html><html><head><meta charset="utf-8"><style>
@font-face { font-family: Geist; src: url('file://${font}') format('woff2'); font-weight: 100 900; }
* { box-sizing: border-box; }
html, body { margin: 0; background: transparent; }
p { margin: 0; }
.c { display: flex; flex-direction: column; width: ${W}px; height: ${H}px; overflow: hidden; border-radius: 20px; background: #f5efe4; color: #1b1714; font-family: Geist, system-ui, sans-serif; }
.bar { display: flex; flex: none; align-items: center; justify-content: space-between; height: 88px; padding: 0 64px; background: #1b1714; }
.bar svg { flex: none; width: 318px; height: 40px; }
.tag { display: inline-flex; align-items: center; gap: 12px; color: #f5efe4; font-size: 19px; font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; }
.tag i { width: 12px; height: 12px; border-radius: 50%; background: #f2594b; }
.mid { display: flex; flex: 1; flex-direction: column; justify-content: center; gap: 14px; padding: 0 64px; }
.eyebrow { color: #1d5a44; font-size: 20px; font-weight: 650; letter-spacing: 0.08em; text-transform: uppercase; }
.h { font-size: 76px; font-weight: 750; letter-spacing: -0.04em; line-height: 1.02; }
.h span { display: block; color: #1d5a44; }
.places { display: grid; flex: none; grid-template-columns: repeat(3, minmax(0, 1fr)); margin: 0 64px 40px; padding: 0; overflow: hidden; border: 1.5px solid #c9bca8; border-radius: 16px; background: #fbf7ef; list-style: none; }
.places li { display: flex; align-items: center; gap: 16px; padding: 16px 22px; font-size: 25px; font-weight: 650; letter-spacing: -0.015em; line-height: 1.2; white-space: nowrap; }
.places li + li { border-left: 1.5px solid #e0d6c5; }
.places small { display: block; color: #675c50; font-size: 18px; font-weight: 500; letter-spacing: 0; }
.pi { display: grid; flex: none; place-items: center; width: 50px; height: 50px; border-radius: 10px; background: #1b1714; color: #f5efe4; }
.pi svg { width: 27px; height: 27px; }
</style></head><body><div class="c">
<div class="bar">${logo}<span class="tag"><i></i>Active threat</span></div>
<div class="mid">
  <p class="eyebrow">Free, open source scanner and cleaner</p>
  <p class="h">Find PolinRider malware. <span>Remove it safely.</span></p>
</div>
<ul class="places">${places.map(([name, p]) => `<li><span class="pi">${icon(p)}</span><span><small>From your</small>${name}</span></li>`).join('')}</ul>
</div></body></html>`;

const chromePath = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const port = 9344;
const chrome = spawn(chromePath, ['--headless=new', `--remote-debugging-port=${port}`, '--hide-scrollbars', '--allow-file-access-from-files', `--user-data-dir=${mkdtempSync(join(tmpdir(), 'social-'))}`, 'about:blank'], { stdio: 'ignore' });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let target;
for (let i = 0; i < 50 && !target; i++) {
  await sleep(200);
  try { target = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page'); } catch {}
}
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0;
const waiting = new Map();
ws.onmessage = (m) => { const d = JSON.parse(m.data); if (waiting.has(d.id)) { waiting.get(d.id)(d); waiting.delete(d.id); } };
const send = (method, params = {}) => new Promise((r) => { const i = ++id; waiting.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const file = join(mkdtempSync(join(tmpdir(), 'social-html-')), 'card.html');
writeFileSync(file, banner ? bannerHtml : html);
await send('Page.enable');
await send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: scale, mobile: false });
// A transparent page, so the banner's rounded corners stay transparent.
if (banner) await send('Emulation.setDefaultBackgroundColorOverride', { color: { r: 0, g: 0, b: 0, a: 0 } });
await send('Page.navigate', { url: `file://${file}` });
await sleep(800);
await send('Runtime.evaluate', { expression: 'document.fonts.ready', awaitPromise: true });
const jpg = out.endsWith('.jpg');
const shot = await send('Page.captureScreenshot', { format: jpg ? 'jpeg' : 'png', ...(jpg ? { quality: 90 } : {}), clip: { x: 0, y: 0, width: W, height: H, scale: 1 } });
writeFileSync(out, Buffer.from(shot.result.data, 'base64'));
console.log(`${out}: ${W * scale}x${H * scale}`);
ws.close();
chrome.kill();

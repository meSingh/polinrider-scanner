// The licence notices of what this site ships to a browser: Astro's page
// scripts, Pagefind's search (its script, WebAssembly and index format),
// Shiki's code colours, the GitHub mark from Primer Octicons, four icons from
// Phosphor Icons, the Geist typeface, the Cookie typeface of the Buy me a
// coffee button and, while analytics is on, PostHog's script. The code is
// MIT licensed (PostHog's Apache-2.0 and MIT), and both licences ask that the
// notice travel with copies of the software. Geist and Cookie are under the
// SIL Open Font License 1.1, which asks the same of its notice
// and licence. This page is that copy, served at
// /third-party-notices.txt under the site base. The code's notices are read
// from the installed packages at build time, so they follow every upgrade
// without anyone editing them. Geist's is the OFL.txt that came with the font
// files, kept beside them in src/assets/fonts/.
import type { APIRoute } from 'astro';
import { readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { ANALYTICS_ON } from '../siteConfig.mjs';

// posthog-js only while analytics is on: a build without a key ships none of it.
const packages = ['astro', 'pagefind', 'shiki', '@shikijs/themes', ...(ANALYTICS_ON ? ['posthog-js'] : [])];

const notice = (name: string) => {
  const dir = join(process.cwd(), 'node_modules', name);
  const pkg = JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8'));
  const file = ['LICENSE', 'LICENSE.md', 'LICENSE.txt', 'license', 'license.md']
    .map((f) => join(dir, f))
    .find((f) => statSync(f, { throwIfNoEntry: false })?.isFile());
  const text = file
    ? readFileSync(file, 'utf8').trim()
    : `Licence: ${pkg.license}, as declared in the package's package.json. The ` +
      'package publishes no licence file or copyright line.';
  return `${name} ${pkg.version}\n${'-'.repeat(name.length + pkg.version.length + 1)}\n\n${text}`;
};

// The GitHub mark in the top bar: mark-github-16 from Primer Octicons, with
// the licence that came with it, kept in src/assets/octicons/.
const octicons = () => {
  const text = readFileSync(join(process.cwd(), 'src/assets/octicons/LICENSE'), 'utf8').trim();
  const head = 'Primer Octicons (the GitHub mark), github.com/primer/octicons';
  return `${head}\n${'-'.repeat(head.length)}\n\n${text}`;
};

// The four icons under the home hero and the header's coffee cup: bold icons from Phosphor Icons
// (@phosphor-icons/core 2.1.1), with the licence that came with them, kept in
// src/assets/phosphor/.
const phosphor = () => {
  const text = readFileSync(join(process.cwd(), 'src/assets/phosphor/LICENSE'), 'utf8').trim();
  const head = 'Phosphor Icons 2.1.1 (five icons: four on the home page, one in the header), github.com/phosphor-icons/core';
  return `${head}\n${'-'.repeat(head.length)}\n\n${text}`;
};

// Geist, self-hosted from the vercel/geist-font repository at tag v1.8.1
// (fonts/Geist/webfonts, the two variable-weight files).
const geist = () => {
  const text = readFileSync(join(process.cwd(), 'src/assets/fonts/OFL.txt'), 'utf8').trim();
  const head = 'Geist typeface 1.8.1';
  return `${head}\n${'-'.repeat(head.length)}\n\n${text}`;
};

// Cookie, the script face of the Buy me a coffee button, self-hosted from
// Google Fonts (version 1.0, the latin subset), with its OFL.txt from the
// google/fonts repository, kept in src/assets/fonts/cookie/.
const cookie = () => {
  const text = readFileSync(join(process.cwd(), 'src/assets/fonts/cookie/OFL.txt'), 'utf8').trim();
  const head = 'Cookie typeface 1.0 (the Buy me a coffee button), fonts.google.com/specimen/Cookie';
  return `${head}\n${'-'.repeat(head.length)}\n\n${text}`;
};

// The cup on the Buy me a coffee buttons: Buy Me a Coffee's own logo, served
// by them as a widget asset and kept in src/assets/bmc/. It is their
// trademark, not open source; it is used only to link to the project's page.
const bmc =
  'Buy Me a Coffee cup logo\n------------------------\n\n' +
  "The cup on the Buy me a coffee buttons is Buy Me a Coffee's logo and trademark, used to link to\n" +
  "this project's page on Buy Me a Coffee. It is not covered by this site's licence.";

export const GET: APIRoute = () =>
  new Response(
    'Third-party software in this site\n' +
      '=================================\n\n' +
      'This site is built with the following open source software, parts of which\n' +
      'are served with every page. Their licence notices follow.\n\n' +
      [...packages.map(notice), geist(), cookie(), octicons(), phosphor(), bmc].join('\n\n\n') +
      '\n',
    { headers: { 'Content-Type': 'text/plain; charset=utf-8' } },
  );

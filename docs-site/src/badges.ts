// The project's trust badges: the same ones the README carries, in their
// original form, because a reader who knows GitHub knows them at a glance.
// Each image is fetched when the site is built and set into the page, so a
// visitor's browser loads nothing from GitHub, shields.io or any other
// site. The Docs workflow builds the site every day, so the live ones (CI,
// Semgrep, the OpenSSF Scorecard score, downloads) stay current (docs.yml).
//
// A badge whose image could not be fetched is left out. Downloads is
// people's release downloads in the last 30 logged days, from the traffic
// branch (reach/last-30-days.json, written daily by .github/scripts/reach.py,
// ADR-0074). It shows only when that file was read, covers at least four
// weeks and ends under a week ago: there is no fallback number.
import { REPO_URL } from './siteConfig.mjs';

export interface Badge {
  label: string;
  alt: string;
  href?: string;
  /** The badge itself, as a data: address. */
  src: string;
  width: number;
  height: number;
}

const repo = 'meSingh/polinrider-scanner';
const shield = (path: string) => `https://img.shields.io/${path}`;

async function get(url: string) {
  try {
    const res = await fetch(url, { signal: AbortSignal.timeout(8000) });
    return res.ok ? res : undefined;
  } catch {
    return undefined;
  }
}

/** The first of `urls` that answers with an SVG. */
async function badge(label: string, alt: string, href: string | undefined, urls: string[]): Promise<Badge | undefined> {
  for (const url of urls) {
    const svg = await (await get(url))?.text();
    const size = svg?.match(/<svg[^>]*\swidth="([\d.]+)"[^>]*\sheight="([\d.]+)"/);
    if (!svg || !size) continue;
    return {
      label,
      alt,
      href,
      src: `data:image/svg+xml;base64,${Buffer.from(svg).toString('base64')}`,
      width: Number(size[1]),
      height: Number(size[2]),
    };
  }
  return undefined;
}

// GitHub's own workflow badge first; shields.io's reading of the same run
// where GitHub's is not served.
const workflow = (file: string, name: string) =>
  badge(name, `${name}: latest run on main`, `${REPO_URL}/actions/workflows/${file}`, [
    `${REPO_URL}/actions/workflows/${file}/badge.svg`,
    shield(`github/actions/workflow/status/${repo}/${file}?branch=main&label=${encodeURIComponent(name)}`),
  ]);

// REACH_URL overrides where the downloads file is read from, for a local build.
const REACH_URL = process.env.REACH_URL ?? `https://raw.githubusercontent.com/${repo}/traffic/reach/last-30-days.json`;

async function downloads(): Promise<Badge | undefined> {
  const data = await (await get(REACH_URL))?.json().catch(() => undefined);
  const { days, downloads: n, to } = data ?? {};
  if (typeof n !== 'number' || typeof days !== 'number' || typeof to !== 'string') return undefined;
  const age = (Date.now() - Date.parse(`${to}T00:00:00Z`)) / 86_400_000;
  if (days < 28 || days > 30 || !(age >= 0 && age < 7)) return undefined;
  const label = `downloads (${days} days)`;
  const value = n.toLocaleString('en-US');
  return badge('Downloads', `${value} downloads in the last ${days} days`, `${REPO_URL}/releases`, [
    shield(`badge/${encodeURIComponent(label)}-${encodeURIComponent(value)}-blue.svg`),
  ]);
}

let cached: Promise<Badge[]> | undefined;

/** Fetched once per build, however many pages show them. */
export function badges(): Promise<Badge[]> {
  cached ??= (async () => {
    const all = await Promise.all([
      workflow('ci.yml', 'CI'),
      workflow('semgrep.yml', 'Semgrep'),
      badge('OpenSSF Scorecard', 'OpenSSF Scorecard score', `https://scorecard.dev/viewer/?uri=github.com/${repo}`, [
        `https://api.scorecard.dev/projects/github.com/${repo}/badge`,
      ]),
      downloads(),
      badge('Commits', 'Commits are signed', `${REPO_URL}/commits/main`, [shield('badge/commits-signed-success.svg')]),
      badge('Releases', 'Releases carry build provenance', `${REPO_URL}/releases/latest`, [
        shield('badge/releases-attested%20provenance-success.svg'),
      ]),
      badge('License', 'License: MIT', `${REPO_URL}/blob/main/LICENSE`, [shield('badge/license-MIT-blue.svg')]),
      badge('Built with', 'One binary, written in Rust', undefined, [shield('badge/built%20with-rust-dea584.svg')]),
      badge('Runtime dependencies', 'Zero runtime dependencies', undefined, [shield('badge/runtime%20deps-0-brightgreen.svg')]),
      badge('Platforms', 'macOS, Linux, Windows', undefined, [
        shield('badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey.svg'),
      ]),
    ]);
    return all.filter((b): b is Badge => Boolean(b));
  })();
  return cached;
}

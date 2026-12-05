// The project's trust signals, read when the site is built so a visitor's
// browser loads nothing from GitHub, shields.io or any other site. The Docs
// workflow builds the site every day, so the live ones (CI, Semgrep, the
// OpenSSF Scorecard score, the usage number) stay current (docs.yml).
//
// - badges(): the images the README carries, in their original form, for
//   the footer. One whose image could not be fetched is left out.
// - checks(): the same facts as plain values, for the home page's own
//   chips. A live one that could not be read is left out.
// - usage(): downloads and clones by others in the last 30 logged days,
//   from the traffic branch (reach/last-30-days.json, written daily by
//   .github/scripts/reach.py, ADR-0074). It is given only when that file
//   was read, covers at least four weeks and ends under a week ago: there
//   is no fallback number.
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

// REACH_URL overrides where the usage file is read from, for a local build.
const REACH_URL = process.env.REACH_URL ?? `https://raw.githubusercontent.com/${repo}/traffic/reach/last-30-days.json`;

export interface Usage {
  /** Release downloads plus clones by others. */
  total: number;
  days: number;
}

let counted: Promise<Usage | undefined> | undefined;

export function usage(): Promise<Usage | undefined> {
  counted ??= (async () => {
    const data = await (await get(REACH_URL))?.json().catch(() => undefined);
    const { days, total, to } = data ?? {};
    if (typeof total !== 'number' || typeof days !== 'number' || typeof to !== 'string') return undefined;
    const age = (Date.now() - Date.parse(`${to}T00:00:00Z`)) / 86_400_000;
    if (days < 28 || days > 30 || !(age >= 0 && age < 7)) return undefined;
    return { total, days };
  })();
  return counted;
}

export interface Check {
  label: string;
  /** What it reads now, such as "passing" or a score. Empty for a plain fact. */
  value: string;
  /** False only when a live check reads something other than passing. */
  ok: boolean;
  href: string;
}

/** What shields.io reads for a badge, as its message. */
async function reading(path: string): Promise<string | undefined> {
  const data = await (await get(shield(path)))?.json().catch(() => undefined);
  return typeof data?.message === 'string' ? data.message : undefined;
}

let checked: Promise<Check[]> | undefined;

export function checks(): Promise<Check[]> {
  checked ??= (async () => {
    const run = async (file: string, label: string): Promise<Check | undefined> => {
      const value = await reading(`github/actions/workflow/status/${repo}/${file}.json?branch=main`);
      return value ? { label, value, ok: value === 'passing', href: `${REPO_URL}/actions/workflows/${file}` } : undefined;
    };
    const score = await reading(`ossf-scorecard/github.com/${repo}.json`);
    const all: (Check | undefined)[] = [
      await run('ci.yml', 'CI'),
      await run('semgrep.yml', 'Semgrep'),
      await run('codeql.yml', 'CodeQL'),
      // The short licence chip sits after the three live checks, so the
      // chips under the hero wrap into even rows instead of leaving one alone.
      { label: 'MIT licence', value: '', ok: true, href: `${REPO_URL}/blob/main/LICENSE` },
      score && /^\d/.test(score)
        ? { label: 'OpenSSF Scorecard', value: score, ok: true, href: `https://scorecard.dev/viewer/?uri=github.com/${repo}` }
        : undefined,
      { label: 'Signed commits', value: '', ok: true, href: `${REPO_URL}/commits/main` },
      { label: 'Attested releases', value: '', ok: true, href: `${REPO_URL}/releases/latest` },
      { label: 'SLSA Build Level 2', value: '', ok: true, href: 'https://slsa.dev/spec/v1.0/levels#build-l2' },
    ];
    return all.filter((c): c is Check => Boolean(c));
  })();
  return checked;
}

let cached: Promise<Badge[]> | undefined;

/** Fetched once per build, however many pages show them. */
export function badges(): Promise<Badge[]> {
  cached ??= (async () => {
    const all = await Promise.all([
      workflow('ci.yml', 'CI'),
      workflow('semgrep.yml', 'Semgrep'),
      workflow('codeql.yml', 'CodeQL'),
      badge('OpenSSF Scorecard', 'OpenSSF Scorecard score', `https://scorecard.dev/viewer/?uri=github.com/${repo}`, [
        `https://api.scorecard.dev/projects/github.com/${repo}/badge`,
      ]),
      badge('OpenSSF Best Practices', 'OpenSSF Best Practices: passing', 'https://www.bestpractices.dev/projects/17497', [
        'https://www.bestpractices.dev/projects/17497/badge',
      ]),
      badge('OpenSSF Baseline', 'OpenSSF Baseline level 1', 'https://www.bestpractices.dev/projects/17497/baseline-1', [
        'https://www.bestpractices.dev/projects/17497/baseline',
      ]),
      badge('Commits', 'Commits are signed', `${REPO_URL}/commits/main`, [shield('badge/commits-signed-success.svg')]),
      badge('Releases', 'Releases carry build provenance', `${REPO_URL}/releases/latest`, [
        shield('badge/releases-attested%20provenance-success.svg'),
      ]),
      badge('SLSA', 'SLSA Build Level 2', 'https://slsa.dev/spec/v1.0/levels#build-l2', [
        'https://slsa.dev/images/gh-badge-level2.svg',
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

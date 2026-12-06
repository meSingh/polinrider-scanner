---
title: Reporting a vulnerability
description: How to report a vulnerability in the PolinRider scanner privately through GitHub Security Advisories, and where to report an infection instead.
---

If you find a vulnerability **in this tool**, report it privately through
[GitHub Security Advisories](https://github.com/meSingh/polinrider-scanner/security/advisories/new)
rather than opening a public issue.

That covers, for example: a way to make the scanner miss a known indicator, a
path that lets `--apply` delete rather than quarantine, a command injection
through a crafted filename, or anything that would make running this tool
worse than not running it.

You get a first reply within 7 days. Fixes go to the 3.x releases; 1.x and 2.x
get none. Once a fix is released, the advisory is published with a CVE and
credits you, unless you ask not to be named.

## If you are reporting an infection

That is not a vulnerability in this tool and does not need to be private.
[Open a missed-detection issue](https://github.com/meSingh/polinrider-scanner/issues/new?template=missed-detection.md),
or report the campaign artifacts to
[opensourcemalware.com](https://opensourcemalware.com), which maintains the
primary dossier.

## If you are mid-incident

Nothing here is a support channel with a response time. Start with
[order matters](/docs/4.0/guides/order/) and rotate your credentials first.

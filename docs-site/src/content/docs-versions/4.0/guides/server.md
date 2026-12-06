---
title: Check a Linux server for PolinRider
description: "Check a Linux server for PolinRider over SSH: install it without a desktop, run one read-only command and read the result from a script."
---

A server is checked by the same `polinrider` binary as a laptop. It needs no
desktop. `polinrider check` asks no questions, except to offer to continue a
check that stopped, and in a script it never asks.

**Read-only unless you say otherwise.** Check every server that has pulled,
built or deployed code from an affected repository: build servers, runners you
host yourself and the machines the code runs on.

## What it needs

| | |
|---|---|
| System | Linux on x86_64 or arm64, any distribution |
| git | To read the history of each repository. Without it the report says the history was not read |

Older systems are covered too: Debian 11, RHEL 8 and Alpine included.
Releases before 3.3.3 need glibc 2.39 or later.

## Install it

```bash
curl -fsSL https://polinriderscanner.com/install.sh | sh
```

It installs the latest release into `~/.local`, with no root. It checks the
download against the release checksums, and against its signed provenance
when `gh` is installed and signed in.

To install for every user, into `/usr/local`:

```bash
curl -fsSL https://polinriderscanner.com/install.sh | sudo sh
```

To read the script before running it:

```bash
curl -fsSLO https://polinriderscanner.com/install.sh
less install.sh
sh install.sh
```

| Option | |
|---|---|
| `--version v3.3.3` | A release other than the latest |
| `--bin-dir DIR` | Where the `polinrider` link goes |
| `--dir DIR` | Where the release is unpacked |
| `--require-provenance` | Stop unless `gh` verifies the provenance |

Pass options after `sh -s --`:
`curl -fsSL https://polinriderscanner.com/install.sh | sh -s -- --version v3.3.3`.

### Or install the package yourself

Each release carries a `.deb` and a `.tar.gz` for x86_64 and arm64, and a
`SHA256SUMS` that covers them. The commands below are for x86_64; for arm64,
put `arm64` in the file name instead.

On Debian and Ubuntu:

```bash
r=https://github.com/meSingh/polinrider-scanner/releases/download/v4.0.0
curl -fLO $r/polinrider-v4.0.0-linux-x86_64.deb
curl -fLO $r/SHA256SUMS
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./polinrider-v4.0.0-linux-x86_64.deb
```

On any other distribution, unpack the archive:

```bash
r=https://github.com/meSingh/polinrider-scanner/releases/download/v4.0.0
curl -fLO $r/polinrider-v4.0.0-linux-x86_64.tar.gz
curl -fLO $r/SHA256SUMS
sha256sum -c SHA256SUMS --ignore-missing
sudo tar -xzf polinrider-v4.0.0-linux-x86_64.tar.gz -C /opt
sudo ln -s /opt/polinrider-v4.0.0-linux-x86_64/polinrider /usr/local/bin/polinrider
```

Keep the `ioc/` folder beside the program. It is the indicator set, and the
program refuses to scan without it. A link on the `PATH`, as above, is
followed back to it. If `gh` is on the server, check the attestation as well:
[Verify polinrider before you run it](/docs/4.0/reference/verifying/).

## Run it

```bash
polinrider check /srv/app
```

A check of this server and of that folder. It moves nothing. Name every folder
that holds code: `polinrider check /srv /var/www /opt/app`.

The home folder, the user crontab and the user's systemd units are those of
the user running the check. Run it as each user that builds or deploys code:

```bash
sudo -u deploy -H polinrider check /srv/app
```

`--home` names a home folder instead, for a check run as one user of another
user's files. The report and any quarantine folder then go into that home
folder too, so pass `--report` to put the report somewhere else.

## What it reads on a server

The same as on any Linux machine, in short:

- systemd units, the user's and the system's, autostart entries, the user
  crontab and system cron
- shell startup files and every key in `~/.ssh/authorized_keys`
- running programs and open connections
- the git history of each repository it finds
- npm's own program files and Python startup files

[Check a computer](/docs/4.0/guides/machine/) has the detail.

## In a script

The exit code is the answer:

| Code | Meaning |
|---|---|
| `0` | Clean against the current indicator set |
| `1` | Review items only; nothing confirmed |
| `2` | A confirmed indicator |
| `3` | The check could not run. It says nothing about whether you are infected |

```bash
polinrider check --report /var/tmp/polinrider-report.txt /srv/app
case $? in
  0) echo "clean" ;;
  1) echo "needs a look: /var/tmp/polinrider-report.txt" ;;
  2) echo "PolinRider found: /var/tmp/polinrider-report.txt" ;;
  *) echo "the check could not run" ;;
esac
```

The report is written as the check goes. Until it finishes, its first line
says it is still in progress. [Exit codes](/docs/4.0/reference/exit-codes/) has
what to do after each.

## If it finds something

Clean the computers before GitHub: a machine that still holds a valid token
puts the payload back within minutes. [Order matters](/docs/4.0/guides/order/)
says why, and [the full checklist](/docs/4.0/guides/getting-rid-of-polinrider/)
goes step by step. On a server, change every secret it held as well: deploy
keys, tokens and cloud keys.

## A server that cannot run it

Check its disk from a machine that can. Mount the disk or a copy of it, then:

```bash
polinrider check --fs-only --home /mnt/server/home/deploy /mnt/server
```

That reads the files on the disk, the home folder named and the git history.
It cannot see what was running on the server, and it does not read the
server's crontab or systemd units as such, so check its processes, crontab and
units by hand. Pass `--report` here too: without it the report goes into the
home folder named.

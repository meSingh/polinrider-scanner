# 0054. Look at Windows autostart entries by name, and judge them by the files they run

| | |
|---|---|
| **Status** | Accepted |
| **Date** | 2026-11-04 |

## Context

The hands-on-keyboard stage keeps itself on Windows under one name,
`MicrosoftCLROptimization`: a scheduled task, a Run value and a Startup VBS,
under the SYSTEM profile (Deception.Pro). A victim's FRST log on
BleepingComputer (topic 819751, 2026-10-30) shows the Run value and the Startup
VBS under the user's own profile, the Run value starting `clr_init.vbs` through
`wscript`; the helper called the pair the source of a repeated infection, and
the owner had read the Run keys as clean.

So had this tool. A Run value or a task was confirmed only by a strong string,
the implant's name or a fetch with an interpreter, and `wscript` running a VBS is
none of those, so the log's Run value read `[ok]`. A Startup item was read for
its contents and never its name, so `MicrosoftCLROptimization.vbs`, already on
`filenames.txt`, was confirmed when the whole-computer check walked the home
folder and only "present, verify by hand" when a code folder was checked. The
SYSTEM account's Run keys (`HKEY_USERS\S-1-5-18`) and Startup folder were not
read at all.

The name is chosen to pass for a Windows component; the real .NET native-image
tasks are called `.NET Framework NGEN v4.0.30319`. Nothing legitimate is known to
use it, but a name is whatever whoever planted the entry chose, and nothing ties
the name alone to the malware's code.

## Decision

- **A name alone is review.** `ioc/persistence-names-review.txt` lists names of
  Windows autostart entries worth a look. A Run or RunOnce value, a scheduled
  task anywhere (under `\Microsoft\` included) or a Startup item whose name
  without its extension is one of them is a review line. Compared whole and
  without regard to case.
- **A Startup item is judged by its file name as well as its contents**, against
  the same two lists the folder checks use: `filenames.txt` confirms,
  `filenames-review.txt` is review (ADR-0048). This adds no tier. It makes the
  folder check and the whole-computer check agree:
  `MicrosoftCLROptimization.vbs` is confirmed in both, and an item the
  whole-computer check already reported by name is reported once.
- **A Run value's or a task's command takes the tier of the file it names**:
  confirmed for a file on `filenames.txt`, review for one on
  `filenames-review.txt`. The implant's own entry keeps its own message.
- **The SYSTEM account is read as far as it can be.** Its Run and RunOnce keys
  are a separate question from the user's, so a refusal there costs only them,
  and its Startup folder is read under the system drive. A key or a folder that
  is there and cannot be read is a review line, never a pass.

## Consequences

- The FRST log's Run value is found, and the Startup VBS beside it is confirmed
  wherever it is checked from.
- **The name tier makes the entry a look, not a verdict.** A machine whose only
  sign is a Run value or a task named `MicrosoftCLROptimization` running a
  script that is not on either list exits 1, not 2, and nothing is offered for
  removal. That is the price of not confirming on a name an attacker chooses
  and anyone could reuse; it is wrong on every infected machine where the
  entry is the only thing left, and the reader is told to look.
- A legitimate program that names an entry exactly this is a review line. None
  is known.
- Reading the SYSTEM profile's folder, and perhaps its keys, can need an
  administrator. Not yet tried on a real Windows machine. Where it is refused,
  every run carries a review line saying it was not read: noise on clean
  machines, and the honest answer.
- The command-line test reads each word of a command as a path. A file name
  that only appears as an argument to something harmless is still the file
  named.

## Related

- ADR-0048, the review-level filename list, whose tier this reuses.
- ADR-0038, Windows read through PowerShell, which this adds a question to
  (`system-run-keys` in a host-state directory).

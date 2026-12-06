# 0079. Ask for support at the terminal, and only after a clean run

| | |
|---|---|
| **Status** | Accepted |
| **Date** | 2026-12-05 |

## Context

The project is free and kept current by one person. The site asks for
support (ADR-0078); the program did not, and the program is where people
actually meet it.

The person running it is often stressed, with a machine that may be
infected. An ask in the middle of that, or over a verdict that says
something was found, would be tone-deaf. Much of what the program prints is
also read by machines: `--version` is parsed by the release and beta
workflows, a report file is attached to tickets, and the GitHub action and
CI logs have nobody at the keyboard to answer a question.

## Decision

Two things, both only when a person is at a terminal: standard output and
standard input are both terminals, `TERM` is not `dumb`, and neither `CI`
nor `GITHUB_ACTIONS` is set.

1. One dim line under the banner's "cleaner X.Y.Z" line:
   `Free, and kept current by one developer. buymeacoffee.com/msingh`.
   It is not part of the banner, so `--version` never prints it, and the
   banner a pipe gets is unchanged.
2. At the end of the guided flow, after the closing screen, one ask, and
   only when the session ended with nothing left: every check clear (nothing
   found, or fixed with nothing declined or left), the last check with an
   empty list, and a check that ran. Typing `yes` opens the page in the
   default browser (`open`, `xdg-open`, or `rundll32
   url.dll,FileProtocolHandler`, with the address as an argument and no
   shell); if that fails the address is printed. Anything else exits.

The exit code is the session's in every case. The ask reads one line with
the same prompt as every other question; input that ends is a no.

## Consequences

A folder fix always leaves steps that are the operator's (passwords, a
rebuild, GitHub), so after a fix the ask only comes once GitHub is checked
and clean as well. That is deliberately strict: someone told "still yours"
is not told "all clean" in the same breath.

It costs one more answer at the end of a clean run: Enter. Someone who
runs the guide at a terminal every week sees the ask every week. If that
grates, the answer is a flag to silence it, not loosening when it shows.

The detection of "a person is there" is a heuristic. A CI system that sets
neither variable and allocates a terminal would see the line and the ask;
the ask then reads one line and exits on anything but yes.

## Related

- ADR-0078, the same ask on the site.
- ADR-0033, colour never changes a character: the line is dim, and the same
  text without colour.

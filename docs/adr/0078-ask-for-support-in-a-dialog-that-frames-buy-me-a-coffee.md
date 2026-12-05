# 0078. Ask for support in a dialog that frames Buy Me a Coffee

| | |
|---|---|
| **Status** | Accepted |
| **Date** | 2026-12-05 |

## Context

The project is free and kept current by one person. A support link
(`buymeacoffee.com/msingh`, the same as `.github/FUNDING.yml`) was wanted on
the site and in the README, visible enough to be noticed without getting in
the way of someone in the middle of a cleanup.

Linking out sends a reader away from the page they were reading. Buy Me a
Coffee's main page refuses to be framed, but the page its own widget frames
(`buymeacoffee.com/widget/page/msingh`) can be, and it carries the whole flow:
amount, name, message and the Stripe checkout. It takes no amount from its
address, so a picker of ours in front of it would only make people type the
amount twice.

ADR-0066 records that the site's pages load no third-party script, and until
now the footer and the About page said what the site collects.

## Decision

Every Buy Me a Coffee link on the site carries `data-support` and opens one
dialog (`SupportDialog.astro`): who is asking on the left, Buy Me a Coffee's
framed page on the right. The frame is created the first time the dialog
opens, never before, so no request goes to Buy Me a Coffee, Stripe or Google
and no cookie is set until someone clicks. Without JavaScript or `<dialog>`
the links go to Buy Me a Coffee as plain links. The button keeps Buy Me a
Coffee's own look: their yellow, their cup and the Cookie face, all served
from this site.

What the site and the support flow collect is said on one page, `/privacy/`,
instead of the footer and About.

## Consequences

A reader can support the project without leaving the page, and nothing third
party runs for anyone who does not click.

Once someone clicks, the page holds a frame that runs Buy Me a Coffee's code,
Stripe's checkout and Google Tag Manager and Analytics (Buy Me a Coffee's,
not ours). That is a third-party script inside our pages, which ADR-0066 kept
out. The Privacy page names all three, and it has to change if Buy Me a
Coffee changes what its page loads; nothing here would notice.

The frame cannot pass keys out, so Esc does not close the dialog while focus
is inside Buy Me a Coffee's form; the close button and a click outside do.
Buy Me a Coffee's session cookie is `SameSite=Lax`, which a browser may not
send inside a frame on another site; if the framed checkout fails, the
dialog's own button opens the full page on Buy Me a Coffee instead. The
checkout in the frame has to be tried with a real payment in Safari and
Chrome whenever this changes.

The cup is Buy Me a Coffee's trademark, used only to link to the project's
page, and the third-party notices say so.

## Related

- ADR-0066, the site's analytics, whose "no third-party script" this narrows
- ADR-0067, what the privacy text says about analytics

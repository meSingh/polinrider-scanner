// The pull request each indicator review merged in, for the reviews whose
// text names it only by branch ("the ioc/2026-11-30 pull request"). Past
// reviews are never edited, so the link is added when the page is built:
// the review page renders that phrase as the number, linked. The reviews
// before 2026-10-19 link their pull request in their own text.
//
// A new review links its own pull request in its text (see "Adding an entry"
// in indicator-reviews/index.md) and needs no line here.
export const reviewPullRequests: Record<string, number> = {
  '2026-10-19': 55,
  '2026-10-21': 57,
  '2026-10-26': 72,
  '2026-10-26-socket': 75,
  '2026-11-02': 76,
  '2026-11-09': 82,
  '2026-11-16': 84,
  '2026-11-23': 94,
  '2026-11-30': 103,
};

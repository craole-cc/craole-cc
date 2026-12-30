import { expect, test } from "../fixtures/base";

// ═══════════════════════════════════════════════════════════════════════════════
// Log — the newest article is the featured one
// ───────────────────────────────────────────────────────────────────────────────
//
// `featured` used to be a flag in a post's front matter, and the query sorted it ahead
// of the date: a new article could sit in the archive behind whatever had been ticked
// before it. Featuring is automatic now — the three most recent posts, newest first —
// so the order of the rendered dates *is* the assertion, and it needs no knowledge of
// what the content is. If any older post were promoted above a newer one, the sequence
// would stop descending.
// ═══════════════════════════════════════════════════════════════════════════════

test.describe("Log", () => {
  test("reads newest-first, with the newest article featured", async ({ page }) => {
    await page.goto("/log");

    // The list arrives from a server function after the page loads, so `$$eval` on its own
    // would read an empty document. Locator assertions wait; the evaluate below does not.
    await expect(page.locator(".log-featured__title").first()).toBeVisible();
    await expect(page.locator(".log-archive__date").first()).toBeVisible();

    const datesIn = (selector: string) =>
      page.$$eval(selector, (nodes) =>
        nodes
          .map((node) => /(\d{4}-\d{2}-\d{2})/.exec(node.textContent ?? "")?.[1])
          .filter((date): date is string => Boolean(date)),
      );

    const featured = await datesIn(".log-featured__meta");
    const archive = await datesIn(".log-archive__date");

    // The featured trio is laid out as primary, tertiary, secondary — so its dates are not in
    // DOM order even when the right three cards are there. Compare the sets, not the sequence.
    const newest = [...featured, ...archive].sort().reverse();
    expect(featured.length, "expected three featured cards").toBe(3);
    expect(archive.length, "expected an archive behind them").toBeGreaterThan(0);
    expect(
      [...featured].sort().reverse(),
      "the featured cards are the newest three on the page",
    ).toEqual(newest.slice(0, featured.length));
    expect(archive, "the archive descends").toEqual([...archive].sort().reverse());
  });

  test("the home page's featured writing starts with the newest article", async ({
    homePage: page,
  }) => {
    const onHome = await page.locator(".home-highlights__post h4").first().textContent();

    await page.goto("/log");
    const inLog = await page.locator(".log-featured__title").first().textContent();

    expect(onHome?.trim(), "home and log should feature the same article").toBe(inLog?.trim());
  });
});

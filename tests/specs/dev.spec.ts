import { expect, test } from "../fixtures/base";

/**
 * The live sites a reader follows out of Dev.
 *
 * Each project is a TOML file under `content/assets/projects/` that is synced
 * into SQLite on every deploy, so nothing here can be checked by reading the
 * repository alone: the page proves the entry reached the database and the
 * detail component rendered its link. A project with a live deployment but no
 * `live_url`, or a `live_url` pointing at a retired demo path, fails here.
 */
const LIVE_SITES = [
  { slug: "source-of-truth", title: "Source of Truth", url: "https://sot.craole.cc", private: false },
  { slug: "lignum-iq", title: "Lignum IQ", url: "https://liq.craole.cc", private: true },
  { slug: "that-word", title: "That Word", url: "https://tword.craole.cc", private: true },
];

test.describe("Dev index", () => {
  test("every project with a live site has a card", async ({ page }) => {
    await page.goto("/dev");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    for (const site of LIVE_SITES) {
      await expect(page.locator(`a.dev-card[href="/dev/${site.slug}"]`)).toContainText(site.title);
    }
  });
});

test.describe("Dev ordering", () => {
  const cardSlugs = async (page: import("@playwright/test").Page): Promise<string[]> => {
    return page
      .locator("a.dev-card")
      .evaluateAll((nodes) => nodes.map((node) => node.getAttribute("href") ?? ""));
  };

  test("That Word and Lignum IQ sort above wallter", async ({ page }) => {
    await page.goto("/dev");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    const order = await cardSlugs(page);
    const at = (slug: string): number => order.indexOf(`/dev/${slug}`);

    expect(at("lignum-iq")).toBeGreaterThanOrEqual(0);
    expect(at("that-word")).toBeGreaterThanOrEqual(0);
    expect(at("wallter")).toBeGreaterThanOrEqual(0);
    expect(at("lignum-iq")).toBeLessThan(at("wallter"));
    expect(at("that-word")).toBeLessThan(at("wallter"));
  });

  test("retired work is marked Archived and sorts below everything else", async ({
    page,
  }) => {
    await page.goto("/dev");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    const rows = (await page.locator("a.dev-card").evaluateAll((nodes) =>
      nodes.map((node) => [
        node.getAttribute("href") ?? "",
        node.querySelector(".dev-card__status")?.textContent?.trim() ?? "",
      ]),
    )) as Array<[string, string]>;

    for (const href of ["/dev/lms-analysis", "/dev/gitsy", "/dev/say-data"]) {
      expect(rows.find(([card]) => card === href)?.[1]).toBe("Archived");
      // Its own pill, not Planning's: retired work must not wear the colour of
      // unfinished work.
      await expect(page.locator(`a.dev-card[href="${href}"] .dev-card__status`)).toHaveClass(
        /--archived/,
      );
    }

    // The invariant, not a fixed position: everything from the first archived
    // card onward is archived, so retired work can never sit among current work.
    const firstRetired = rows.findIndex(([, status]) => status === "Archived");
    expect(firstRetired).toBeGreaterThan(0);
    expect(rows.slice(firstRetired).every(([, status]) => status === "Archived")).toBe(true);
  });

  test("advent of code is planned, not built", async ({ page }) => {
    await page.goto("/dev");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    await expect(
      page.locator('a.dev-card[href="/dev/advent-of-code"] .dev-card__status'),
    ).toHaveText("Planning");
  });
});

test.describe("Home featured projects", () => {
  test("features current work, not the retired project", async ({ page }) => {
    await page.goto("/");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    const cards = page.locator(".home-highlights__project");
    await expect(cards).toHaveCount(3);
    const hrefs = await cards.evaluateAll((nodes) =>
      nodes.map((node) => node.getAttribute("href") ?? ""),
    );

    expect(hrefs).toContain("/dev/that-word");
    expect(hrefs).toContain("/dev/lignum-iq");
    expect(hrefs).not.toContain("/dev/lms-analysis");
  });
});

test.describe("Dev detail", () => {
  for (const site of LIVE_SITES) {
    test(`${site.title} links to its live site`, async ({ page }) => {
      await page.goto(`/dev/${site.slug}`);
      await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

      // Exactly one live link, and it leaves the site.
      const live = page.locator(".dev-detail__link--live");
      await expect(live).toHaveCount(1);
      await expect(live).toHaveAttribute("href", site.url);
      await expect(live).toContainText("Live");
      await expect(live).toHaveAttribute("rel", /noopener/);

      if (site.private) {
        // The code is private: a Source link would send readers to a 404, so the
        // live site is the only link the entry offers.
        await expect(page.locator(".dev-detail__links a")).toHaveCount(1);
      } else {
        await expect(page.locator(".dev-detail__links a")).toHaveCount(2);
      }
    });
  }

  test("That Word shows the stack it is built with", async ({ page }) => {
    // The tech badges come from the entry's tags, so a tag with no icon renders
    // nothing: this is what proves the new entry's stack is visible and not just
    // declared in the TOML.
    await page.goto("/dev/that-word");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    const badges = page.locator(".dev-detail__tech-list .tech-badge");
    await expect(badges.filter({ hasText: "Rust" })).toHaveCount(1);
    await expect(badges.filter({ hasText: "Docker" })).toHaveCount(1);
    await expect(badges.filter({ hasText: "SQLite" })).toHaveCount(1);
  });

  test("Lignum IQ no longer claims it has no public deployment", async ({ page }) => {
    // The showcase copy and the live link disagreed: the page said nothing was
    // deployed while the entry linked a demo path. Whichever way it changes, the
    // two have to keep agreeing.
    await page.goto("/dev/lignum-iq");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    // The article, not one readme body: the showcase has four of them.
    const article = page.locator(".dev-detail");
    await expect(article).not.toContainText("no public live Lignum deployment");
    await expect(article).toContainText("liq.craole.cc");
  });
});

import { expect, test } from "../fixtures/base";

/**
 * Every route signs itself.
 *
 * Before this spec, all of them shared one `<title>` and one description declared in
 * the shell, so `craole.cc/log/<article>` previewed as the site name and nothing else,
 * and search results for every page read identically. These assertions are per-route
 * because that is the whole point: a title that is correct on the home page and
 * inherited everywhere else would pass a single-page check and still be broken.
 */
test.describe("Page metadata", () => {
  const routes = [
    // path, a word the title must contain, the description shown in the tag
    {
      path: "/",
      title: /Craole\.CC/,
      description: "Building systems, capturing moments, expressing ideas.",
    },
    {
      path: "/dev",
      title: /^Dev · Craole\.CC$/,
      description: "Projects, systems & open source.",
    },
    {
      path: "/art",
      title: /^Art · Craole\.CC$/,
      description: "Photography, music & video.",
    },
    {
      path: "/log",
      title: /^Log · Craole\.CC$/,
      description: "CV, blog & reflections.",
    },
  ];

  for (const route of routes) {
    test(`${route.path} has its own title and description`, async ({ page }) => {
      await page.goto(route.path);

      await expect(page).toHaveTitle(route.title);
      await expect(page.locator('meta[name="description"]')).toHaveAttribute(
        "content",
        route.description,
      );
    });
  }

  test("a page has exactly one title and one description", async ({ page }) => {
    // Declaring the head on the page rather than in the shell is only correct if the
    // old shell copy is gone. A second `<title>` in the document is the one a crawler
    // reads, and it would be the generic one.
    await page.goto("/log");

    expect(await page.locator("title").count()).toBe(1);
    expect(await page.locator('meta[name="description"]').count()).toBe(1);
  });

  test("an article is titled with the article, not the site", async ({ page }) => {
    await page.goto("/log");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    // Whatever the newest post is: the featured grid is the first thing `/log` renders,
    // so the test follows the data instead of hard-coding a slug that will age out.
    const link = page.locator(".log-featured__title").first();
    await expect(link).toBeVisible();
    const heading = (await link.textContent())?.trim() ?? "";
    expect(heading.length).toBeGreaterThan(0);

    await link.click();
    await expect(page).toHaveTitle(new RegExp(`^${escapeRegExp(heading)} · Craole\\.CC$`));

    const description = await page
      .locator('meta[name="description"]')
      .getAttribute("content");
    expect(description?.trim().length ?? 0).toBeGreaterThan(0);
  });

  test("an unknown address lands on a real page, not a bare string", async ({ page }) => {
    const response = await page.goto("/this-page-does-not-exist");
    expect(response?.status()).toBe(404);

    await expect(page.locator("h1")).toHaveText("Page Not Found");
    await expect(page).toHaveTitle("Page Not Found · Craole.CC");

    // A dead end without a way out is the other half of the bug: back home, and into the
    // three sections.
    const sections = page.getByRole("navigation", { name: "Sections" });
    await expect(sections.getByRole("link")).toHaveCount(3);

    const home = page.getByRole("link", { name: "Back to Home" });
    await expect(home).toBeVisible();
    await home.click();
    await expect(page).toHaveURL(/\/$/);
  });

  // The URL shape is valid and the record is not. The router cannot know that, so the status has
  // to come from the render — and a "not found" page answering 200 is one a crawler indexes.
  for (const route of ["/log/no-such-post", "/dev/no-such-project", "/art/no-such-photo"]) {
    test(`${route} answers 404, not 200`, async ({ page }) => {
      const response = await page.goto(route);
      expect(response?.status()).toBe(404);
      await expect(page.getByRole("heading", { level: 2, name: /Not Found/ })).toBeVisible();
    });
  }
});

function escapeRegExp(value: string): string {
  return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

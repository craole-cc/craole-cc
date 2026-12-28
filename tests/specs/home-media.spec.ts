import { expect, test } from "../fixtures/base";

/**
 * Every photograph on the home page comes from this origin.
 *
 * The hero and the discipline cards used to hotlink Unsplash. When a third party
 * stops answering there is no error and nothing turns black — the picture is
 * simply absent, or a carousel waits for a slide that never arrives. These specs
 * ask the server for each file the page claims to use, so a missing asset fails
 * the suite instead of quietly subtracting an image from the page.
 */

type Page = import("@playwright/test").Page;

/** Resolve a page-relative path against the origin the suite is testing. */
function absolute(page: Page, path: string): string {
  return new global.URL(path, new global.URL(page.url()).origin).toString();
}

test.describe("Home media", () => {
  test("the discipline cards' photographs are served", async ({ page, request }) => {
    await page.goto("/");
    await page.waitForSelector(".discipline__bg[data-card-src]", { state: "attached" });

    const cards = await page.locator(".discipline__bg[data-card-src]").evaluateAll((nodes) =>
      nodes.map((node) => ({
        src: node.getAttribute("data-card-src") ?? "",
        style: node.getAttribute("style") ?? "",
      })),
    );

    expect(cards).toHaveLength(3);

    for (const card of cards) {
      // The fallback `url()` and both `image-set` candidates are in the style.
      const urls = [...card.style.matchAll(/url\('([^']+)'\)/g)].map((match) => match[1]);
      expect(urls.length).toBeGreaterThanOrEqual(2);

      for (const path of new Set(urls)) {
        const response = await request.get(absolute(page, path));
        console.log(`card photograph: ${response.status()} ${path}`);
        expect(response.status(), `${path} is missing`).toBe(200);
        expect(response.headers()["content-type"] ?? "").toContain("image/jpeg");
      }
    }

    // The attribute names the rendition a 2x screen gets, which is also the
    // fallback: one file, both roles.
    for (const card of cards) {
      expect(card.style).toContain(`url('${card.src}')`);
    }
  });

  test("every hero rendition the carousel can ask for is served", async ({ page, request }) => {
    await page.goto("/");
    await page.waitForSelector(".hero__slide[data-slide-src]", { state: "attached" });

    // The markup promises the 828 rendition; a desktop re-arms the same slide at
    // 1600 once it hydrates, so one render only ever names half the files that
    // have to exist. Both are asked for here — the discipline and art cards were
    // covered and the hero was not, which is how a broken slide could reach
    // production with a green suite.
    const promised = await page
      .locator(".hero__slide[data-slide-src]")
      .evaluateAll((nodes) =>
        nodes.map((node) => node.getAttribute("data-slide-src") ?? "").filter(Boolean),
      );
    expect(promised.length).toBeGreaterThan(0);

    const paths = new Set(promised.flatMap((path) => [path, path.replace("-828.jpg", "-1600.jpg")]));

    for (const path of paths) {
      const response = await request.get(absolute(page, path));
      console.log(`hero photograph: ${response.status()} ${path}`);
      expect(response.status(), `${path} is missing`).toBe(200);
      expect(response.headers()["content-type"] ?? "").toContain("image/jpeg");
    }
  });

  test("the home page shows four art tiles, and they decode", async ({ page, request }) => {
    await page.goto("/");
    await page.waitForSelector(".home-highlights__art-grid a", { state: "attached" });

    // Four, drawn at random per render. The count is the contract; the choice is
    // not asserted, because four of fifteen can repeat by chance and a test that
    // fails on coincidence is worse than no test.
    const tiles = page.locator(".home-highlights__art-grid a img");
    await expect(tiles).toHaveCount(4);

    // What is asserted is that whichever four are drawn are served from this
    // site: a random draw is the first thing that could show a broken entry.
    // Not the path's shape — the gallery is not one file format. The bass
    // studies are 1024px PNGs from before the renditions existed, and the grid
    // asks for them as they are rather than inventing a variant that is not on
    // disk.
    for (let index = 0; index < 4; index += 1) {
      const src = await tiles.nth(index).getAttribute("src");
      expect(src, `art tile ${index} is not local`).toMatch(/^\/media\//);

      const response = await request.get(absolute(page, src ?? ""));
      expect(response.status(), `${src} is missing`).toBe(200);
      expect(response.headers()["content-type"] ?? "").toContain("image/");
    }

    for (let index = 0; index < 4; index += 1) {
      const image = tiles.nth(index);
      // Lazy: it only decodes once it is near the viewport.
      await image.scrollIntoViewIfNeeded();
      await expect
        .poll(
          async () => image.evaluate((node) => (node as HTMLImageElement).naturalWidth),
          { message: `art tile ${index} did not decode`, timeout: 10_000 },
        )
        .toBeGreaterThan(0);
    }
  });

  test("nothing on the home page is fetched from another origin", async ({ page }) => {
    // A regression here is easy to write and impossible to see: a hotlinked
    // photograph looks fine until the day it does not.
    const remote: string[] = [];
    page.on("request", (candidate) => {
      const url = new global.URL(candidate.url());
      if (url.origin !== new global.URL(page.url()).origin && /\.(jpe?g|png|webp|avif)$/i.test(url.pathname)) {
        remote.push(candidate.url());
      }
    });

    await page.goto("/");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });
    // Give the carousel a slot to arm the slides it fades to.
    await page.waitForTimeout(6000);

    expect(remote).toEqual([]);
  });
});

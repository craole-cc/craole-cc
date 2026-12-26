import { expect, test } from "../fixtures/base";

/**
 * The hero carousel has exactly one silent failure: it never leaves the poster.
 *
 * `start_carousel` only fades to a slide whose bytes have arrived, and a slide
 * that is still in flight leaves the carousel on the current one until the next
 * tick. That design keeps the hero from going black, but it also means a photo
 * that never arrives looks identical to a working carousel that is simply
 * between slides — forever. These specs are what tell the two apart.
 */

const SLOT_MS = 5000;
/** Slides the carousel arms ahead of the visible one (SLIDE_LOOKAHEAD in hero.rs). */
const LOOKAHEAD = 3;

type Page = import("@playwright/test").Page;

/** Index of the slide carrying the active class, or -1 if none is. */
async function activeIndex(page: Page): Promise<number> {
  return page.evaluate(() => {
    const slides = Array.from(document.querySelectorAll<HTMLElement>(".hero__slide"));
    return slides.findIndex((slide) => slide.classList.contains("hero__slide--active"));
  });
}

/** How many slides have actually been painted (armed) so far. */
async function paintedCount(page: Page): Promise<number> {
  return page.evaluate(
    () =>
      Array.from(document.querySelectorAll<HTMLElement>(".hero__slide")).filter((slide) =>
        (slide.getAttribute("style") ?? "").includes("background-image"),
      ).length,
  );
}

test.describe("Hero carousel", () => {
  test("hydrates, and fades off the poster", async ({ page }) => {
    await page.goto("/");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    const observed: number[] = [await activeIndex(page)];
    // A single slot is enough to prove it moves; the loop allows a slow first
    // photo (no fade until the bytes are here) without eating the test budget.
    for (let tick = 0; tick < 8 && new Set(observed).size < 2; tick += 1) {
      await page.waitForTimeout(SLOT_MS / 2);
      const index = await activeIndex(page);
      if (index !== observed[observed.length - 1]) observed.push(index);
    }

    const painted = await paintedCount(page);
    console.log(`carousel: active ${observed.join(" -> ")}; painted ${painted} slide(s)`);

    // If this fails with one painted slide, the photos are not arriving; if it
    // fails with several painted, the tick is not advancing.
    expect(new Set(observed).size).toBeGreaterThan(1);
  });

  test("the photos it intends to paint are reachable", async ({ page, request }) => {
    await page.goto("/");
    await page.waitForSelector(".hero__slide[data-slide-src]", { state: "attached" });

    const sources = await page
      .locator(".hero__slide[data-slide-src]")
      .evaluateAll((nodes) =>
        nodes.map((node) => node.getAttribute("data-slide-src") ?? "").filter(Boolean),
      );

    expect(sources.length).toBeGreaterThan(LOOKAHEAD);

    // The photographs are served from this origin; the attribute is a path, so
    // resolve it against the page before asking for it.
    const origin = new global.URL(page.url()).origin;
    for (const source of sources.slice(0, LOOKAHEAD + 1)) {
      const response = await request.get(new global.URL(source, origin).toString());
      console.log(`slide source: ${response.status()} ${source}`);
      expect(response.status()).toBe(200);
      expect(response.headers()["content-type"] ?? "").toContain("image/jpeg");
    }
  });
});

import { expect, SEL, test } from "../fixtures/base";

/** 1×1 transparent PNG: enough for a load event, small enough to inline. */
const PIXEL = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==",
  "base64",
);

test.describe("Hero section", () => {
  test("the page asks for content-addressed assets this build can render", async ({
    homePage: page,
  }) => {
    // `hash-files` renames everything in /pkg/ to stem.<hash>.ext and records the
    // hashes in hash.txt beside the server binary. A hand-kept `?v=` token is what
    // served month-old CSS under new markup, and a hero with no rules renders as
    // an empty #0d1117 block.
    const href = await page.locator('link[rel="stylesheet"]').first().getAttribute("href");
    expect(href).toMatch(/^\/pkg\/craole-cc\.[A-Za-z0-9_-]{22}\.css$/);

    const css = await page.request.get(href!);
    expect(css.status()).toBe(200);
    expect(await css.text()).toContain("hero__slide--active");
    // The hash is only worth trusting because the URL changes with the bytes.
    expect(css.headers()["cache-control"]).toContain("immutable");

    // If hash.txt did not reach the server's directory, the JS would be named
    // without a hash while the file on disk has one: a 404, not a slow load.
    const js = await page.locator('link[rel="modulepreload"]').first().getAttribute("href");
    expect(js).toMatch(/^\/pkg\/craole-cc\.[A-Za-z0-9_-]{22}\.js$/);
  });

  test("hero section is present", async ({ homePage: page }) => {
    await expect(page.locator(SEL.hero)).toBeVisible();
  });

  test("hero has a visible headline", async ({ homePage: page }) => {
    const headline = page.locator(SEL.heroHeadline);
    await expect(headline).toBeVisible();
    const text = await headline.textContent();
    expect(text?.trim().length).toBeGreaterThan(0);
  });

  test("hero has a visible subheadline", async ({ homePage: page }) => {
    await expect(page.locator(SEL.heroSub)).toBeVisible();
  });

  test("hero scroll hint is present and links to the content below", async ({ homePage: page }) => {
    const hint = page.locator(SEL.heroScroll);
    await expect(hint).toBeVisible();
    expect(await hint.getAttribute("href")).toBe("#disciplines");
  });

  test("the poster keeps a single background after hydration re-arms it", async ({
    page,
  }) => {
    // Stubbed, so neither the assertion nor the wait depends on Unsplash: the
    // wide-screen rendition swaps in on `onload`, and a 200 from a route is a
    // load that always happens.
    await page.route("https://images.unsplash.com/**", (route) =>
      route.fulfill({
        status: 200,
        contentType: "image/png",
        headers: { "access-control-allow-origin": "*" },
        body: PIXEL,
      }),
    );
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto("/");
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    const poster = page.locator(".hero__slide").first();
    await expect(poster).toHaveCSS("opacity", "1");
    // 1280 CSS px picks the 1440 rendition. Waiting on the attribute, not the
    // network, is what makes the race explicit: the arming has happened.
    await expect(poster).toHaveAttribute("style", /w=1440/, { timeout: 8000 });

    const background = await poster.evaluate((el) => getComputedStyle(el).backgroundImage);
    // Exactly one url. Appending a second declaration without a leading `;`
    // made the value unparseable, and the CSS parser dropped it whole — the
    // black hero. `none` here is that bug.
    expect(background).toContain("url(");
    expect(background.match(/url\(/g)?.length ?? 0).toBe(1);
  });

  test("the carousel holds the current slide when the next image never arrives", async ({
    page,
  }) => {
    // The poster loads; every other slide stays in flight forever. This is the
    // reported failure — a hero that goes black a few seconds in — reproduced
    // without a slow network.
    const poster = /photo-1433086966358/;
    await page.route("https://images.unsplash.com/**", (route) => {
      if (poster.test(route.request().url())) {
        return route.fulfill({
          status: 200,
          contentType: "image/png",
          headers: { "access-control-allow-origin": "*" },
          body: PIXEL,
        });
      }
      // Deliberately never settled.
    });
    await page.setViewportSize({ width: 375, height: 812 });
    // Not the default `load`: the requests this test holds open are images, and
    // Chromium waits for them before firing it. Hydration does not.
    await page.goto("/", { waitUntil: "domcontentloaded" });
    await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });

    // Three carousel ticks: the old code faded to slide 1 at the first one.
    await page.waitForTimeout(7000);
    const active = page.locator(".hero__slide--active");
    await expect(active).toHaveCount(1);
    await expect(active).toHaveAttribute("id", "hero-slide-0");
  });

  test("hero scroll hint fades out after scrolling", async ({ homePage: page }) => {
    const hint = page.locator(SEL.heroScroll);
    await expect(hint).not.toHaveClass(new RegExp(SEL.heroScrollScrolled));
    await page.evaluate(() => window.scrollTo(0, 400));
    await expect(hint).toHaveClass(new RegExp(SEL.heroScrollScrolled));
    await expect(hint).toHaveCSS("opacity", "0");
  });
});

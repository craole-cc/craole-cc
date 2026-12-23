import { expect, SEL, test } from "../fixtures/base";

/** 1×1 transparent PNG: enough for a load event, small enough to inline. */
const PIXEL = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFAAH/q842iQAAAABJRU5ErkJggg==",
  "base64",
);

test.describe("Hero section", () => {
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

  test("the carousel never leaves the hero without a painted slide", async ({
    mobilePage: page,
  }) => {
    await page.waitForTimeout(7000);
    const active = page.locator(".hero__slide--active");
    await expect(active).toHaveCount(1);
    const background = await active.first().evaluate((el) => getComputedStyle(el).backgroundImage);
    expect(background).toContain("url(");
    // Arming the same slide twice used to concatenate two declarations.
    const styles = await page
      .locator(".hero__slide")
      .evaluateAll((elements) => elements.map((element) => element.getAttribute("style") ?? ""));
    for (const style of styles) {
      expect(style.match(/background-image/g)?.length ?? 0).toBeLessThanOrEqual(1);
    }
  });

  test("hero scroll hint fades out after scrolling", async ({ homePage: page }) => {
    const hint = page.locator(SEL.heroScroll);
    await expect(hint).not.toHaveClass(new RegExp(SEL.heroScrollScrolled));
    await page.evaluate(() => window.scrollTo(0, 400));
    await expect(hint).toHaveClass(new RegExp(SEL.heroScrollScrolled));
    await expect(hint).toHaveCSS("opacity", "0");
  });
});

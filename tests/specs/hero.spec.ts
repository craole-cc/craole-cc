import { expect, SEL, test } from "../fixtures/base";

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

  test("the poster keeps a background after hydration re-arms it", async ({
    desktopPage: page,
  }) => {
    const poster = page.locator(".hero__slide").first();
    await expect(poster).toHaveCSS("opacity", "1");
    const background = await poster.evaluate((el) => getComputedStyle(el).backgroundImage);
    // One url, not none: appending a second declaration without a leading `;`
    // made the whole `background-image` invalid, and the CSS parser dropped it.
    // That is the black hero, so the count is the assertion, not just presence.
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

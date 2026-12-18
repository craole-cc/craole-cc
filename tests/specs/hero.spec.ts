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

  test("hero scroll hint fades out after scrolling", async ({ homePage: page }) => {
    const hint = page.locator(SEL.heroScroll);
    await expect(hint).not.toHaveClass(new RegExp(SEL.heroScrollScrolled));
    await page.evaluate(() => window.scrollTo(0, 400));
    await expect(hint).toHaveClass(new RegExp(SEL.heroScrollScrolled));
    await expect(hint).toHaveCSS("opacity", "0");
  });
});

import { expect, SEL, test } from "../fixtures/base";

test.describe("Footer", () => {
  test.beforeEach(async ({ homePage: page }) => {
    await page.locator(SEL.footer).scrollIntoViewIfNeeded();
  });

  test("footer is present", async ({ homePage: page }) => {
    await expect(page.locator(SEL.footer)).toBeVisible();
  });

  test("divider lines are present", async ({ homePage: page }) => {
    const dividers = page.locator(SEL.divider);
    expect(await dividers.count()).toBeGreaterThanOrEqual(1);
  });

  test("dot divider accent dot is present", async ({ homePage: page }) => {
    await expect(page.locator(SEL.dividerDot)).toBeVisible();
  });

  test("social icons are present", async ({ homePage: page }) => {
    const socials = page.locator(SEL.footerSocialLink);
    expect(await socials.count()).toBeGreaterThan(0);
    await expect(socials.first()).toBeVisible();
  });

  test("footer page links are present", async ({ homePage: page }) => {
    const links = page.locator(SEL.footerPageLink);
    expect(await links.count()).toBeGreaterThan(0);
    await expect(links.first()).toBeVisible();
  });

  test("copyright alias name is visible", async ({ homePage: page }) => {
    const alias = page.locator(SEL.footerAlias);
    await expect(alias).toBeVisible();
    const text = await alias.textContent();
    expect(text?.trim().length).toBeGreaterThan(0);
  });

  test("build stamp names the version and the revision", async ({ homePage: page }) => {
    const stamp = page.locator(SEL.footerBuild);
    await expect(stamp).toBeVisible();
    const text = (await stamp.textContent()) ?? "";
    // ? v0.2.24 · main · 5067313
    expect(text).toMatch(/v\d+\.\d+\.\d+/);
    expect(text).toMatch(/[0-9a-f]{7}/);
    // ? It belongs to the credit line, not a row of its own.
    await expect(stamp.locator("xpath=ancestor::p[1]")).toContainText(/Built with/);
    await expect(page.locator(SEL.footerBuildRevision)).toHaveAttribute(
      "href",
      /github\.com\/craole-cc\/craole-cc\/commit\/[0-9a-f]{7}/,
    );
  });

  test("Rust and Leptos tech credit links are present", async ({ homePage: page }) => {
    await expect(page.locator(SEL.footerTechRust)).toBeVisible();
    await expect(page.locator(SEL.footerTechLeptos)).toBeVisible();
  });
});

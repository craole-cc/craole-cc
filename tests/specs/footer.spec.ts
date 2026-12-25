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
    // ? · v0.2.24 [fb585d6] — the release, then the tree it came from.
    expect(text).toMatch(/·\s*v\d+\.\d+\.\d+\s+\[[0-9a-f]{7}(-dirty)?\]/);
    // ? It belongs to the credit line, not a row of its own.
    await expect(stamp.locator("xpath=ancestor::p[1]")).toContainText(/Built with/);
    const revision = page.locator(SEL.footerBuildRevision);
    await expect(revision).toHaveAttribute(
      "href",
      /github\.com\/craole-cc\/craole-cc\/commit\/[0-9a-f]{7}/,
    );
    // The hash is the part worth reading, so it carries the weight.
    const weight = await revision.evaluate((node) => Number(getComputedStyle(node).fontWeight));
    expect(weight).toBeGreaterThanOrEqual(600);
  });

  test("the branch is named only when this build is not the live line", async ({
    homePage: page,
  }) => {
    // `main` is implied and `unknown` is a tarball build; either way the label is
    // noise. A branch build is not the live site, which is worth saying.
    const branch = page.locator(SEL.footerBuildBranch);
    if ((await branch.count()) > 0) {
      const label = ((await branch.first().textContent()) ?? "").trim();
      expect(label).not.toBe("");
      expect(label).not.toMatch(/^(·\s*)?(main|master|unknown)$/);
    }
  });

  test("Rust and Leptos tech credit links are present", async ({ homePage: page }) => {
    await expect(page.locator(SEL.footerTechRust)).toBeVisible();
    await expect(page.locator(SEL.footerTechLeptos)).toBeVisible();
  });
});

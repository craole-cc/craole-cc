import { expect, SEL, test } from "../fixtures/base";

test.describe("Navigation", () => {
  test("site-nav is present and fixed", async ({ homePage: page }) => {
    const nav = page.locator(SEL.nav);
    await expect(nav).toBeVisible();
    const position = await nav.evaluate((el) => window.getComputedStyle(el).position);
    expect(position).toBe("fixed");
  });

  test("exactly one brand image is visible", async ({ homePage: page }) => {
    // Light/dark variants both ship and the theme hides all but one; from the `sm`
    // breakpoint up the lockup replaces the mark entirely, so the count is over
    // both classes rather than over the mark alone.
    await expect(page.locator(".site-nav__logo")).toBeVisible();
    await expect
      .poll(async () => {
        const images = page.locator(SEL.navLogoImage);
        const total = await images.count();
        let visible = 0;
        for (let i = 0; i < total; i += 1) {
          if (await images.nth(i).isVisible()) visible += 1;
        }
        return visible;
      })
      .toBe(1);
  });

  test("nav acquires --scrolled modifier after scrolling", async ({ homePage: page }) => {
    const nav = page.locator(SEL.nav);
    await expect(nav).not.toHaveClass(new RegExp(SEL.navScrolled));
    await page.evaluate(() => window.scrollTo(0, 200));
    await expect(nav).toHaveClass(new RegExp(SEL.navScrolled));
  });

  test("section pages link back home", async ({ page }) => {
    for (const path of ["/dev", "/art", "/log"]) {
      await page.goto(path);
      const link = page.locator(SEL.backLink).first();
      await expect(link).toBeVisible();
      expect(await link.getAttribute("href")).toBe("/");
    }
  });

  // Regression guard for the index vs article layout: the back link must not
  // move when a visitor opens an article. The rail itself lives in
  // style/base/_tokens.scss (`$back-link-rail`) and the readable column mixins.
  test("back link sits on the same rail on section and article pages", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });

    const sections = [
      { index: "/dev", article: ".dev-card" },
      { index: "/log", article: ".log-featured a[href^='/log/'], .log-archive__link" },
      { index: "/art", article: ".art-card__link" },
    ];

    for (const section of sections) {
      await page.goto(section.index);
      const indexLink = page.locator(SEL.backLink).first();
      await expect(indexLink).toBeVisible();
      const indexBox = await indexLink.boundingBox();
      expect(indexBox, `${section.index} back link has a box`).not.toBeNull();

      const href = await page.locator(section.article).first().getAttribute("href");
      expect(href, `${section.index} has an article to open`).toBeTruthy();
      await page.goto(href!);

      const articleLink = page.locator(SEL.backLink).first();
      await expect(articleLink).toBeVisible();
      const articleBox = await articleLink.boundingBox();
      expect(articleBox, `${href} back link has a box`).not.toBeNull();

      expect(Math.abs(articleBox!.x - indexBox!.x), `x alignment for ${href}`).toBeLessThanOrEqual(1);
      expect(Math.abs(articleBox!.y - indexBox!.y), `y alignment for ${href}`).toBeLessThanOrEqual(1);
    }
  });

  test("nav links are present on desktop", async ({ desktopPage: page }) => {
    const links = page.locator(SEL.navLink);
    await expect(links.first()).toBeVisible();
    expect(await links.count()).toBeGreaterThan(0);
  });
});

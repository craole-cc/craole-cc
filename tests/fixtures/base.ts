import { expect, Page, test as base } from "@playwright/test";

// ── Typed fixture extensions ──────────────────────────────────────────────────

type AppFixtures = {
  /** Page already navigated to "/" */
  homePage: Page;
  /** Page at "/" with viewport set to 375×812 (iPhone-ish) */
  mobilePage: Page;
  /** Page at "/" with viewport set to 1280×800 (desktop) */
  desktopPage: Page;
};

/**
 * Navigate and wait until the app is interactive.
 *
 * The shell sets `data-hydrated` once Leptos has taken over. Without this the
 * suite races WASM: a click that lands first hits an inert button, and the
 * spec fails on a page that was only slow, not broken.
 */
async function gotoHydrated(page: Page, path = "/") : Promise<void> {
  await page.goto(path);
  await page.waitForSelector("html[data-hydrated='true']", { state: "attached" });
}

export const test = base.extend<AppFixtures>({
  homePage: async ({ page }, use) => {
    await gotoHydrated(page);
    await use(page);
  },

  mobilePage: async ({ page }, use) => {
    await page.setViewportSize({ width: 375, height: 812 });
    await gotoHydrated(page);
    await use(page);
  },

  desktopPage: async ({ page }, use) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await gotoHydrated(page);
    await use(page);
  },
});

export { expect };

// ── Selector constants ────────────────────────────────────────────────────────
//   Centralise selectors so a class rename only needs one edit.

export const SEL = {
  // Navigation
  nav: ".site-nav",
  navScrolled: "site-nav--scrolled",
  navLogoMark: ".site-nav__logo-mark",
  // The brand mark shows on narrow viewports; the lockup replaces it from the `sm`
  // breakpoint up. Exactly one of the two is ever displayed.
  navLogoImage: ".site-nav__logo-mark, .site-nav__logo-lockup",
  navLink: ".site-nav__link",
  navMenuBtn: ".site-nav__menu-btn",
  navLinks: ".site-nav__links",
  navLinksOpen: "site-nav__links--open",

  // Theme
  themeBtn: ".theme-btn",
  themeMenu: ".theme-dropdown__menu",
  themeOption: ".theme-dropdown__option",

  // Hero
  hero: ".hero",
  heroHeadline: ".hero__headline",
  heroSub: ".hero__sub",
  heroScroll: ".hero__scroll",
  heroScrollScrolled: "hero__scroll--scrolled",

  // Shared back link (section headers + detail pages)
  backLink: ".back-link",

  // Footer
  footer: ".footer",
  divider: ".divider",
  dividerDot: ".divider__dot",
  footerSocialLink: ".footer__social-link",
  footerPageLink: ".footer__page",
  footerAlias: ".footer__alias",
  footerBuild: ".footer__build",
  footerBuildRevision: ".footer__build-revision",
  footerBuildBranch: ".footer__build-branch",
  footerTechRust: ".footer__tech--rust",
  footerTechLeptos: ".footer__tech--leptos",
} as const;

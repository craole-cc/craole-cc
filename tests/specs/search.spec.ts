import { expect, test } from "../fixtures/base";

const TRIGGER = ".spotlight__trigger";
const BACKDROP = ".spotlight__backdrop";
const PANEL = ".spotlight";

test.describe("Search palette", () => {
  test("paints a surface under the bar and the panel", async ({ desktopPage: page }) => {
    await page.locator(TRIGGER).click();
    await expect(page.locator(PANEL)).toBeVisible();

    const surfaces = await page.evaluate((panel) => {
      const read = (selector: string) => {
        const node = document.querySelector(selector);
        if (!node) throw new Error(`no ${selector}`);
        const style = getComputedStyle(node);
        return { background: style.backgroundColor, color: style.color };
      };
      return {
        bar: read(".site-nav"),
        link: read(".site-nav__link"),
        dim: read(".spotlight__backdrop"),
        panel: read(panel),
      };
    }, PANEL);
    console.log(`palette open: ${JSON.stringify(surfaces)}`);

    // The bar sits *above* the dim — the navigation is what the palette is for — so
    // it never sees the dim; it sees the page, whose brightness it cannot know. It
    // has to paint its own surface, or its foreground is a guess: it guessed white,
    // and the light theme's links vanished into the page for as long as the palette
    // was open.
    expect(surfaces.bar.background).not.toBe("rgba(0, 0, 0, 0)");
    // `--color-text` against that surface, whichever theme it is.
    expect(surfaces.link.color).not.toBe(surfaces.bar.background);

    // A dialog with no surface is a hole in the page.
    expect(surfaces.panel.background).not.toBe("rgba(0, 0, 0, 0)");

    // And the dim is a veil, not a wall: fully opaque black would be the page
    // blanked rather than dimmed.
    expect(surfaces.dim.background).not.toBe("rgb(0, 0, 0)");
  });

  test("opens on `/`, and leaves the slash in a field", async ({ desktopPage: page }) => {
    // Not `Cmd/Ctrl+K`: that belongs to the window manager and the browser before
    // it belongs to this page, so on some desktops the palette could not be opened
    // from the keyboard at all.
    await page.keyboard.press("/");
    await expect(page.locator(PANEL)).toBeVisible();

    const input = page.locator(".spotlight__input");
    await expect(input).toBeFocused();

    // A one-key shortcut has to know when it is not a shortcut.
    await input.press("/");
    await expect(input).toHaveValue("/");
    await expect(page.locator(PANEL)).toBeVisible();
  });

  test("dims the page without burying the header", async ({ desktopPage: page }) => {
    await page.locator(TRIGGER).click();
    await expect(page.locator(PANEL)).toBeVisible();

    // The overlay answers to the page, not to the bar. Inside `.site-nav` — a
    // fixed, `backdrop-filter`ed stacking context — the dim layer painted over
    // the header's own children, which read as a grey slab where the navigation
    // should have been.
    const detached = await page.evaluate(
      (selector) => document.querySelector(selector)?.closest(".site-nav") === null,
      BACKDROP,
    );
    expect(detached).toBe(true);

    // Whatever the pointer meets at the middle of the first nav link has to be
    // the link, not the dim layer on top of it.
    const reachable = await page.evaluate(() => {
      const link = document.querySelector(".site-nav__link");
      if (!link) throw new Error("no navigation link");
      const box = link.getBoundingClientRect();
      const hit = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
      return hit?.closest(".site-nav") === link.closest(".site-nav");
    });
    expect(reachable).toBe(true);
  });

  test("stays viewport-sized over a scrolled header", async ({ desktopPage: page }) => {
    // The scrolled header carries `backdrop-filter`, which adopts fixed
    // descendants and anchors them to the header's own box. While the palette
    // lived inside it, the panel was laid out against a 60px strip.
    await page.evaluate(() => window.scrollTo(0, 400));
    await page.locator(TRIGGER).click();
    await expect(page.locator(PANEL)).toBeVisible();

    const geometry = await page.evaluate(
      ({ panel, backdrop }) => {
        // A DOMRect serialises to nothing useful, so copy the numbers across.
        const box = (selector: string) => {
          const rect = document.querySelector(selector)?.getBoundingClientRect();
          if (!rect) return null;
          return { top: rect.top, bottom: rect.bottom, width: rect.width, height: rect.height };
        };
        return {
          viewport: { width: window.innerWidth, height: window.innerHeight },
          panel: box(panel),
          backdrop: box(backdrop),
        };
      },
      { panel: PANEL, backdrop: BACKDROP },
    );

    expect(geometry.backdrop?.height ?? 0).toBeGreaterThanOrEqual(geometry.viewport.height - 2);
    expect(geometry.backdrop?.width ?? 0).toBeGreaterThanOrEqual(geometry.viewport.width - 2);
    expect(geometry.panel?.width ?? 0).toBeGreaterThan(320);
    expect(geometry.panel?.bottom ?? 0).toBeLessThanOrEqual(geometry.viewport.height + 2);
  });

  test("closes on Escape", async ({ desktopPage: page }) => {
    await page.locator(TRIGGER).click();
    await expect(page.locator(PANEL)).toBeVisible();

    await page.keyboard.press("Escape");
    await expect(page.locator(PANEL)).toHaveCount(0);
  });
});

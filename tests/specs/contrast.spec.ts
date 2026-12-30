import type { Page } from "@playwright/test";

import { expect, test } from "../fixtures/base";

// ═══════════════════════════════════════════════════════════════════════════════
// Contrast — WCAG AA for the places a Lighthouse audit flags
// ───────────────────────────────────────────────────────────────────────────────
//
// The audit named `a.footer__tech` (mobile) and `a.site-nav__link` (desktop). The
// footer was a genuine colour failure. The navigation was something else: white
// text on a *transparent* header, which contrast tooling resolves against the
// page background (#f8f9f5) rather than the photograph behind it — 1.05:1 for
// text that looks perfectly legible. No scrim on the hero can answer that,
// because the header is `position: fixed` and the hero is not its ancestor.
//
// That is the lesson these specs encode: a screenshot proves what a visitor sees,
// but the audit only understands backgrounds it can compute, so both are checked.
// Colour is resolved by the browser through a canvas fill, which reads `oklch()`,
// `color-mix()` and plain hex alike.
//
// ═══════════════════════════════════════════════════════════════════════════════

/** WCAG AA for text below 18.66px bold / 24px regular. */
const AA_TEXT = 4.5;

/**
 * Apply a theme, and let everything that changes colour finish changing it.
 *
 * The custom properties behind the theme switch instantly, but the surfaces and the
 * text that use them transition — the bar's surface over `duration(xslow)`, the
 * footer's links over `duration(fast)`. Measured inside that window the text is
 * already the new theme's colour while its background is still the old theme's, and
 * the pair (white on light glass, say) belongs to no theme a visitor can sit and read.
 *
 * This used to wait on `.site-nav`'s animations only, which was enough for the header
 * and nothing else: the footer spec measured a link mid-fade at 2.31:1 and failed on
 * two runs in three, a genuine-looking colour failure that no theme has. Waiting on
 * every *transition* the document owns covers the whole page — animations are excluded
 * on purpose, because the hero's ken-burns and the bar's entrance never finish and the
 * wait below would sit there until the timeout gave up on it.
 */
const setTheme = async (page: Page, theme: "light" | "dark") => {
  await page.evaluate(async (value) => {
    document.documentElement.setAttribute("data-theme", value);
    window.scrollTo(0, 0);

    const frames = () =>
      new Promise<void>((resolve) => {
        requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
      });

    // A frame for the attribute to take effect, then whatever transitions it started.
    await frames();
    await Promise.race([
      Promise.all(
        document
          .getAnimations()
          .filter((motion) => motion instanceof CSSTransition)
          .map((motion) => motion.finished.catch(() => undefined)),
      ),
      new Promise((resolve) => setTimeout(resolve, 1_000)),
    ]);
    await frames();
  }, theme);
};

type Sample = {
  selector: string;
  ratio: number;
  foreground: string;
  background: string;
};

/**
 * Resolve each selector's rendered foreground against the surface the way a
 * contrast audit does: composite every translucent background between the text
 * and the first opaque one. Runs in the page.
 */
const measureText = (selectors: string[]) => {
  const canvas = document.createElement("canvas");
  canvas.width = 1;
  canvas.height = 1;
  const context = canvas.getContext("2d", { willReadFrequently: true });
  if (!context) throw new Error("no 2d context");

  type Rgba = { r: number; g: number; b: number; a: number };

  const toRgba = (css: string): Rgba => {
    context.clearRect(0, 0, 1, 1);
    context.fillStyle = css;
    context.fillRect(0, 0, 1, 1);
    const [r = 0, g = 0, b = 0, alpha = 255] = context.getImageData(0, 0, 1, 1).data;
    return { r, g, b, a: alpha / 255 };
  };

  const over = (top: Rgba, bottom: Rgba): Rgba => ({
    r: top.r * top.a + bottom.r * (1 - top.a),
    g: top.g * top.a + bottom.g * (1 - top.a),
    b: top.b * top.a + bottom.b * (1 - top.a),
    a: 1,
  });

  const show = (colour: Rgba) =>
    `rgb(${[colour.r, colour.g, colour.b].map((value) => Math.round(value)).join(" ")})`;

  const linear = (channel: number) => {
    const value = channel / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  };
  const luminance = (colour: Rgba) =>
    0.2126 * linear(colour.r) + 0.7152 * linear(colour.g) + 0.0722 * linear(colour.b);
  const contrast = (a: Rgba, b: Rgba) => {
    const [high, low] = [luminance(a), luminance(b)].sort((x, y) => y - x);
    return (high + 0.05) / (low + 0.05);
  };

  const backdrop = (element: Element): Rgba => {
    const layers: Rgba[] = [];
    for (let node: Element | null = element; node; node = node.parentElement) {
      const layer = toRgba(getComputedStyle(node).backgroundColor);
      if (layer.a > 0) layers.push(layer);
      if (layer.a >= 1) break;
    }
    // Outermost first, so each closer layer paints over the one behind it.
    return layers
      .reverse()
      .reduce<Rgba>((surface, layer) => over(layer, surface), { r: 255, g: 255, b: 255, a: 1 });
  };

  return selectors.flatMap((selector): Sample[] => {
    const element = document.querySelector(selector);
    if (!element) return [];

    const surface = backdrop(element);
    const foreground = over(toRgba(getComputedStyle(element).color), surface);
    return [
      {
        selector,
        ratio: contrast(foreground, surface),
        foreground: show(foreground),
        background: show(surface),
      },
    ];
  });
};

const worstOf = (sampled: Sample[]) =>
  sampled.reduce(
    (worst, sample) => (sample.ratio < worst.ratio ? sample : worst),
    sampled[0] as Sample,
  );

test.describe("Contrast", () => {
  for (const theme of ["light", "dark"] as const) {
    // `mobilePage`: the viewport the audit reported the footer failure from.
    test(`the footer's brand links reach AA in ${theme}`, async ({ mobilePage: page }) => {
      await setTheme(page, theme);

      // "Built with Rust & Leptos" — small text, so 4.5:1 applies, not 3:1.
      const sampled = (await page.evaluate(measureText, [
        ".footer__tech--rust",
        ".footer__tech--leptos",
      ])) as Sample[];

      expect(sampled.length).toBe(2);
      const worst = worstOf(sampled);
      console.log(`${theme} footer brand links: ${worst.ratio.toFixed(2)}:1 — ${worst.selector}`);
      expect(
        worst.ratio,
        `${theme} — ${worst.selector}: ${worst.foreground} on ${worst.background}`,
      ).toBeGreaterThanOrEqual(AA_TEXT);
    });

    // `desktopPage`: where the header is white-on-transparent over the hero, the
    // state Lighthouse reports. This checks what the audit can compute — the
    // header's own background — not the photograph.
    test(`the header's text reaches AA against the header in ${theme}`, async ({
      desktopPage: page,
    }) => {
      await setTheme(page, theme);

      const sampled = (await page.evaluate(measureText, [
        ".site-nav__link",
        ".spotlight__shortcut",
      ])) as Sample[];

      // The nav link must exist; the ⌘K hint is checked when the header renders
      // one, so this cannot fail over a layout that legitimately omits it.
      expect(sampled.length).toBeGreaterThanOrEqual(1);
      expect(sampled[0]?.selector).toBe(".site-nav__link");
      const worst = worstOf(sampled);
      console.log(`${theme} header text: ${worst.ratio.toFixed(2)}:1 — ${worst.selector}`);
      expect(
        worst.ratio,
        `${theme} — ${worst.selector}: ${worst.foreground} on ${worst.background}`,
      ).toBeGreaterThanOrEqual(AA_TEXT);
    });
  }

  test("white nav links stay readable over a white hero", async ({ desktopPage: page }) => {
    await setTheme(page, "light");

    // The worst input, pinned: a white hero. The slides sit below the scrim, so a
    // white layer inserted into the backdrop paints exactly what the brightest
    // possible photograph would, whatever the carousel is showing.
    await page.evaluate(() => {
      const backdrop = document.querySelector(".hero__backdrop");
      if (!backdrop) throw new Error("no hero backdrop");
      const white = document.createElement("div");
      white.style.cssText = "position:absolute;inset:0;background:#ffffff;z-index:0";
      backdrop.append(white);
    });

    // Hide the labels so the strip is background only — the brightest pixel in it
    // is then the surface the text has to survive.
    await page.addStyleTag({ content: ".site-nav__link { visibility: hidden !important; }" });

    const links = page.locator(".site-nav__link");
    const count = await links.count();
    expect(count).toBeGreaterThan(0);
    const textColor = await links.first().evaluate((node) => getComputedStyle(node).color);

    let worst = Number.POSITIVE_INFINITY;
    for (let index = 0; index < count; index += 1) {
      const box = await links.nth(index).boundingBox();
      if (!box) continue;

      const strip = await page.screenshot({ clip: box });
      const ratio = (await page.evaluate(
        async ({ dataUrl, color }) => {
          const image = new Image();
          image.src = dataUrl;
          await image.decode();

          const canvas = document.createElement("canvas");
          canvas.width = image.width;
          canvas.height = image.height;
          const context = canvas.getContext("2d", { willReadFrequently: true });
          if (!context) throw new Error("no 2d context");
          context.drawImage(image, 0, 0);
          const { data } = context.getImageData(0, 0, canvas.width, canvas.height);

          const swatch = document.createElement("canvas");
          swatch.width = 1;
          swatch.height = 1;
          const swatchContext = swatch.getContext("2d", { willReadFrequently: true });
          if (!swatchContext) throw new Error("no 2d context");
          swatchContext.fillStyle = color;
          swatchContext.fillRect(0, 0, 1, 1);
          const [tr = 0, tg = 0, tb = 0] = swatchContext.getImageData(0, 0, 1, 1).data;

          const linear = (channel: number) => {
            const value = channel / 255;
            return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
          };
          const textLuminance = 0.2126 * linear(tr) + 0.7152 * linear(tg) + 0.0722 * linear(tb);

          let result = Number.POSITIVE_INFINITY;
          for (let pixel = 0; pixel < data.length; pixel += 4) {
            const background =
              0.2126 * linear(data[pixel] ?? 0) +
              0.7152 * linear(data[pixel + 1] ?? 0) +
              0.0722 * linear(data[pixel + 2] ?? 0);
            const [high, low] =
              textLuminance > background
                ? [textLuminance, background]
                : [background, textLuminance];
            const candidate = (high + 0.05) / (low + 0.05);
            if (candidate < result) result = candidate;
          }
          return result;
        },
        { dataUrl: `data:image/png;base64,${strip.toString("base64")}`, color: textColor },
      )) as number;

      worst = Math.min(worst, ratio);
    }

    console.log(`white nav text over a white hero: ${worst.toFixed(2)}:1 (${textColor})`);
    expect(worst, `white nav text over a white hero: ${worst.toFixed(2)}:1`).toBeGreaterThanOrEqual(
      AA_TEXT,
    );
  });
});

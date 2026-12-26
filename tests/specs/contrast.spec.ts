import { expect, test } from "../fixtures/base";

// ═══════════════════════════════════════════════════════════════════════════════
// Contrast — WCAG AA for the two places a Lighthouse audit flagged
// ───────────────────────────────────────────────────────────────────────────────
//
// The audit named `a.footer__tech` (mobile) and `a.site-nav__link` (desktop).
// The footer was failing: Rust's brand orange measured 4.28:1 and Leptos' red
// 4.08:1 on the light page background, against the 4.5:1 AA needs for small
// text. The nav passed once the hero gained its scrim — but only because of a
// photograph, which is exactly the kind of thing a future photograph can undo.
//
// So both are measured here rather than asserted in a comment. Colour is
// resolved by the browser through a canvas fill, which reads `oklch()`,
// `color-mix()` and plain hex alike, so this file never parses a colour syntax
// of its own.
//
// ═══════════════════════════════════════════════════════════════════════════════

/** WCAG AA for text below 18.66px bold / 24px regular. */
const AA_TEXT = 4.5;

type Sample = {
  selector: string;
  ratio: number;
  foreground: string;
  background: string;
};

/**
 * Resolve each selector's rendered foreground against the background painted
 * behind it. Runs in the page.
 */
const measureText = (selectors: string[]) => {
  const canvas = document.createElement("canvas");
  canvas.width = 1;
  canvas.height = 1;
  const context = canvas.getContext("2d", { willReadFrequently: true });
  if (!context) throw new Error("no 2d context");

  const toRgb = (css: string): [number, number, number] => {
    context.clearRect(0, 0, 1, 1);
    context.fillStyle = css;
    context.fillRect(0, 0, 1, 1);
    const [r = 0, g = 0, b = 0] = context.getImageData(0, 0, 1, 1).data;
    return [r, g, b];
  };

  const opaque = (css: string) => {
    const match = /rgba?\(([^)]+)\)/.exec(css);
    if (!match?.[1]) return true;
    const parts = match[1].split(/[,\s/]+/).filter(Boolean);
    return parts.length <= 3 || Number(parts[3]) >= 1;
  };

  const linear = (channel: number) => {
    const value = channel / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  };
  const luminance = ([r, g, b]: [number, number, number]) =>
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);

  const contrast = (a: number, b: number) => {
    const [high, low] = a > b ? [a, b] : [b, a];
    return (high + 0.05) / (low + 0.05);
  };

  return selectors.flatMap((selector): Sample[] => {
    const element = document.querySelector(selector);
    if (!element) return [];

    // The footer paints no background of its own: the surface belongs to <body>.
    let surface = "rgb(255, 255, 255)";
    for (let node: Element | null = element; node; node = node.parentElement) {
      const candidate = getComputedStyle(node).backgroundColor;
      if (opaque(candidate)) {
        surface = candidate;
        break;
      }
    }

    const foreground = getComputedStyle(element).color;
    return [
      {
        selector,
        ratio: contrast(luminance(toRgb(foreground)), luminance(toRgb(surface))),
        foreground,
        background: surface,
      },
    ];
  });
};

test.describe("Contrast", () => {
  for (const theme of ["light", "dark"] as const) {
    // `mobilePage`: the viewport the audit reported the failure from.
    test(`the footer's brand links reach AA in ${theme}`, async ({ mobilePage: page }) => {
      await page.evaluate((value) => {
        document.documentElement.setAttribute("data-theme", value);
      }, theme);

      // "Built with Rust & Leptos" — small text, so 4.5:1 applies, not 3:1.
      const sampled = (await page.evaluate(measureText, [
        ".footer__tech--rust",
        ".footer__tech--leptos",
      ])) as Sample[];

      expect(sampled.length).toBe(2);
      let worst = Number.POSITIVE_INFINITY;
      let detail = "";
      for (const sample of sampled) {
        if (sample.ratio < worst) {
          worst = sample.ratio;
          detail = `${sample.selector}: ${sample.foreground} on ${sample.background}`;
        }
      }
      console.log(`${theme} footer brand links: ${worst.toFixed(2)}:1 — ${detail}`);
      expect(worst, `${theme} — ${detail}`).toBeGreaterThanOrEqual(AA_TEXT);
    });
  }

  // `desktopPage`: the viewport where the header is transparent and the links
  // are white — the state the audit flagged.
  test("white nav links stay readable over a white hero", async ({ desktopPage: page }) => {
    await page.evaluate(() => {
      document.documentElement.setAttribute("data-theme", "light");
      window.scrollTo(0, 0);
    });

    // The worst input, pinned: a white hero. The slides sit below the scrim, so
    // a white layer inserted into the backdrop paints exactly what the brightest
    // possible photograph would, whatever the carousel is showing.
    await page.evaluate(() => {
      const backdrop = document.querySelector(".hero__backdrop");
      if (!backdrop) throw new Error("no hero backdrop");
      const white = document.createElement("div");
      white.id = "contrast-probe";
      white.style.cssText = "position:absolute;inset:0;background:#ffffff;z-index:0";
      backdrop.append(white);
    });

    // Hide the labels so the strip is background only — the brightest pixel in
    // it is then the surface the text has to survive.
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
    expect(
      worst,
      `white nav text over a white hero: ${worst.toFixed(2)}:1 (${textColor})`,
    ).toBeGreaterThanOrEqual(AA_TEXT);
  });
});

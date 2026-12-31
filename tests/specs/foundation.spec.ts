import { expect, test } from "../fixtures/base";

test.describe("Page foundation", () => {
  test("has correct title", async ({ homePage: page }) => {
    // The wordmark, not the crate name: `Craole-CC` was what the shell happened to say,
    // and every route said it. See `metadata.spec.ts` for the per-route assertions.
    await expect(page).toHaveTitle("Craole.CC — Creative Engineering & Visual Narrative");
  });

  test("returns 200 on homepage", async ({ page }) => {
    const response = await page.goto("/");
    expect(response?.status()).toBe(200);
  });

  test("homepage has no areas or explore card section", async ({ homePage: page }) => {
    expect(await page.locator(".areas__card").count()).toBe(0);
    expect(await page.locator(".explore").count()).toBe(0);
  });

  test("the monospace face loads, and is the one code is set in", async ({ homePage: page }) => {
    // A `@font-face` that 404s is invisible: the browser falls back to the system
    // monospace, the page looks almost right, and nothing in the build notices. Asking
    // the font set directly is the only check that fails when the file is not there.
    const mono = await page.evaluate(async () => {
      const faces = await document.fonts.load("400 16px Lilex");
      await document.fonts.ready;

      const code = document.createElement("code");
      code.textContent = "docker compose up -d --build";
      document.body.append(code);
      const family = getComputedStyle(code).fontFamily;
      code.remove();

      return { family, statuses: faces.map((face) => face.status) };
    });

    expect(mono.statuses, "Lilex did not load — check /fonts/lilex-latin-variable.woff2").toEqual([
      "loaded",
    ]);
    expect(mono.family).toContain("Lilex");
  });

  test("has no console errors on load", async ({ page }) => {
    // Leptos hot-reload tries ws://127.0.0.1:3006 in dev builds; the socket is not part of
    // what a visitor loads, so its connection error is filtered rather than asserted.
    const devNoise = /live[_-]?reload|WebSocket/i;
    const errors: string[] = [];
    page.on("console", (msg) => {
      if (msg.type() === "error" && !devNoise.test(msg.text())) errors.push(msg.text());
    });
    await page.goto("/");
    expect(errors).toHaveLength(0);
  });
});

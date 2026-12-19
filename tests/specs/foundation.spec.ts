import { expect, test } from "../fixtures/base";

test.describe("Page foundation", () => {
  test("has correct title", async ({ homePage: page }) => {
    await expect(page).toHaveTitle("Craole-CC");
  });

  test("returns 200 on homepage", async ({ page }) => {
    const response = await page.goto("/");
    expect(response?.status()).toBe(200);
  });

  test("homepage has no areas or explore card section", async ({ homePage: page }) => {
    expect(await page.locator(".areas__card").count()).toBe(0);
    expect(await page.locator(".explore").count()).toBe(0);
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

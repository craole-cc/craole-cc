# Test report

- **Run:** 20261219T164511Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** ee4cf00
- **Working tree:** 1 modified path(s)
- **Command:** `cargo xtask test --e2e --browser=chromium --kill-port`
- **Result:** **FAIL**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| playwright | `pnpm exec playwright test --project=chromium` | FAIL | 117s | `target/test-reports/20261219T164511Z/playwright.log` |

## Failures
- `playwright`:
  - `[chromium] › specs/accessibility.spec.ts:4:3 › Accessibility › page has exactly one main landmark`
  - `[chromium] › specs/accessibility.spec.ts:10:3 › Accessibility › page has a labelled primary nav landmark`
  - `[chromium] › specs/accessibility.spec.ts:14:3 › Accessibility › page has a footer landmark ────`
  - `[chromium] › specs/accessibility.spec.ts:18:3 › Accessibility › images have alt attributes ────`
  - `[chromium] › specs/accessibility.spec.ts:27:3 › Accessibility › theme button has an accessible label`
  - `[chromium] › specs/accessibility.spec.ts:33:3 › Accessibility › focus is visible on interactive elements`
  - `[chromium] › specs/footer.spec.ts:8:3 › Footer › footer is present ────────────────────────────`
  - `[chromium] › specs/footer.spec.ts:12:3 › Footer › divider lines are present ───────────────────`
  - `[chromium] › specs/footer.spec.ts:17:3 › Footer › dot divider accent dot is present ───────────`
  - `[chromium] › specs/footer.spec.ts:21:3 › Footer › social icons are present ───────────────────`
  - `[chromium] › specs/footer.spec.ts:27:3 › Footer › footer page links are present ──────────────`
  - `[chromium] › specs/footer.spec.ts:33:3 › Footer › copyright alias name is visible ────────────`
  - `[chromium] › specs/footer.spec.ts:40:3 › Footer › Rust and Leptos tech credit links are present`
  - `[chromium] › specs/foundation.spec.ts:4:3 › Page foundation › has correct title ──────────────`
  - `[chromium] › specs/foundation.spec.ts:8:3 › Page foundation › returns 200 on homepage ────────`
  - `[chromium] › specs/foundation.spec.ts:13:3 › Page foundation › homepage has no areas or explore card section`
  - `[chromium] › specs/foundation.spec.ts:18:3 › Page foundation › has no console errors on load ─`
  - `[chromium] › specs/hero.spec.ts:4:3 › Hero section › hero section is present ─────────────────`
  - `[chromium] › specs/hero.spec.ts:8:3 › Hero section › hero has a visible headline ─────────────`
  - `[chromium] › specs/hero.spec.ts:15:3 › Hero section › hero has a visible subheadline ─────────`
  - `[chromium] › specs/hero.spec.ts:19:3 › Hero section › hero scroll hint is present and links to the content below`
  - `[chromium] › specs/hero.spec.ts:25:3 › Hero section › hero scroll hint fades out after scrolling`
  - `[chromium] › specs/navigation.spec.ts:4:3 › Navigation › site-nav is present and fixed ───────`
  - `[chromium] › specs/navigation.spec.ts:11:3 › Navigation › exactly one brand image is visible ─`
  - `[chromium] › specs/navigation.spec.ts:29:3 › Navigation › nav acquires --scrolled modifier after scrolling`
  - `[chromium] › specs/navigation.spec.ts:36:3 › Navigation › section pages link back home ───────`
  - `[chromium] › specs/navigation.spec.ts:48:3 › Navigation › back link sits on the same rail on section and article pages`
  - `[chromium] › specs/navigation.spec.ts:78:3 › Navigation › nav links are present on desktop ───`
  - `[chromium] › specs/responsive.spec.ts:4:3 › Responsive layout › hamburger menu is visible on mobile`
  - `[chromium] › specs/responsive.spec.ts:8:3 › Responsive layout › hamburger menu is hidden on desktop`
  - `[chromium] › specs/responsive.spec.ts:12:3 › Responsive layout › mobile drawer opens on hamburger click`
  - `[chromium] › specs/responsive.spec.ts:19:3 › Responsive layout › hero headline is visible on mobile`
  - `[chromium] › specs/responsive.spec.ts:23:3 › Responsive layout › hero headline is visible on desktop`
  - `[chromium] › specs/theme.spec.ts:4:3 › Theme switcher › theme button is present in nav controls`
  - `[chromium] › specs/theme.spec.ts:8:3 › Theme switcher › clicking theme button opens the dropdown`
  - `[chromium] › specs/theme.spec.ts:13:3 › Theme switcher › theme options are present in dropdown`
  - `[chromium] › specs/theme.spec.ts:19:3 › Theme switcher › selecting dark sets data-theme attribute`
  - `[chromium] › specs/theme.spec.ts:25:3 › Theme switcher › selecting light sets data-theme attribute`

## Hint
- Playwright's browser build does not match the installed package, so every spec failed at launch. Run `pnpm exec playwright install chromium` (never `--with-deps` on NixOS), then re-run.

## Tail of `playwright`
```text
    Error Context: test-results/theme-Theme-switcher-selec-649e1-k-sets-data-theme-attribute-chromium/error-context.md

  38) [chromium] › specs/theme.spec.ts:25:3 › Theme switcher › selecting light sets data-theme attribute 

    Error: browserType.launch: Executable doesn't exist at /home/craole-cc/.cache/ms-playwright/chromium_headless_shell-1259/chrome-headless-shell-linux-arm64/chrome-headless-shell
    ╔════════════════════════════════════════════════════════════╗
    ║ Looks like Playwright was just installed or updated.       ║
    ║ Please run the following command to download new browsers: ║
    ║                                                            ║
    ║     pnpm exec playwright install                           ║
    ║                                                            ║
    ║ <3 Playwright Team                                         ║
    ╚════════════════════════════════════════════════════════════╝

    Error Context: test-results/theme-Theme-switcher-selec-52455-t-sets-data-theme-attribute-chromium/error-context.md

  38 failed
    [chromium] › specs/accessibility.spec.ts:4:3 › Accessibility › page has exactly one main landmark 
    [chromium] › specs/accessibility.spec.ts:10:3 › Accessibility › page has a labelled primary nav landmark 
    [chromium] › specs/accessibility.spec.ts:14:3 › Accessibility › page has a footer landmark ─────
    [chromium] › specs/accessibility.spec.ts:18:3 › Accessibility › images have alt attributes ─────
    [chromium] › specs/accessibility.spec.ts:27:3 › Accessibility › theme button has an accessible label 
    [chromium] › specs/accessibility.spec.ts:33:3 › Accessibility › focus is visible on interactive elements 
    [chromium] › specs/footer.spec.ts:8:3 › Footer › footer is present ─────────────────────────────
    [chromium] › specs/footer.spec.ts:12:3 › Footer › divider lines are present ────────────────────
    [chromium] › specs/footer.spec.ts:17:3 › Footer › dot divider accent dot is present ────────────
    [chromium] › specs/footer.spec.ts:21:3 › Footer › social icons are present ─────────────────────
    [chromium] › specs/footer.spec.ts:27:3 › Footer › footer page links are present ────────────────
    [chromium] › specs/footer.spec.ts:33:3 › Footer › copyright alias name is visible ──────────────
    [chromium] › specs/footer.spec.ts:40:3 › Footer › Rust and Leptos tech credit links are present 
    [chromium] › specs/foundation.spec.ts:4:3 › Page foundation › has correct title ────────────────
    [chromium] › specs/foundation.spec.ts:8:3 › Page foundation › returns 200 on homepage ──────────
    [chromium] › specs/foundation.spec.ts:13:3 › Page foundation › homepage has no areas or explore card section 
    [chromium] › specs/foundation.spec.ts:18:3 › Page foundation › has no console errors on load ───
    [chromium] › specs/hero.spec.ts:4:3 › Hero section › hero section is present ───────────────────
    [chromium] › specs/hero.spec.ts:8:3 › Hero section › hero has a visible headline ───────────────
    [chromium] › specs/hero.spec.ts:15:3 › Hero section › hero has a visible subheadline ───────────
    [chromium] › specs/hero.spec.ts:19:3 › Hero section › hero scroll hint is present and links to the content below 
    [chromium] › specs/hero.spec.ts:25:3 › Hero section › hero scroll hint fades out after scrolling 
    [chromium] › specs/navigation.spec.ts:4:3 › Navigation › site-nav is present and fixed ─────────
    [chromium] › specs/navigation.spec.ts:11:3 › Navigation › exactly one brand image is visible ───
    [chromium] › specs/navigation.spec.ts:29:3 › Navigation › nav acquires --scrolled modifier after scrolling 
    [chromium] › specs/navigation.spec.ts:36:3 › Navigation › section pages link back home ─────────
    [chromium] › specs/navigation.spec.ts:48:3 › Navigation › back link sits on the same rail on section and article pages 
    [chromium] › specs/navigation.spec.ts:78:3 › Navigation › nav links are present on desktop ─────
    [chromium] › specs/responsive.spec.ts:4:3 › Responsive layout › hamburger menu is visible on mobile 
    [chromium] › specs/responsive.spec.ts:8:3 › Responsive layout › hamburger menu is hidden on desktop 
    [chromium] › specs/responsive.spec.ts:12:3 › Responsive layout › mobile drawer opens on hamburger click 
    [chromium] › specs/responsive.spec.ts:19:3 › Responsive layout › hero headline is visible on mobile 
    [chromium] › specs/responsive.spec.ts:23:3 › Responsive layout › hero headline is visible on desktop 
    [chromium] › specs/theme.spec.ts:4:3 › Theme switcher › theme button is present in nav controls 
    [chromium] › specs/theme.spec.ts:8:3 › Theme switcher › clicking theme button opens the dropdown 
    [chromium] › specs/theme.spec.ts:13:3 › Theme switcher › theme options are present in dropdown ─
    [chromium] › specs/theme.spec.ts:19:3 › Theme switcher › selecting dark sets data-theme attribute 
    [chromium] › specs/theme.spec.ts:25:3 › Theme switcher › selecting light sets data-theme attribute 

To open last HTML report run:
[36m[39m
[36m  pnpm exec playwright show-report[39m
[36m[39m
```

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

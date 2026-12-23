# Test report

- **Run:** 20261223T134817Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 2b5d7a0
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed --url https://craole.cc`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse https://craole.cc/` | pass | 43s | — |

## PageSpeed

Measured against `https://craole.cc/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 70 | 96 | 100 |
| desktop | 89 | 96 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 1.1 s | 0 | 5,000 ms | Total size was 1,313 KiB | 20 |
| desktop | 0.4 s | 0 | 260 ms | Total size was 4,327 KiB | 25 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [div.footer__copyright > small.footer__meta > p > a.footer__tech] [div.footer__copyright > small.footer__meta > p > a.footer__tech]
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

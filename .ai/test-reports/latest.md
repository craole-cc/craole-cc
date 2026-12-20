# Test report

- **Run:** 20261220T175722Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 591ca2a
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3215/` | pass | 57s | — |

## PageSpeed

Measured against `http://127.0.0.1:3215/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 46 | 96 | 100 |
| desktop | 81 | 96 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 10.3 s | 0 | 2,160 ms | Total size was 1,786 KiB | 19 |
| desktop | 3.3 s | 0 | 10 ms | Total size was 4,399 KiB | 23 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [div.footer__copyright > small.footer__meta > p > a.footer__tech] [div.footer__copyright > small.footer__meta > p > a.footer__tech]
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

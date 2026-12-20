# Test report

- **Run:** 20261220T134032Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** ae53f88
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3215/` | pass | 747s | — |

## PageSpeed

Measured against `http://127.0.0.1:3215/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 41 | 96 | 100 |
| desktop | 79 | 96 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 15.0 s | 0 | 5,090 ms | Total size was 3,371 KiB | 23 |
| desktop | 3.3 s | 0 | 110 ms | Total size was 4,396 KiB | 23 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [div.footer__copyright > small.footer__meta > p > a.footer__tech] [div.footer__copyright > small.footer__meta > p > a.footer__tech]
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

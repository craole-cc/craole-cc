# Test report

- **Run:** 20261222T213507Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 706d411
- **Working tree:** 1 modified path(s)
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3215/` | pass | 274s | — |

## PageSpeed

Measured against `http://127.0.0.1:3215/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 46 | 96 | 100 |
| desktop | 83 | 96 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 8.3 s | 0 | 2,970 ms | Total size was 1,472 KiB | 20 |
| desktop | 3.0 s | 0 | 20 ms | Total size was 4,082 KiB | 24 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [div.footer__copyright > small.footer__meta > p > a.footer__tech] [div.footer__copyright > small.footer__meta > p > a.footer__tech]
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

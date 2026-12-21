# Test report

- **Run:** 20261221T154804Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 7a32775
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed --url https://craole.cc`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse https://craole.cc` | pass | 24s | — |

## PageSpeed

Measured against `https://craole.cc`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 46 | 96 | 100 |
| desktop | 84 | 96 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 10.2 s | 0 | 2,230 ms | Total size was 1,785 KiB | 19 |
| desktop | 2.8 s | 0 | 30 ms | Total size was 4,394 KiB | 23 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [div.footer__copyright > small.footer__meta > p > a.footer__tech] [div.footer__copyright > small.footer__meta > p > a.footer__tech]
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

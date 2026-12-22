# Test report

- **Run:** 20261222T213943Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 847ad15
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3215/log/hello-craole-cc` | pass | 250s | — |

## PageSpeed

Measured against `http://127.0.0.1:3215/log/hello-craole-cc`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 96 | 96 | 100 |
| desktop | 100 | 96 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 0.9 s | 0.003 | 220 ms | Total size was 1,007 KiB | 24 |
| desktop | 0.2 s | 0.002 | 0 ms | Total size was 1,007 KiB | 24 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [section.readable > article.post > header.post__header > p.post__meta] [div.footer__copyright > small.footer__meta > p > a.footer__tech]
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

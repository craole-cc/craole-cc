# Test report

- **Run:** 20261220T042613Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 0bccfa1
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3215/` | pass | 259s | — |

## PageSpeed

Measured against `http://127.0.0.1:3215/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 45 | 96 | 100 |
| desktop | 82 | 96 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 10.4 s | 0 | 2,730 ms | Total size was 1,849 KiB | 20 |
| desktop | 3.3 s | 0 | 50 ms | Total size was 4,395 KiB | 24 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [section#contact > div.contact-section__inner > form#contact-form > p.contact-section__note] [div.footer__info > div.footer__copyright > small.footer__meta > p]
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]
- label-content-name-mismatch: Elements with visible text labels do not have matching accessible names. [header.site-nav > div.site-nav__inner > div.site-nav__controls > button.spotlight__trigger]

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

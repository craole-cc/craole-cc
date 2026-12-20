# Test report

- **Run:** 20261220T011845Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 705531a
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3205/` | pass | 27s | — |

## PageSpeed

Measured against `http://127.0.0.1:3205/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 47 | 94 | 100 |
| desktop | 81 | 94 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 10.5 s | 0 | 1,880 ms | Total size was 1,850 KiB | 20 |
| desktop | 3.3 s | 0 | 30 ms | Total size was 4,396 KiB | 24 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [section.vision > div.vision__inner > div.vision__label > span] [section.home-highlights > div.home-highlights__header > div > p.home-highlights__eyebrow]
- heading-order: Heading elements are not in a sequentially-descending order [a > div.discipline__inner > div.discipline__body > h3.discipline__title]
- svg-img-alt: SVG elements with an `img` role do not have an accessible text alternative [div.theme-dropdown > button.theme-btn > div > svg] [div.site-nav__controls > button.site-nav__menu-btn > div > svg]
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]
- heading-order: Heading elements are not in a sequentially-descending order [a > div.discipline__inner > div.discipline__body > h3.discipline__title]
- svg-img-alt: SVG elements with an `img` role do not have an accessible text alternative [div.theme-dropdown > button.theme-btn > div > svg] [a.footer__social-link > span.footer__social-icon > div.brand-gmail > svg]
- label-content-name-mismatch: Elements with visible text labels do not have matching accessible names. [header.site-nav > div.site-nav__inner > div.site-nav__controls > button.spotlight__trigger]

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

# Test report

- **Run:** 20261220T182021Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 4276f3a
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed --url https://craole.cc`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse https://craole.cc` | pass | 29s | — |

## PageSpeed

Measured against `https://craole.cc`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 44 | 94 | 91 |
| desktop | 94 | 94 | 91 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 39.1 s | 0 | 2,380 ms | Total size was 7,510 KiB | 31 |
| desktop | 0.4 s | 0 | 150 ms | Total size was 9,096 KiB | 35 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [section.vision > div.vision__inner > div.vision__label > span] [section.home-highlights > div.home-highlights__header > div > p.home-highlights__eyebrow]
- heading-order: Heading elements are not in a sequentially-descending order [a > div.discipline__inner > div.discipline__body > h3.discipline__title]
- svg-img-alt: SVG elements with an `img` role do not have an accessible text alternative [div.theme-dropdown > button.theme-btn > div > svg] [div.site-nav__controls > button.site-nav__menu-btn > div > svg]
- meta-description: Document does not have a meta description
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio. [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link] [header.site-nav > div.site-nav__inner > nav#primary-nav > a.site-nav__link]
- heading-order: Heading elements are not in a sequentially-descending order [a > div.discipline__inner > div.discipline__body > h3.discipline__title]
- svg-img-alt: SVG elements with an `img` role do not have an accessible text alternative [div.theme-dropdown > button.theme-btn > div > svg] [a.footer__social-link > span.footer__social-icon > div.brand-gmail > svg]
- label-content-name-mismatch: Elements with visible text labels do not have matching accessible names. [header.site-nav > div.site-nav__inner > div.site-nav__controls > button.spotlight__trigger]
- meta-description: Document does not have a meta description

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

# Test report

- **Run:** 20261220T003655Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** ade6040
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3205/` | pass | 28s | — |

## PageSpeed

Measured against `http://127.0.0.1:3205/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 46 | 94 | 100 |
| desktop | 81 | 94 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 10.6 s | 0 | 2,310 ms | Total size was 1,853 KiB | 20 |
| desktop | 3.3 s | 0 | 20 ms | Total size was 4,394 KiB | 24 |

Audits still failing:
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio.
- heading-order: Heading elements are not in a sequentially-descending order
- svg-img-alt: SVG elements with an `img` role do not have an accessible text alternative
- color-contrast: Background and foreground colors do not have a sufficient contrast ratio.
- heading-order: Heading elements are not in a sequentially-descending order
- svg-img-alt: SVG elements with an `img` role do not have an accessible text alternative
- label-content-name-mismatch: Elements with visible text labels do not have matching accessible names.

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

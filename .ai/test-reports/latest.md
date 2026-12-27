# Test report

- **Run:** 20261227T140254Z
- **Branch:** main
- **Commit:** f8f5f52
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3215/` | pass | 287s | — |

## PageSpeed

Measured against `http://127.0.0.1:3215/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 71 | 100 | 100 |
| desktop | 100 | 100 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 0.9 s | 0 | 2,710 ms | Total size was 1,777 KiB | 23 |
| desktop | 0.2 s | 0 | 40 ms | Total size was 4,514 KiB | 29 |

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

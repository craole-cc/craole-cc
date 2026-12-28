# Test report

- **Run:** 20261228T170312Z
- **Branch:** main
- **Commit:** 7b4296a
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3215/` | pass | 303s | — |

## PageSpeed

Measured against `http://127.0.0.1:3215/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |
| mobile | 94 | 100 | 100 |
| desktop | 100 | 100 | 100 |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |
| mobile | 1.0 s | 0 | 300 ms | Total size was 1,779 KiB | 23 |
| desktop | 0.3 s | 0 | 40 ms | Total size was 5,217 KiB | 29 |

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

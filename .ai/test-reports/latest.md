# Test report

- **Run:** 20261219T223932Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 65e9428
- **Working tree:** clean
- **Command:** `cargo xtask test --pagespeed`
- **Result:** **FAIL**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| pagespeed | `lighthouse http://127.0.0.1:3005/` | FAIL | 23s | — |

## PageSpeed

Measured against `http://127.0.0.1:3005/`.

| Viewport | Perf | A11y | SEO |
| --- | --- | --- | --- |

| Viewport | LCP | CLS | TBT | Weight | Req |
| --- | --- | --- | --- | --- | --- |

## Failures
- `pagespeed` — failed (see log)

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

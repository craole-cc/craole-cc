# Test report

- **Run:** 20261219T034638Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** 85575aa
- **Working tree:** 2 modified path(s)
- **Command:** `cargo xtask test --e2e --browser=chromium --reuse-server`
- **Result:** **PASS**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| playwright | `pnpm exec playwright test --project=chromium` | pass | 92s | `target/test-reports/20261219T034638Z/playwright.log` |

No failures.

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

# Test report

- **Run:** 20261219T053148Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** edbc0fa
- **Working tree:** 2 modified path(s)
- **Command:** `cargo xtask test --e2e --browser=chromium`
- **Result:** **FAIL**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| playwright | `pnpm exec playwright test --project=chromium` | FAIL | 184s | `target/test-reports/20261219T053148Z/playwright.log` |

## Failures
- `playwright` — failed (see log)

## Tail of `playwright`
```text
[WebServer]    Compiling zerovec v0.11.9
[WebServer]    Compiling futures-macro v0.3.34
[WebServer]    Compiling displaydoc v0.2.7
[WebServer]    Compiling thiserror-impl v2.0.21
[WebServer]    Compiling slab v0.4.12
[WebServer]    Compiling futures-task v0.3.34
[WebServer]    Compiling futures-io v0.3.34
[WebServer]    Compiling futures-util v0.3.34
[WebServer]    Compiling wasm-bindgen-macro v0.2.126
[WebServer]    Compiling serde_core v1.0.230
[WebServer]    Compiling errno v0.3.15
[WebServer]    Compiling pkg-config v0.3.34
[WebServer]    Compiling hashbrown v0.17.2
[WebServer]    Compiling signal-hook-registry v1.4.9
[WebServer]    Compiling indexmap v2.15.0
[WebServer]    Compiling tokio-macros v2.7.2
[WebServer]    Compiling zerofrom-derive v0.1.8
[WebServer]    Compiling rustversion v1.0.23
[WebServer]    Compiling icondata_core v0.1.0
[WebServer]    Compiling typenum v1.20.1
[WebServer]    Compiling once_cell v1.21.4
[WebServer]    Compiling tokio v1.54.2
[WebServer]    Compiling tinystr v0.8.5
[WebServer]    Compiling semver v1.0.28
[WebServer]    Compiling utf_types v1.0.0
[WebServer]    Compiling yoke-derive v0.8.4
[WebServer]    Compiling litemap v0.8.3
[WebServer]    Compiling zerofrom v0.1.8
[WebServer]    Compiling serde v1.0.230
[WebServer]    Compiling writeable v0.6.4
[WebServer]    Compiling icu_locale_core v2.4.0
[WebServer]    Compiling stable_deref_trait v1.2.1
[WebServer]    Compiling js-sys v0.3.103
[WebServer]    Compiling yoke v0.8.4
[WebServer]    Compiling utf8_iter v1.1.0
[WebServer]    Compiling rustc_version v0.4.1
[WebServer]    Compiling zerovec-derive v0.11.7
[WebServer]    Compiling zerotrie v0.2.5
[WebServer]    Compiling potential_utf v0.1.6
[WebServer]    Compiling log v0.4.35
[WebServer]    Compiling icu_normalizer_data v2.4.0
[WebServer]    Compiling icu_collections v2.4.0
[WebServer]    Compiling smallvec v1.16.6
[WebServer]    Compiling zerovec v0.11.9
[WebServer]    Compiling icu_provider v2.4.0
[WebServer]    Compiling icu_properties_data v2.4.0
[WebServer]    Compiling displaydoc v0.2.7
[WebServer]    Compiling tracing-attributes v0.1.32
[WebServer]    Compiling unicode-segmentation v1.14.0
[WebServer]    Compiling convert_case v0.11.0
[WebServer]    Compiling tracing-core v0.1.37
[WebServer]    Compiling autocfg v1.5.2
[WebServer]    Compiling tinystr v0.8.5
Error: Timed out waiting 180000ms from config.webServer.


To open last HTML report run:
[36m[39m
[36m  pnpm exec playwright show-report[39m
[36m[39m
```

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

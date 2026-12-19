# Test report

- **Run:** 20261219T054506Z
- **Branch:** arena/d9a2f2a5-craole-cc
- **Commit:** c6e2223
- **Working tree:** 2 modified path(s)
- **Command:** `cargo xtask test --e2e --browser=chromium`
- **Result:** **FAIL**

| Stage | Command | Result | Time | Log |
| --- | --- | --- | --- | --- |
| playwright | `pnpm exec playwright test --project=chromium` | FAIL | 182s | `target/test-reports/20261219T054506Z/playwright.log` |

## Failures
- `playwright` — failed (see log)

## Tail of `playwright`
```text
[WebServer]    Compiling cpufeatures v0.3.2
[WebServer]    Compiling html-escape v0.2.15
[WebServer]    Compiling ryu v1.0.23
[WebServer]    Compiling serde_urlencoded v0.7.1
[WebServer]    Compiling walkdir v2.5.1
[WebServer]    Compiling toml_parser v1.1.7+spec-1.1.0
[WebServer]    Compiling pin-project v1.2.0
[WebServer]    Compiling reactive_stores v0.4.4
[WebServer]    Compiling attribute-derive-macro v0.11.0
[WebServer]    Compiling quote-use v0.9.0
[WebServer]    Compiling manyhow v0.14.1
[WebServer]    Compiling tokio-tungstenite v0.29.0
[WebServer]    Compiling convert_case v0.6.0
[WebServer]    Compiling lock_api v0.4.14
[WebServer]    Compiling crypto-common v0.2.2
[WebServer]    Compiling sha2 v0.10.9
[WebServer]    Compiling block-buffer v0.12.2
[WebServer]    Compiling gloo-utils v0.2.0
[WebServer]    Compiling either_of v0.1.9
[WebServer]    Compiling axum-core v0.5.6
[WebServer]    Compiling gloo-net v0.6.0
[WebServer]    Compiling wasm-streams v0.5.0
[WebServer]    Compiling server_fn_macro_default v0.8.6
[WebServer]    Compiling string_cache_codegen v0.11.2
[WebServer]    Compiling oco_ref v0.2.1
[WebServer]    Compiling server_fn v0.8.13
[WebServer]    Compiling phf_codegen v0.14.0
[WebServer]    Compiling serde_qs v0.15.0
[WebServer]    Compiling serde_path_to_error v0.1.20
[WebServer]    Compiling leptos_macro v0.8.20
[WebServer]    Compiling typed-builder-macro v0.23.2
[WebServer]    Compiling aho-corasick v1.1.5
[WebServer]    Compiling pathdiff v0.2.3
[WebServer]    Compiling new_debug_unreachable v1.0.6
[WebServer]    Compiling const-str v1.1.0
[WebServer]    Compiling base16 v0.2.1
[WebServer]    Compiling base64 v0.22.1
[WebServer]    Compiling async-trait v0.1.92
[WebServer]    Compiling wasm_split_macros v0.2.2
[WebServer]    Compiling typed-builder v0.23.2
[WebServer]    Compiling leptos_hot_reload v0.8.7
[WebServer]    Compiling syn v3.0.10
[WebServer]    Compiling config v0.15.27
[WebServer]    Compiling web_atoms v0.3.0
[WebServer]    Compiling uuid v1.29.3
[WebServer]    Compiling parking_lot v0.12.5
[WebServer]    Compiling attribute-derive v0.11.0
[WebServer]    Compiling regex v1.13.2
[WebServer]    Compiling codee v0.3.5
[WebServer]    Compiling convert_case_extras v0.2.0
[WebServer]    Compiling leptos v0.8.23
[WebServer]    Compiling precomputed-hash v0.1.1
[WebServer]    Compiling async-once-cell v0.5.4
Error: Timed out waiting 180000ms from config.webServer.


To open last HTML report run:
[36m[39m
[36m  pnpm exec playwright show-report[39m
[36m[39m
```

Re-run with `cargo xtask test --<stage>`; the summary above is overwritten each run.

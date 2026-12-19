# Test reports

`cargo xtask test` (also `mc test`) writes `latest.md` here on every run: the verdict, each stage's
command and result, the failing tests, and the paths of the full logs under
`target/test-reports/<stamp>/`.

The summary exists so a run can be shared as a file instead of a pasted terminal buffer. Commit it
when another session — or a reviewer — should see the result. It is overwritten by the next run, so
never treat it as history; history belongs to the pull request that carries the fix.

Stage flags: `--build`, `--xtask`, `--e2e`, `--content`, `--ci` (see `cargo xtask test --help`).

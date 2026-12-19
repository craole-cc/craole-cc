# Test reports

`cargo xtask test` (also `mc test`) writes `latest.md` here on every run: the verdict, each stage's
command and result, the failing tests, and the paths of the full logs under
`target/test-reports/<stamp>/`.

The summary is the one test artifact that leaves the machine: it is committed and pushed to the
current branch automatically, so a session on another checkout — or a reviewer — can read the result
without a terminal transcript. Only this file is staged; nothing else in the working tree is touched.

Guard rails:

- never published from `main`, because a push to `main` deploys production;
- `--no-push` commits without pushing, `--no-publish` writes the file only, `--no-export` skips it;
- the body is overwritten by the next run, so it carries the latest result, not a history — history
  belongs to the pull request that carries the fix.

Stage flags: `--build`, `--xtask`, `--e2e`, `--content`, `--ci` (see `cargo xtask test --help`).

<!--
Keep this body short. The issue owns the detail; this PR owns the change and its verification.
The workflow behind this template is documented in AGENTS.md § Pull requests.
-->

## Summary

<!-- What changed and why, in two to four bullets. -->

-

## Linked work

<!--
`Closes #123` when this PR finishes an issue.
`Part of #123` when it advances a phase parent issue.
-->

Closes #

## Verification

<!-- Paste the exact commands you ran and the result. Gates are documented once, in CONTRIBUTING.md § Quality Gate Before a PR. -->

- [ ] `nix develop --command bash scripts/ci.sh`
- [ ] UI checked at 375 / 768 / 1280 px in light and dark, keyboard focus visible (delete for non-UI changes)
- [ ] Playwright suite run locally against the dev server (delete for non-UI changes)

## Deploy / reviewer notes

<!--
Content-only change? Merging to `main` deploys automatically — say what to check on craole.cc.
Schema or query change? Note the migration and the `.sqlx/` refresh.
Anything a reviewer must not miss goes here.
-->

-

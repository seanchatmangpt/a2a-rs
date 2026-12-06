# a2a-rs: land or delete remote branch `tps/ws1-ggen-sync-orthogonal-20260828-01`

- Standing: OPEN
- Created: 2026-09-19 (v26.9.19 gh survey wave)
- Source: remote branch `tps/ws1-ggen-sync-orthogonal-20260828-01` — not merged into `master`, no open PR
- Evidence: `git branch -r --no-merged origin/master` lists it; absent from `gh pr list` heads

## Work to complete
- Decide: open a PR (`gh pr create -R seanchatmangpt/a2a-rs --head tps/ws1-ggen-sync-orthogonal-20260828-01`) or delete (`git push origin --delete tps/ws1-ggen-sync-orthogonal-20260828-01`).
- If superseded, delete; otherwise land through review.

## Acceptance
- After `git fetch --prune`, `git branch -r --no-merged origin/master` no longer lists `tps/ws1-ggen-sync-orthogonal-20260828-01`.

## History
- 2026-09-19 | OPEN | survey found PR-less unmerged branch | tps/ws1-ggen-sync-orthogonal-20260828-01 | decision pending

# a2a-rs: commit or clean uncommitted changes

- Standing: OPEN
- Created: 2026-09-19 (v26.9.19 gh survey wave)
- Source: working tree dirty at survey time
- Evidence: `git status --porcelain` → 17 path(s) (tracked-modified: 16, untracked: 1); sample:  D .claude/agents/rust-implementer.md; D .claude/agents/spec-checker.md; M Cargo.lock;?? Justfile;

## Work to complete
- Review the 16 tracked-modified path(s); commit them as atomic pieces on a purpose branch, or revert what is transient.
- For the 1 untracked path(s): add intentional files to git and commit; gitignore or delete build artifacts/temp files.
- Note: this survey's ticket files under docs/jira/v26.9.19/ are intentionally uncommitted; include or exclude them deliberately in the commit plan.

## Acceptance
- `git status --porcelain` is clean (except items deliberately deferred and recorded here).

## History
- 2026-09-19 | OPEN | survey found dirty tree | 17 paths (T16/U1) | commit/clean pending

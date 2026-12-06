# a2a-rs migration plan v26.11.16

Standing: UNVERIFIED

## Identity
- Path: /Users/sac/a2a-rs
- Remote: https://github.com/seanchatmangpt/a2a-rs (origin)
- Branch: master@5e0c0ed — last commit 2026-10-03 — 89 commits — 4545 MB
- Languages/build: Rust workspace (Cargo.toml, Justfile), terraform/, ggen.toml
- Submodules: .ggen/runtime (seanchatmangpt/ggen), .ggen/marketplace (ggen-marketplace),
  both uninitialised (`-` in `git submodule status`)
- Nested repos (untracked, NOT submodules): 17 upstream clones under vendors/ (A2A, a2a-cli,
  a2a-dotnet, a2a-gateway, a2a-go, a2a-inspector, a2a-itk, a2a-java, a2a-js, a2a-python,
  a2a-rs, a2a-samples, a2a-tck, adk-docs, experimental-cpb-slimrpc,
  experimental-ext-oid4vp-auth, winget-pkgs) — 4.4 GB of the 4.5 GB total

## Observed state
- Dirty 10: 2 deleted .claude/agents/*.md; modified a2a-mcp/src/tests/mod.rs,
  ggen/ontology/a2a-schema.ttl, osiris-compiler/{Cargo.toml,src/adapter/*,src/domain/*},
  test-zai/{Cargo.lock,src/main.rs}
- Untracked 30: Justfile, docs/jira/, vendors/ (the 17 clones)
- ahead 1 / behind 5 origin/master; stash 0; unpushed local branches 0
- Build dirs: none (no target/); vendors/ 4.4G is the only bulk
- Submodules: 2 declared, not checked out

## What it is
Rust implementation of the Agent-to-Agent (A2A) Protocol v0.3.0, published on crates.io as
`a2a-rs`, with example agents, web client, AP2 payments extension, osiris-* crates and ggen
tooling. CLAUDE.md documents a cargo workspace (edition 2024, MSRV 1.85).

## Classification
ACTIVE (census agrees; last commit Oct 2026, 1 unpushed commit plus live edits).

## Migration risk
- Uncommitted edits in osiris-compiler, a2a-mcp tests, ggen ontology, test-zai (real work)
- 1 unpushed commit on master; branch is also behind 5 (merge needed)
- Untracked Justfile and docs/jira/ would be lost
- vendors/ is re-cloneable upstream code — not a loss
- No .env/.db observed at top level
Rate: MEDIUM

## Recommended action
COMMIT-PUSH
1. `cd /Users/sac/a2a-rs && git status` — review the 10 dirty + Justfile + docs/jira/
2. DECISION: keep or drop the 2 deleted .claude/agents files; keep the osiris/test-zai edits?
3. `git add -A -- . ':!vendors' && git commit -m "wip(v26.11.16): pre-migration snapshot"`
4. `git pull --rebase origin master` (behind 5) then `git push origin master`
5. DECISION: add `vendors/` to .gitignore (it is not ignored today) and commit that
6. `rm -rf vendors` before any copy (4.4 GB, all re-cloneable); do NOT rsync this dir
7. On the new machine: `git clone https://github.com/seanchatmangpt/a2a-rs && cd a2a-rs &&
   git submodule update --init`

## First commands on the new machine
`cargo check --workspace --all-features` then `cargo test --workspace` (stated, not run).

## See Also
- ../v26.9.19/
- /Users/sac/docs/jira/v26.11.16/README.md

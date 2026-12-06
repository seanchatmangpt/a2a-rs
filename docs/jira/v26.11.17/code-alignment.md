# code-alignment — a2a-rs v26.11.17

Standing: PASS

## Identity
- Path: `/Users/sac/a2a-rs`
- Branch at generation: master
- HEAD: 5e0c0edc541fe09e24563056ea402ddea4bbae10
- Tracked files: 616
- Tracked docs markdown: 9

## Build manifests (tracked at the commit above)
- `Cargo.toml`
- `ggen.toml`
- `CLAUDE.md`
- `README.md`

## Top-level layout (tracked file counts)
- `.`: 28
- `.claude`: 31
- `.ggen`: 3
- `.github`: 2
- `.vscode`: 1
- `a2a-agents`: 29
- `a2a-ap2`: 3
- `a2a-client`: 10
- `a2a-mcp`: 46
- `a2a-rs`: 139
- `docs`: 9
- `examples`: 3
- `ggen`: 15
- `ggen-differ`: 1
- `ggen-optimizer`: 11
- `ggen-validator`: 2
- `ontology`: 1
- `osiris-compiler`: 97
- `osiris-edge`: 81
- `osiris-macos`: 12
- `osiris-marketplace`: 26
- `spec`: 14
- `templates`: 1
- `terraform`: 16
- `test-zai`: 19
- `tests`: 16

## Prior doc waves
- none

## Falsifiers
- Any tracked path above absent at HEAD, or a count differing from `git ls-files`.
- HEAD sha not equal to or an ancestor of the live HEAD.

## Acceptance
```bash
python3 ~/zcode-cli/scripts/docs_v261117.py validate /Users/sac/a2a-rs
```
Expected: exit 0 and `PASS`.

## See Also
- `~/zcode-cli/scripts/docs_v261117.py`

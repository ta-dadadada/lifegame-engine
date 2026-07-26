# Repository Guidelines

## Document Roles

Use each document as a separate source of truth:

- `README.md`: product overview, setup, usage, demo, and licensing.
- `docs/architecture.md`: current architecture, invariants, data flow, and change map.
- Tool-specific files such as `CLAUDE.md`: adapters that may add workflow guidance but
  must not redefine shared rules.

If `.project.local/` exists, read relevant plans and ADRs as supplemental task context.
Never commit or link to it, and do not let stale plans override code or tracked docs.

## Communication and Naming

Communicate with the repository owner in Japanese. Write repository documentation, Rust
doc comments, and code comments in concise, ordinary Japanese. Use English for identifiers,
test names, filenames, and Conventional Commit subjects. Use `snake_case` for Rust
functions/modules, `PascalCase` for types, and `camelCase` for JavaScript identifiers.

## Working Method

Before editing, inspect `git status`, read the user-provided task material, and consult the
relevant part of `docs/architecture.md`. Preserve unrelated and user-authored changes.
Search with `rg` or `rg --files`. Keep one reviewable purpose per change and update tracked
documentation when commands, APIs, structure, behavior, or architectural constraints move.

Branch from `develop` with a descriptive name such as
`feature/p6-public-release-readiness`. Never commit generated output, session files, or
local plans.

## Architecture Constraints

Preserve the dependency directions `web → life-wasm → life-core` and `web → life-rules-wasm → life-rules`.

- Keep browser APIs out of `life-core` and `life-rules`.
- Keep DOM, Canvas, and playback state out of `life-wasm` and `life-rules-wasm`.
- Keep npm, `node_modules`, and bundlers out of `web/`.
- Create a fresh Wasm cell view for every render; never retain memory views across ticks.
- Keep all crates at `publish = false` unless distribution is designed separately.

Technical details and change-specific checks belong in `docs/architecture.md`, not here.

## Validation

Run checks proportional to the affected layers, then the full relevant gate:

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo lint
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked
wasm-pack test --node crates/life-wasm
wasm-pack test --node crates/life-rules-wasm
./scripts/build-site.sh
```

For JavaScript, run `node --check` on every changed module. Use ShellCheck for scripts and
Actionlint for workflows. UI changes also require keyboard, desktop/mobile, and
`/lifegame-engine/` subpath verification.

## Commits and Handoff

Use `feat:`, `fix:`, `test:`, `docs:`, `ci:`, or `chore:` with a concise English subject.
Write commit bodies and pull-request descriptions in Japanese. Explain design decisions,
list exact checks, identify non-goals, and attach screenshots for UI changes. End handoffs
with changed files, verification, and remaining work.

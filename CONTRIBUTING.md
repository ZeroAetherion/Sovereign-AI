# Contributing to Sovereign AI

Thanks for your interest! Bug reports, documentation fixes, tests, hardware reports and design
discussions are all welcome. If you are unsure whether something is wanted, open an issue first
and ask; we would rather talk early than have you spend time on a change we can't take.

## Before you start

- [`CLAUDE.md`](CLAUDE.md) is the design record: the phases, the architecture and the rules.
  Check the section for the area you're changing; pull requests are reviewed against it.
- Security issues: please **don't** open a public issue. See [SECURITY.md](SECURITY.md).

## The rules that matter most

1. **Clean-room code only.** Sovereign AI ships original Rust/Win32 and TypeScript. Never copy,
   patch or redistribute Microsoft binaries, Windows images or code from projects whose license
   is not on the allowlist in [LICENSING.md](LICENSING.md).
2. **Permissive dependencies.** New crates and npm packages must pass `cargo deny check licenses`
   ([`deny.toml`](deny.toml)). GPL, AGPL and SSPL are refused.
3. **Safety tiers are not optional.** Anything that changes the system goes through the 3-tier
   model in `src-tauri/src/sysadmin/safety.rs`: inspect, confirm, or autonomous with a restore
   point.
4. **Secrets never enter the repository,** a log, the audit trail or chat history.

## Writing code

Start every new `.rs`, `.ts` and `.tsx` file with the copyright and license header:

```rust
// Copyright (c) 2026 Bobby "Zero" Spicer
// SPDX-License-Identifier: MPL-2.0
```

`npm run check:spdx` refuses a file without it. You keep the copyright in your own
contributions; the project's notices cover them as "The Sovereign AI Project Developers".

## Before opening a pull request

```sh
npm run build                                      # typecheck + frontend build
npm test                                           # frontend tests
cargo test --manifest-path src-tauri/Cargo.toml    # backend tests, including the SPDX check
cargo deny --manifest-path src-tauri/Cargo.toml check licenses
```

In the pull request, describe **what** changed and **why**, and how you tested it. Keep unrelated
changes in separate pull requests.

## Signing off your commits (DCO)

Sovereign AI uses the [Developer Certificate of Origin 1.1](DCO) instead of a contributor license
agreement. **Every commit must carry a `Signed-off-by` line.** By adding it, you certify that you
wrote the change or otherwise have the right to submit it under the project's license. Git adds
it for you:

```sh
git commit -s -m "providers: add a timeout to the Ollama model list"
```

This appends `Signed-off-by: Your Name <you@example.com>` using your `user.name` and
`user.email`. Use your real name (or the name you are known by in the community). Forgot it? Run
`git commit --amend -s` for the last commit, or `git rebase --signoff main` for a branch.

## Licensing of contributions

Contributions are accepted under **MPL-2.0**, the license of the whole repository. See
[LICENSING.md](LICENSING.md) for what that means, and [TRADEMARKS.md](TRADEMARKS.md) for the
project's names and logos.

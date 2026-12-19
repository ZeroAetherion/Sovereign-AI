# Sovereign AI

**A native Windows 11 system companion and multi-AI orchestrator, built in Rust, Tauri v2 and
React/TypeScript.**

Created by Bobby "Zero" Spicer.

> **License:** Sovereign AI is `MPL-2.0`, copyleft per file: changes to its files stay open,
> while your own files and programs keep any license. The names and logos are trademarks: forks
> must rebrand. The full terms are in **[LICENSE](LICENSE)**, **[LICENSING.md](LICENSING.md)**
> and **[TRADEMARKS.md](TRADEMARKS.md)**.

Sovereign AI (`sovereign.exe`) brings the AI subscriptions you already have to your whole
Windows machine, with no extra paywall:

- **Bring your own AI.** Sign in once through your browser with Claude Code or Gemini, or
  connect xAI, OpenAI, a local Ollama model or any OpenAI-compatible endpoint.
- **An elevated PowerShell engine that asks first.** Every system action goes through three
  safety tiers: *inspect*, *confirm* (you see the command or diff before it runs) and
  *autonomous* (a System Restore checkpoint and `.reg` backup are taken first). Output streams
  live, and every action is recorded in an audit log.
- **A Quick Box on the taskbar.** A Windows 11 acrylic search pill that opens with
  **Alt + Space** (rebindable) and expands into the full workspace.
- **Hardware-aware decks.** Sovereign AI probes the CPU, GPU (NVIDIA, AMD or Intel), memory and
  storage, and adapts its workload decks for gaming, servers and DevOps, media creation and
  everyday maintenance.
- **Local by default.** Chat history, settings and the audit log stay in a local SQLite
  database.

It is clean-room software: 100% original Rust/Win32 and TypeScript. It never modifies, patches
or redistributes Microsoft binaries or Windows images.

> **Status:** pre-1.0. Phases 1-3 (elevation and the PowerShell engine, the providers, the Quick
> Box, telemetry and history) are built. The optional custom desktop shell (Phase 4) is deferred.
> The design record is [CLAUDE.md](CLAUDE.md).

---

## Building and running

### Requirements

- Windows 11 with the Microsoft Edge WebView2 runtime (included with Windows 11).
- [Rust](https://rustup.rs) (stable, MSVC toolchain) and [Node.js](https://nodejs.org) with npm.
- Optional: the `claude` CLI (Claude Code) or `agy` / `@google/gemini-cli` for browser sign-in,
  and [Ollama](https://ollama.com) for local models.

### Commands

```sh
npm install
npm run tauri dev       # run in development
npm run tauri build     # build the all-users NSIS installer
npm run build           # typecheck and build the frontend
npm test                # frontend tests
cargo test --manifest-path src-tauri/Cargo.toml   # backend tests, including the SPDX check
npm run self-test       # quick, non-destructive check of the PowerShell engine and safety gate
npm run check:licenses  # dependency license gate (needs cargo-deny)
```

Sovereign AI always runs as Administrator, so Windows asks for elevation when it starts.

## Repository layout

| Path | What |
|------|------|
| `src-tauri/src/` | The Rust backend: `sysadmin` (PowerShell engine and safety tiers), `providers/`, `auth`, `hardware`, `db`, `quickbox`, `tray` |
| `src/` | The React/TypeScript frontend |
| `src-tauri/windows/` | Installer hooks |
| `deny.toml` | The cargo-deny license and source gate |

## Related repositories

- [ZeroAetherion/Sovereign-OS](https://github.com/ZeroAetherion/Sovereign-OS): a desktop
  operating system in Rust on the Aetherion framekernel (MPL-2.0).
- [ZeroAetherion/Aetherion](https://github.com/ZeroAetherion/Aetherion): the framekernel
  (GPL-2.0-only with a user-space boundary exception).
- ZeroAetherion/sovereign-browser: Sovereign Browser on Servo (MPL-2.0).

Sovereign AI contains no code from these projects and links none of them.

## License

Copyright (c) 2026 Bobby "Zero" Spicer and The Sovereign AI Project Developers.
Sovereign AI is licensed under the [Mozilla Public License 2.0](LICENSE);
[LICENSING.md](LICENSING.md) explains what that means and which dependency licenses are
allowed.

## Trademarks

"Sovereign AI" and the project's other names, the Crown Logo and the Runic Logo are
trademarks; see [TRADEMARKS.md](TRADEMARKS.md). Third-party notices, including the trademarks
of the AI providers Sovereign AI works with, are in [NOTICE](NOTICE).

## Contributing

Contributions are welcome under MPL-2.0. Every commit must be signed off
(`git commit -s`) under the [Developer Certificate of Origin 1.1](DCO); see
[CONTRIBUTING.md](CONTRIBUTING.md). Security reports go through [SECURITY.md](SECURITY.md).

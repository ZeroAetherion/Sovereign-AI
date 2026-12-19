# Licensing

> **Copyright (c) 2026 Bobby "Zero" Spicer and The Sovereign AI Project Developers.**
>
> Sovereign AI is licensed under the **Mozilla Public License, version 2.0** (`MPL-2.0`).
> [`LICENSE`](LICENSE) holds the verbatim MPL-2.0 text, which GitHub shows as the repository's
> license. The names and logos are not licensed: see [TRADEMARKS.md](TRADEMARKS.md).

| What | Where | License |
|------|-------|---------|
| The Rust backend | `src-tauri/` | `MPL-2.0` |
| The React/TypeScript frontend | `src/`, `index.html`, `vite.config.ts`, `vitest.config.ts` | `MPL-2.0` |
| Documentation, configuration, icons and artwork | everything else in the repository | `MPL-2.0` (the artwork's names and logos are also trademarks, see [TRADEMARKS.md](TRADEMARKS.md)) |
| Third-party crates and npm packages | `src-tauri/Cargo.lock`, `package-lock.json` (never vendored) | their own licenses, within the list below |

There is no separately licensed SDK or protocol crate in this repository, so unlike Sovereign OS
it has no `MIT OR Apache-2.0` part.

Every first-party `.rs`, `.ts` and `.tsx` file names its license in its first two lines:

```rust
// Copyright (c) 2026 Bobby "Zero" Spicer
// SPDX-License-Identifier: MPL-2.0
```

`src-tauri/Cargo.toml` and `package.json` declare `MPL-2.0` too. `npm run check:spdx` (a Cargo
test, `src-tauri/tests/spdx_headers.rs`) refuses a source file without the header.

> This page is a plain-language summary. It is not legal advice. Where the summary and the
> license text differ, the license text governs.

## In plain language

**If you use Sovereign AI,** you may run it for any purpose. Your conversations, settings and the
output it produces for you are yours; the license does not reach them.

**If you modify Sovereign AI or ship a fork,** your changes to its files stay `MPL-2.0` and their
source goes along with your binaries; files you add may use any compatible license. Keep the
copyright notices, `LICENSE` and [`NOTICE`](NOTICE). Rename your fork: the MPL grants no rights in
the project's names or logos ([TRADEMARKS.md](TRADEMARKS.md)).

**If you reuse a file from Sovereign AI in your own program,** your program may still use any
license: MPL-2.0 is copyleft per *file*, not per program (section 3.3, "Larger Work"). What you
owe is the source of the MPL-2.0 files you distribute, with your changes to them.

**If you combine Sovereign AI code with GPL code,** you can: no file here is marked "Incompatible
With Secondary Licenses", so MPL-2.0 code may be distributed as part of a larger work under the
GPL-2.0, LGPL-2.1, AGPL-3.0 or later versions of those licenses (section 3.3).

**The Sovereign ecosystem.** Sovereign AI is a Windows application. It contains no code from the
Aetherion kernel (`GPL-2.0-only` with its Syscall, User-Space & Firmware Boundary Exception) or
from Sovereign OS, and links neither. If a future version runs on Sovereign OS, it will reach the
system only through its documented interfaces, which Aetherion's Boundary Exception and Sovereign
OS's licensing treat as separate works, so no license obligations flow between them.

## What Sovereign AI may depend on

[`deny.toml`](deny.toml) is the gate for Rust crates (`cargo deny check licenses`, with
[cargo-deny](https://github.com/EmbarkStudios/cargo-deny)). A crate's license expression must be
satisfiable by: MIT, MIT-0, Apache-2.0 (also with the LLVM exception), MPL-2.0, BSD-2-Clause,
BSD-3-Clause, 0BSD, ISC, Zlib, Unicode-3.0, CC0-1.0 or Unlicense. Crates offered under a choice of
licenses (for example `MIT OR Apache-2.0 OR LGPL-2.1-or-later`) are used under a permissive one.
Strong copyleft (`GPL-*`, `AGPL-*`, `LGPL-*` as the only choice) and source-available licenses
(`SSPL-1.0`, `BUSL-1.1`) are refused.

npm packages follow the same list. Build tools that never ship in the app may also be `MPL-2.0`
(for example `lightningcss`, which Vite uses to process CSS).

## Notice for MPL-2.0 files (Exhibit A)

Source files carry the SPDX tag above instead of the full Exhibit A text. As Exhibit A allows,
the notice is placed here and in [`NOTICE`](NOTICE), where a recipient would look for it:

```
This Source Code Form is subject to the terms of the Mozilla Public
License, v. 2.0. If a copy of the MPL was not distributed with this
file, You can obtain one at https://mozilla.org/MPL/2.0/.
```

## Contributing

Every contribution is made under `MPL-2.0`. Signing off your commits (`git commit -s`) certifies
the [Developer Certificate of Origin 1.1](DCO). See [CONTRIBUTING.md](CONTRIBUTING.md).

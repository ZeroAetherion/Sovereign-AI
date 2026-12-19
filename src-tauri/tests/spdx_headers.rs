// Copyright (c) 2026 Bobby "Zero" Spicer
// SPDX-License-Identifier: MPL-2.0

//! Every first-party `.rs`, `.ts` and `.tsx` file must open with the project's copyright and
//! license header (see LICENSING.md). Run with `npm run check:spdx`.

use std::fs;
use std::path::{Path, PathBuf};

const SPDX: &str = "// SPDX-License-Identifier: MPL-2.0";
const COPYRIGHT: &str = "// Copyright (c) 2026 Bobby \"Zero\" Spicer";

/// Directories never scanned: dependencies, build output and generated code.
const SKIP_DIRS: &[&str] = &["node_modules", "target", "dist", "dist-ssr", "gen", ".git"];

fn collect(dir: &Path, recurse: bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if recurse && !SKIP_DIRS.contains(&name.as_ref()) {
                collect(&path, true, out);
            }
        } else if name.ends_with(".rs") || name.ends_with(".ts") || name.ends_with(".tsx") {
            out.push(path);
        }
    }
}

fn has_header(text: &str) -> bool {
    let mut lines = text.trim_start_matches('\u{feff}').lines().map(str::trim_end);
    let (a, b) = (lines.next().unwrap_or(""), lines.next().unwrap_or(""));
    (a == COPYRIGHT && b == SPDX) || (a == SPDX && b == COPYRIGHT)
}

#[test]
fn first_party_sources_carry_spdx_header() {
    let tauri = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = tauri.parent().expect("src-tauri has a parent");

    let mut files = Vec::new();
    collect(&tauri.join("src"), true, &mut files);
    collect(&tauri.join("tests"), true, &mut files);
    collect(tauri, false, &mut files); // build.rs
    collect(&root.join("src"), true, &mut files);
    collect(root, false, &mut files); // vite.config.ts, vitest.config.ts

    assert!(files.len() > 10, "found only {} source files; wrong root?", files.len());

    let mut missing: Vec<String> = files
        .iter()
        .filter(|p| !has_header(&fs::read_to_string(p).unwrap_or_default()))
        .map(|p| p.strip_prefix(root).unwrap_or(p).display().to_string())
        .collect();
    missing.sort();

    assert!(
        missing.is_empty(),
        "{} file(s) lack the header\n  {COPYRIGHT}\n  {SPDX}\n:\n  {}",
        missing.len(),
        missing.join("\n  ")
    );
}

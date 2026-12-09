// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Runtime loading of shipped standards text (STANDARDS_CONFIGURATION_SURVEY §4).
//!
//! Construction-code values are data, not program logic: a human must be able to correct a
//! shipped dimension, capacity or threshold without recompiling. Shipped JSON therefore lives
//! in text files and is found at runtime, in this precedence (highest first):
//!
//! 1. the user's configuration (`$RIVIERA_RULES`, else the `rules` folder of Riviera's
//!    per-user configuration directory);
//! 2. the installed share directory beside the program (`bundled_root()`'s pattern:
//!    `<exe>/rules`, `<exe>/../share/riviera/rules`, macOS `<exe>/../Resources/rules`);
//! 3. the source tree in a development build (so a checkout works with no install);
//! 4. the copy embedded at compile time (`include_str!`), which always exists.
//!
//! A file found at (1)–(3) wholly replaces the embedded copy for its *relative path*: pack
//! families compare trees by file name, so an installed tree may add packs, replace shipped
//! packs by id, or correct a value — and a malformed file is a loud coded error
//! (`standards.data`), never a silent substitution. Results are cached keyed by
//! (relative path, SHA-256 of the bytes read), so an edit takes effect on the next load
//! without a restart and hot paths never re-read the filesystem once loaded.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::app_dirs::app_dir;
use crate::error::{Error, Result};

fn bad(msg: impl Into<String>) -> Error {
    Error::new("standards.data", msg)
}

/// The user's configuration folder for standards text, if it can be located:
/// `$RIVIERA_RULES`, else `<config>/riviera/rules` (`%APPDATA%\Riviera\rules` on Windows).
pub fn user_rules_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("RIVIERA_RULES").or_else(|| std::env::var_os("REVIERA_RULES")) {
        return Some(PathBuf::from(d));
    }
    if let Some(a) = std::env::var_os("APPDATA") {
        return Some(app_dir(Path::new(&a), "Riviera").join("rules"));
    }
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))?;
    Some(app_dir(&config, "riviera").join("rules"))
}

/// Candidate roots below the program and in the source tree, highest precedence first.
/// Mirrors `library::bundled_root()`.
fn installed_and_source_roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        out.push(dir.join("rules"));
        out.push(dir.join("../share/riviera/rules"));
        out.push(dir.join("../Resources/rules"));
        // target/<profile>/riviera in the source tree.
        out.push(dir.join("../../third_party")); // placeholder removed below
        out.pop();
        out.push(dir.join("../../../schemas"));
        out.push(dir.join("../../../../schemas"));
    }
    out.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas"));
    out
}

/// Every root that may hold standards text, highest precedence first (user, installed,
/// source tree). A relative path such as `bath/packs/ada_2010.json` or `codes/codes.json`
/// is resolved against each in turn.
pub fn roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    if let Some(d) = user_rules_dir() {
        out.push(d);
    }
    out.extend(installed_and_source_roots());
    out
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes for `relative` (`bath/packs/ada_2010.json`): the first runtime file found, else
/// `embedded` — the compile-time copy of that same relative path, supplied by the caller.
pub fn load(relative: &str, embedded: &str) -> Result<String> {
    for root in roots() {
        let path = root.join(relative);
        if path.is_file() {
            return read_text(&path);
        }
    }
    Ok(embedded.to_owned())
}

/// Reads a standards text file, failing loudly (coded `standards.data`) when it cannot be
/// read. No fallback: a human's broken edit must be reported, not silently replaced.
pub fn read_text(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| bad(format!("{}: {e}", path.display())))
}

/// Like [`load`], for the core data files (`data/load_templates.json`, …): the user's
/// `rules/data/…` first, then the installed `share/riviera/data/…`, then the source tree's
/// `crates/riviera-core/data/…`, else the embedded copy.
pub fn load_data(relative: &str, embedded: &str) -> Result<String> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(d) = user_rules_dir() {
        candidates.push(d.join(relative));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("data").join(relative.trim_start_matches("data/")));
        candidates.push(dir.join("../share/riviera/data").join(relative.trim_start_matches("data/")));
        candidates.push(dir.join("../Resources/data").join(relative.trim_start_matches("data/")));
        candidates.push(dir.join("../../../crates/riviera-core/data").join(relative.trim_start_matches("data/")));
    }
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative));
    for path in candidates {
        if path.is_file() {
            return read_text(&path);
        }
    }
    Ok(embedded.to_owned())
}

/// Every `*.json` file in a runtime data subfolder (`data/sections`), for families with more
/// than one file: the first root holding the folder wins (installed/user correction trees
/// replace the embedded set file-by-file by stem in the caller).
pub fn data_dir(sub: &str) -> Option<PathBuf> {
    let rel = format!("data/{sub}");
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(d) = user_rules_dir() {
        candidates.push(d.join(&rel));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("data").join(sub));
        candidates.push(dir.join("../share/riviera/data").join(sub));
        candidates.push(dir.join("../Resources/data").join(sub));
        candidates.push(dir.join("../../../crates/riviera-core/data").join(sub));
    }
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join(&rel));
    candidates.into_iter().find(|d| d.is_dir())
}

/// The runtime replacement tree for a pack family: `family` (`bath`, `vt`, `rules`) → the
/// folder holding its pack files, from the highest-precedence root that has one. `None` when
/// no runtime tree exists (the embedded copies are then the shipped packs).
pub fn pack_dir(family: &str) -> Option<PathBuf> {
    let rel = format!("{family}/packs");
    roots().into_iter().map(|r| r.join(&rel)).find(|d| d.is_dir())
}

/// Every `*.json` pack file in a runtime family folder, sorted by path. An unreadable or
/// malformed folder is silent here (no packs) — the *files* are validated by the caller's
/// pack `parse()` when loaded, which fails loudly.
pub fn pack_files(family: &str) -> Vec<PathBuf> {
    let Some(dir) = pack_dir(family) else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut out: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json") && p.is_file()).collect();
    out.sort();
    out
}

/// The shipped pack texts for a family, honouring a runtime tree: when a `rules/<family>/`
/// folder exists at a higher-precedence root, its `packs/*.json` files are the shipped packs
/// (a human may correct a value, add a pack, or replace one by id — all without recompiling);
/// otherwise the embedded texts are used. `embedded` pairs each file stem with its
/// compile-time text. Every file is parsed by `parse` (the family's pack validator).
pub fn shipped_packs<T>(family: &str, embedded: &[(&str, &str)], parse: impl Fn(&Value) -> Result<T>) -> Result<Vec<T>> {
    if pack_dir(family).is_some() {
        // Order is part of the shipped configuration (pack selection is order-sensitive):
        // the embedded declaration order first — each replaced by its runtime file of the same
        // stem when present — then runtime-only packs by file name.
        let files = pack_files(family);
        let mut used: Vec<PathBuf> = Vec::new();
        let mut out = Vec::new();
        let load_file = |path: &Path, out: &mut Vec<T>| -> Result<()> {
            let text = read_text(path)?;
            let value: Value = serde_json::from_str(&text).map_err(|e| bad(format!("{}: {e}", path.display())))?;
            out.push(parse(&value).map_err(|e| Error::new(e.code, format!("{}: {}", path.display(), e.message)))?);
            Ok(())
        };
        for (stem, text) in embedded {
            let rel = format!("{stem}.json");
            match files.iter().find(|p| p.file_name().is_some_and(|n| n == rel.as_str())) {
                Some(path) => {
                    used.push(path.clone());
                    load_file(path, &mut out)?;
                }
                None => {
                    let value: Value = serde_json::from_str(text).map_err(|e| bad(format!("{family}/packs/{stem}.json (embedded): {e}")))?;
                    out.push(parse(&value)?);
                }
            }
        }
        for path in &files {
            if !used.contains(path) {
                load_file(path, &mut out)?;
            }
        }
        return Ok(out);
    }
    embedded
        .iter()
        .map(|(stem, text)| {
            let value: Value = serde_json::from_str(text).map_err(|e| bad(format!("{family}/packs/{stem}.json (embedded): {e}")))?;
            parse(&value)
        })
        .collect()
}

/// Reads one standards JSON document (runtime file if present, else the embedded copy) and
/// parses it. A missing/unreadable runtime file or malformed JSON is `standards.data`.
pub fn load_json(relative: &str, embedded: &str) -> Result<Value> {
    let text = load(relative, embedded)?;
    serde_json::from_str(&text).map_err(|e| bad(format!("{relative}: {e}")))
}

type Cache = Mutex<BTreeMap<(String, String), Value>>;

fn cache() -> &'static Cache {
    static C: OnceLock<Cache> = OnceLock::new();
    C.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Content-keyed memo for a parsed standards document: `key` identifies the document (for
/// example a building-code id); `bytes` are its current text. Recomputed only when the bytes
/// change, so a human edit is picked up at the next load while repeated loads stay free.
pub fn memoize_json(key: &str, bytes: &[u8], build: impl FnOnce() -> Result<Value>) -> Result<Value> {
    let digest = sha256_hex(bytes);
    let map_key = (key.to_owned(), digest);
    if let Ok(m) = cache().lock()
        && let Some(v) = m.get(&map_key)
    {
        return Ok(v.clone());
    }
    let value = build()?;
    if let Ok(mut m) = cache().lock() {
        m.insert(map_key, value.clone());
    }
    Ok(value)
}

/// The source of a standards document for provenance stamping: where it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// The path it was read from, or `embedded` for the compile-time copy.
    pub path: String,
    pub sha256: String,
}

impl Origin {
    pub fn new(path: impl Into<String>, bytes: &[u8]) -> Self {
        Self { path: path.into(), sha256: sha256_hex(bytes) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// Sets `RIVIERA_RULES` for the scope and restores it after (tests run in parallel in
    /// one process, so env mutation must be serialised).
    struct RulesEnv(Option<std::ffi::OsString>);
    impl RulesEnv {
        fn set(dir: &std::path::Path) -> Self {
            let prev = std::env::var_os("RIVIERA_RULES");
            // SAFETY: callers hold ENV_LOCK for the whole scope.
            unsafe { std::env::set_var("RIVIERA_RULES", dir) };
            Self(prev)
        }
    }
    impl Drop for RulesEnv {
        fn drop(&mut self) {
            // SAFETY: callers hold ENV_LOCK for the whole scope.
            unsafe {
                match &self.0 {
                    Some(v) => std::env::set_var("RIVIERA_RULES", v),
                    None => std::env::remove_var("RIVIERA_RULES"),
                }
            }
        }
    }

    #[test]
    fn user_rules_dir_honours_the_environment() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _env = RulesEnv::set(std::path::Path::new("/tmp/riviera-rules-test"));
        assert_eq!(user_rules_dir().unwrap(), PathBuf::from("/tmp/riviera-rules-test"));
    }

    #[test]
    fn a_runtime_file_replaces_the_embedded_copy() {
        let _lock = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("bath/packs");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("ada_2010.json"), "{\"id\":\"ada_2010\",\"edited\":true}").unwrap();
        let _env = RulesEnv::set(dir.path());
        let got = load("bath/packs/ada_2010.json", "{\"id\":\"ada_2010\"}").unwrap();
        assert!(got.contains("\"edited\":true"), "{got}");
        // With no runtime file, the embedded copy is used.
        let got = load("bath/packs/no_such_pack.json", "{\"embedded\":true}").unwrap();
        assert_eq!(got, "{\"embedded\":true}");
    }

    #[test]
    fn memoize_recomputes_only_when_the_bytes_change() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        N.store(0, Ordering::SeqCst);
        let build = || {
            N.fetch_add(1, Ordering::SeqCst);
            Ok(Value::from(N.load(Ordering::SeqCst)))
        };
        let a = memoize_json("memo-test", b"one", build).unwrap();
        let b = memoize_json("memo-test", b"one", build).unwrap();
        assert_eq!(a, b);
        let c = memoize_json("memo-test", b"two", build).unwrap();
        assert_ne!(a, c);
    }
}

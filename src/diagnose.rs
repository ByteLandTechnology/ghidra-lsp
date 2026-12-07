// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Diagnosis of `ghidra-mcp` startup and binary-open failures from log evidence.
//!
//! A diagnosis names the cause of a failure and, when a safe repair exists, a
//! [`Fix`](crate::diagnose::Fix) that the client can apply after the user agrees.

use std::fmt;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Maximum number of bytes read from the end of one log file.
const LOG_TAIL_BYTES: u64 = 8192;
/// Maximum number of characters kept as evidence in a diagnosis.
const EVIDENCE_CHARS: usize = 800;
/// Lowest JDK major version that Ghidra 12 accepts.
const MIN_JDK_MAJOR: u32 = 21;
/// Long-term-support JDK major versions in order of preference.
const LTS_JDK_MAJORS: [u32; 2] = [25, 21];
/// Directory suffixes under which a JDK home can exist inside a JDK container.
const JDK_HOME_SUFFIXES: [&str; 3] = ["", "Contents/Home", "libexec/openjdk.jdk/Contents/Home"];

/// A repair that the client can apply after the user agrees.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(
  tag = "action",
  rename_all = "camelCase",
  rename_all_fields = "camelCase"
)]
pub(crate) enum Fix {
  /// Start `ghidra-mcp` with `JAVA_HOME` set to a JDK that Ghidra accepts.
  SetJavaHome {
    /// Absolute path of the JDK home directory.
    java_home: String,
  },
  /// Remove a key that this `ghidra-mcp` version does not support from `config.toml`.
  RemoveConfigKey {
    /// Table name of the key, for example `ghidra`.
    table: String,
    /// Key name inside the table.
    key: String,
  },
}

/// Named cause of a failure with log evidence and an optional repair.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Diagnosis {
  /// Stable machine-readable identifier of the cause.
  pub(crate) kind: &'static str,
  /// One-paragraph description for the user.
  pub(crate) summary: String,
  /// Last lines of the log that support the diagnosis.
  pub(crate) evidence: Option<String>,
  /// Repair that the client can offer, if one is safe.
  pub(crate) fix: Option<Fix>,
}

impl fmt::Display for Diagnosis {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(&self.summary)
  }
}

impl std::error::Error for Diagnosis {}

impl Diagnosis {
  /// Converts this diagnosis to a JSON value, or `null` if serialization fails.
  pub(crate) fn value(&self) -> Value {
    serde_json::to_value(self).unwrap_or(Value::Null)
  }
}

/// Classifies the standard error text of a `ghidra-mcp` process that stopped at startup.
///
/// Returns `None` when `stderr` is empty, because no evidence exists.
pub(crate) fn classify_startup(stderr: &str) -> Option<Diagnosis> {
  let evidence = tail_chars(stderr.trim(), EVIDENCE_CHARS);
  if evidence.is_empty() {
    return None;
  }
  if let Some((table, key, line)) = stderr.lines().find_map(unsupported_config_key) {
    return Some(Diagnosis {
      kind: "config-key-unsupported",
      summary: format!(
        "ghidra-mcp stopped because config.toml has the key [{table}].{key}, and this version does not support it. Remove the key."
      ),
      evidence: Some(line.to_owned()),
      fix: Some(Fix::RemoveConfigKey { table, key }),
    });
  }
  Some(Diagnosis {
    kind: "backend-startup",
    summary: "ghidra-mcp stopped before the connection started. See the evidence for the reason."
      .into(),
    evidence: Some(evidence),
    fix: None,
  })
}

/// Parses a `[table].key is not supported` line of `ghidra-mcp` into its table, key, and line.
fn unsupported_config_key(line: &str) -> Option<(String, String, &str)> {
  let rest = line.trim().strip_prefix('[')?;
  let (table, rest) = rest.split_once("].")?;
  let (key, _) = rest.split_once(" is not supported")?;
  (is_name(table) && is_name(key)).then(|| (table.to_owned(), key.to_owned(), line.trim()))
}

/// Returns whether `name` is a nonempty plain TOML name.
fn is_name(name: &str) -> bool {
  !name.is_empty()
    && name
      .chars()
      .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Classifies a failed background job of session `md5` with the logs of its Ghidra process.
///
/// `job_error` is the error text of the backend job. It is the summary if no
/// known cause matches.
pub(crate) async fn classify_open_failure(md5: &str, job_error: &str) -> Diagnosis {
  let md5 = md5.to_owned();
  let job_error = job_error.to_owned();
  let fallback = job_error.clone();
  tokio::task::spawn_blocking(move || classify_with_logs(&read_job_logs(&md5), &job_error))
    .await
    .unwrap_or(Diagnosis {
      kind: "open-failed",
      summary: fallback,
      evidence: None,
      fix: None,
    })
}

/// Matches `logs` against known failure causes and falls back to `job_error`.
fn classify_with_logs(logs: &str, job_error: &str) -> Diagnosis {
  let evidence = Some(tail_chars(logs.trim(), EVIDENCE_CHARS)).filter(|text| !text.is_empty());
  let diagnosis = |kind, summary: &str, fix| Diagnosis {
    kind,
    summary: summary.to_owned(),
    evidence: evidence.clone(),
    fix,
  };
  if logs.contains("JDK path")
    || logs.contains("Unsupported JDK")
    || logs.contains("requires JDK")
    || logs.contains("requires Java")
  {
    return match find_jdk() {
      Some(java_home) => diagnosis(
        "jdk-mismatch",
        &format!(
          "Ghidra cannot find a JDK that it supports (JDK {MIN_JDK_MAJOR} or newer). This computer has a suitable JDK at {java_home}. Use it for ghidra-mcp."
        ),
        Some(Fix::SetJavaHome { java_home }),
      ),
      None => diagnosis(
        "jdk-missing",
        &format!(
          "Ghidra cannot find a JDK that it supports, and this computer has none. Install JDK {MIN_JDK_MAJOR} or newer, then open the binary again."
        ),
        None,
      ),
    };
  }
  if logs.contains("OutOfMemoryError") {
    return diagnosis(
      "out-of-memory",
      "Ghidra ran out of memory while it opened the binary. Close other programs or open a smaller binary.",
      None,
    );
  }
  if logs.contains("No load spec found") || logs.contains("No format found") {
    return diagnosis(
      "unsupported-format",
      "Ghidra cannot import this file format. Choose another file, or set the processor and loader options.",
      None,
    );
  }
  if logs.contains("LockException") || logs.contains("Unable to lock project") {
    return diagnosis(
      "project-locked",
      "Another Ghidra process holds the lock of this project. Close it, then open the binary again.",
      None,
    );
  }
  diagnosis("open-failed", job_error, None)
}

/// Reads the ends of the `stdout.log` and `stderr.log` files of session `md5`.
///
/// Returns an empty string when no log exists or `md5` is not a 32-digit hash.
fn read_job_logs(md5: &str) -> String {
  if md5.len() != 32 || !md5.chars().all(|c| c.is_ascii_hexdigit()) {
    return String::new();
  }
  for root in log_roots() {
    let dir = root.join("logs").join(md5);
    let text: Vec<String> = ["stderr.log", "stdout.log"]
      .iter()
      .filter_map(|name| tail_file(&dir.join(name)))
      .collect();
    if !text.is_empty() {
      return text.join("\n");
    }
  }
  String::new()
}

/// Lists directories that can hold the `logs/` directory of `ghidra-mcp`.
fn log_roots() -> Vec<PathBuf> {
  let mut roots = Vec::new();
  if let Some(uid) = current_uid() {
    roots.push(std::env::temp_dir().join(format!("ghidra-mcp-{uid}")));
  }
  if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") {
    roots.push(PathBuf::from(dir).join("ghidra-mcp"));
  }
  roots.push(data_root());
  roots
}

/// Returns the data directory of `ghidra-mcp`: `GHIDRA_MCP_HOME` or `~/.ghidra-mcp`.
pub(crate) fn data_root() -> PathBuf {
  std::env::var_os("GHIDRA_MCP_HOME")
    .map(PathBuf::from)
    .or_else(|| home_dir().map(|home| home.join(".ghidra-mcp")))
    .unwrap_or_else(|| PathBuf::from(".ghidra-mcp"))
}

/// Returns the home directory of the current user.
fn home_dir() -> Option<PathBuf> {
  std::env::var_os("HOME")
    .or_else(|| std::env::var_os("USERPROFILE"))
    .map(PathBuf::from)
}

/// Returns the numeric user ID that owns the home directory.
#[cfg(unix)]
fn current_uid() -> Option<u32> {
  use std::os::unix::fs::MetadataExt;
  std::fs::metadata(home_dir()?).ok().map(|meta| meta.uid())
}

/// Returns no user ID on systems without numeric user IDs.
#[cfg(not(unix))]
fn current_uid() -> Option<u32> {
  None
}

/// Reads the last [`LOG_TAIL_BYTES`] bytes of the file at `path` as lossy UTF-8.
fn tail_file(path: &Path) -> Option<String> {
  let mut file = std::fs::File::open(path).ok()?;
  let len = file.metadata().ok()?.len();
  let start = len.saturating_sub(LOG_TAIL_BYTES);
  file.seek(SeekFrom::Start(start)).ok()?;
  let mut bytes = Vec::new();
  file.take(LOG_TAIL_BYTES).read_to_end(&mut bytes).ok()?;
  let text = String::from_utf8_lossy(&bytes);
  let text = if start > 0 {
    text.split_once('\n').map_or("", |(_, rest)| rest)
  } else {
    &text
  };
  let text = text.trim();
  (!text.is_empty()).then(|| text.to_owned())
}

/// Returns the last `max` characters of `text`, cut at a character boundary.
fn tail_chars(text: &str, max: usize) -> String {
  let count = text.chars().count();
  text.chars().skip(count.saturating_sub(max)).collect()
}

/// Finds the home directory of the best installed JDK, or `None` if no JDK is new enough.
fn find_jdk() -> Option<String> {
  let mut found: Vec<(u32, PathBuf)> = Vec::new();
  let mut containers: Vec<PathBuf> = vec![
    PathBuf::from("/Library/Java/JavaVirtualMachines"),
    PathBuf::from("/opt/homebrew/opt"),
    PathBuf::from("/usr/local/opt"),
    PathBuf::from("/usr/lib/jvm"),
  ];
  if let Some(home) = home_dir() {
    containers.push(home.join("Library/Java/JavaVirtualMachines"));
    containers.push(home.join(".sdkman/candidates/java"));
  }
  let mut homes: Vec<PathBuf> = std::env::var_os("JAVA_HOME")
    .map(PathBuf::from)
    .into_iter()
    .collect();
  for container in containers {
    let Ok(entries) = std::fs::read_dir(&container) else {
      continue;
    };
    let mut entries: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    homes.extend(entries);
  }
  for candidate in homes {
    for suffix in JDK_HOME_SUFFIXES {
      let home = candidate.join(suffix);
      if let Some(major) = jdk_major(&home)
        && !found.iter().any(|(known, _)| *known == major)
      {
        found.push((major, home));
        break;
      }
    }
  }
  let preferred = LTS_JDK_MAJORS
    .iter()
    .find_map(|major| found.iter().find(|(known, _)| known == major));
  let best = preferred.or_else(|| {
    found
      .iter()
      .filter(|(major, _)| *major >= MIN_JDK_MAJOR)
      .max_by_key(|(major, _)| *major)
  });
  best.map(|(_, home)| home.to_string_lossy().into_owned())
}

/// Reads the major version from the `release` file of the JDK at `home`.
fn jdk_major(home: &Path) -> Option<u32> {
  let release = std::fs::read_to_string(home.join("release")).ok()?;
  let version = release
    .lines()
    .find_map(|line| line.strip_prefix("JAVA_VERSION="))?
    .trim()
    .trim_matches('"');
  let mut parts = version.split(['.', '_', '-', '+']);
  let first: u32 = parts.next()?.parse().ok()?;
  if first == 1 {
    parts.next()?.parse().ok()
  } else {
    Some(first)
  }
}

/// Removes `key` from `table` in `config.toml` of `ghidra-mcp` and keeps a backup.
///
/// Returns the path of the changed file.
pub(crate) fn remove_config_key(table: &str, key: &str) -> Result<PathBuf> {
  if !is_name(table) || !is_name(key) {
    bail!("table and key must be plain names");
  }
  let path = data_root().join("config.toml");
  let text = std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
  let (updated, removed) = strip_key(&text, table, key);
  if !removed {
    bail!("config.toml has no key [{table}].{key}");
  }
  let backup = path.with_extension("toml.ghidra-lsp.bak");
  if !backup.exists() {
    std::fs::write(&backup, &text).with_context(|| format!("write {}", backup.display()))?;
  }
  std::fs::write(&path, updated).with_context(|| format!("write {}", path.display()))?;
  Ok(path)
}

/// Removes the line of `key` inside `table` from TOML `text`, and reports if it removed one.
fn strip_key(text: &str, table: &str, key: &str) -> (String, bool) {
  let mut current = String::new();
  let mut removed = false;
  let mut kept = Vec::new();
  for line in text.split_inclusive('\n') {
    let trimmed = line.trim();
    if let Some(name) = trimmed
      .strip_prefix('[')
      .and_then(|rest| rest.strip_suffix(']'))
    {
      current = name.trim().to_owned();
    } else if current == table
      && trimmed
        .strip_prefix(key)
        .is_some_and(|rest| rest.trim_start().starts_with('='))
    {
      removed = true;
      continue;
    }
    kept.push(line);
  }
  (kept.concat(), removed)
}

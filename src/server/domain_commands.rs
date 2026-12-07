// Copyright 2026 ByteLand Technology Limited
// SPDX-License-Identifier: MIT

//! Custom `workspace/executeCommand` handlers for binaries, queries, mutations, and renames.

use std::sync::atomic::Ordering;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use tower_lsp_server::ls_types::Uri;

use super::{OpenProgress, ProgramAnalysis, Server, job_error, job_id};
use crate::backend::{McpBackend, list_all};
use crate::diagnose::{self, Fix};
use crate::document::{canonical_virtual_uri, matches_text};
use crate::workbench;

/// Optional string fields that `session.open` accepts for `.gpr` selection and firmware imports.
const OPEN_STRING_OPTIONS: [&str; 5] = [
  "programName",
  "processor",
  "compilerSpec",
  "loader",
  "baseAddress",
];

/// Copies optional `session.open` fields from `arg` into `parameters` and reports if any exist.
fn copy_open_options(arg: &Value, parameters: &mut Map<String, Value>) -> Result<bool> {
  let mut added = false;
  for field in OPEN_STRING_OPTIONS {
    if let Some(value) = arg.get(field).filter(|value| !value.is_null()) {
      let text = value
        .as_str()
        .with_context(|| format!("{field} must be a string"))?
        .trim();
      if !text.is_empty() {
        parameters.insert(field.to_owned(), json!(text));
        added = true;
      }
    }
  }
  if let Some(value) = arg.get("reimport").filter(|value| !value.is_null()) {
    let reimport = value.as_bool().context("reimport must be a boolean")?;
    parameters.insert(String::from("reimport"), json!(reimport));
    added = true;
  }
  Ok(added)
}

impl Server {
  /// Applies a repair that the user approved and tells the client to restart the language client.
  ///
  /// A `setJavaHome` repair only stops the shared daemon, because the client stores the
  /// `ghidraLsp.javaHome` setting and starts the next daemon with it.
  async fn handle_apply_fix(arg: &Value, backend: &McpBackend) -> Result<Value> {
    let fix: Fix = serde_json::from_value(arg.get("fix").cloned().context("fix is required")?)
      .context("fix is not a known repair")?;
    match &fix {
      Fix::SetJavaHome { java_home } => {
        ensure!(
          std::path::Path::new(java_home).join("bin").is_dir(),
          "java home has no bin directory: {java_home}"
        );
        backend.shutdown_daemon().await;
        Ok(json!({"restartClient": true, "javaHome": java_home}))
      }
      Fix::RemoveConfigKey { table, key } => {
        let path = diagnose::remove_config_key(table, key)?;
        backend.reset().await;
        Ok(json!({"restartClient": true, "configPath": path}))
      }
    }
  }

  /// Dispatches binary lifecycle, policy-checked MCP, and rename management commands.
  pub(super) async fn execute_domain_command(
    &self,
    command: &str,
    arg: Value,
    backend: &McpBackend,
  ) -> Result<Value> {
    match command {
      "ghidra.beginOpenBinary" | "ghidra.beginReanalyze" => {
        self.handle_begin_job(command, &arg, backend).await
      }
      "ghidra.pollOpenBinary" => self.handle_poll_open_binary(&arg, backend).await,
      "ghidra.applyFix" => Self::handle_apply_fix(&arg, backend).await,
      "ghidra.openBinary" => self.handle_open_binary(&arg, backend).await,
      "ghidra.closeSession" => self.end_session(&arg, backend, "close").await,
      "ghidra.deleteSession" => self.end_session(&arg, backend, "delete").await,
      "ghidra.reanalyze" => self.handle_reanalyze(&arg, backend).await,
      "ghidra.cancelJob" => self.handle_cancel_job(&arg, backend).await,
      "ghidra.binaryInterface" => {
        let md5 = self.scoped_md5(&arg)?;
        crate::binary::interface(backend, &md5).await
      }
      "ghidra.query" => {
        let (domain, operation, _) = workbench::operation(&arg)?;
        let md5 = if workbench::session_required(domain, operation) {
          Some(self.scoped_md5(&arg)?)
        } else {
          None
        };
        workbench::query(backend, md5.as_deref(), &arg).await
      }
      "ghidra.mutate" => self.handle_mutate(&arg, backend).await,
      "ghidra.renameState" => self.handle_rename_state(&arg),
      "ghidra.saveDocument" => self.handle_save_document(&arg).await,
      "ghidra.refreshDocument" => self.handle_refresh_document(&arg).await,
      "ghidra.program" | "ghidra.symbols" | "ghidra.types" | "ghidra.type" => {
        self.handle_catalog_command(command, &arg, backend).await
      }
      "ghidra.refresh" | "ghidra.discardRename" => {
        let md5 = self.scoped_md5(&arg)?;
        let session_guard = self.engine.lock_session(&md5).await;
        self.view_cache.invalidate(&md5).await;
        let changes = if command == "ghidra.refresh" {
          self.engine.refresh_session_locked(&md5, None).await?
        } else {
          self.engine.discard_locked(&md5)?
        };
        let uris: Vec<Uri> = self
          .engine
          .read_state()
          .docs
          .values()
          .filter(|d| d.md5 == md5)
          .map(|d| d.uri.clone())
          .collect();
        drop(session_guard);
        self.apply_refresh(changes).await?;
        for uri in uris {
          self.report(&uri).await;
        }
        self.changed(&md5).await;
        Ok(Value::Null)
      }
      _ => bail!("Unknown command: {command}"),
    }
  }

  /// Starts an asynchronous binary-open or reanalysis job and returns its polling token.
  async fn handle_begin_job(
    &self,
    command: &str,
    arg: &Value,
    backend: &McpBackend,
  ) -> Result<Value> {
    let opening = command == "ghidra.beginOpenBinary";
    let (md5, response) = if opening {
      let response = self.open_session(arg, backend).await?;
      let md5 = response
        .pointer("/session/md5")
        .or_else(|| response.pointer("/session/id"))
        .and_then(Value::as_str)
        .context("session has no MD5")?
        .to_ascii_lowercase();
      (md5, response)
    } else {
      let md5 = self.scoped_md5(arg)?;
      ensure!(
        !self.engine.read_state().pending.contains_key(&md5),
        "Save or discard the pending rename before analysis"
      );
      crate::engine::record_checkpoint(backend, &md5, "Before program analysis").await?;
      let mut parameters = json!({});
      if let Some(analyzers) = arg.get("analyzers") {
        parameters["analyzers"] = analyzers.clone();
      }
      let response = backend
        .call("analysis", "start", Some(&md5), parameters)
        .await?;
      (md5, response)
    };
    let progress = OpenProgress {
      md5: md5.clone(),
      phase: if opening { "opening" } else { "analysis" },
      job_id: job_id(&response),
      error: None,
      diagnosis: None,
      detail: None,
      percentage: None,
      analyze_requested: opening && arg.get("analyze").and_then(Value::as_bool) == Some(true),
      analysis: ProgramAnalysis::default(),
    };
    ensure!(
      opening || progress.job_id.is_some(),
      "backend did not return an analysis job ID"
    );
    let token = format!("{md5}-{}", self.next_job.fetch_add(1, Ordering::Relaxed));
    let value = progress.value(&token);
    let mut jobs = self.open_jobs.lock().await;
    if jobs.len() >= 32 {
      jobs.retain(|_, p| p.phase != "ready" && p.error.is_none());
    }
    jobs.insert(token, progress);
    Ok(value)
  }

  /// Advances and reports status for an active binary-open or reanalysis job token.
  async fn handle_poll_open_binary(&self, arg: &Value, backend: &McpBackend) -> Result<Value> {
    let token = arg
      .get("token")
      .and_then(Value::as_str)
      .context("token is required")?;
    let mut progress = self
      .open_jobs
      .lock()
      .await
      .get(token)
      .cloned()
      .context("Unknown program operation; list sessions to recover the background task")?;
    if progress.phase == "ready" || progress.error.is_some() {
      return Ok(progress.value(token));
    }
    if let Some(id) = &progress.job_id {
      let state = backend
        .call("job", "get", None, json!({"jobId": id}))
        .await?;
      let job = state.get("job").unwrap_or(&state);
      match job.get("status").and_then(Value::as_str) {
        Some("completed") => {}
        Some("failed" | "cancelled") => {
          let fallback = format!("Ghidra {} job did not complete", progress.phase);
          let raw_error = job_error(job);
          let diagnosis = diagnose::classify_open_failure(
            &progress.md5,
            raw_error.as_deref().unwrap_or(&fallback),
          )
          .await;
          progress.error = Some(if diagnosis.summary == fallback {
            fallback
          } else {
            format!("{fallback}: {}", diagnosis.summary)
          });
          progress.diagnosis = Some(diagnosis);
          progress.analysis.running = false;
          let md5 = progress.md5.clone();
          let value = progress.value(token);
          self
            .open_jobs
            .lock()
            .await
            .insert(token.to_owned(), progress);
          self.engine.invalidate_symbols(&md5);
          self.changed(&md5).await;
          return Ok(value);
        }
        _ => {
          progress.detail = job
            .get("message")
            .or_else(|| job.get("description"))
            .or_else(|| job.get("phase"))
            .and_then(Value::as_str)
            .map(str::to_owned);
          progress.percentage = [
            job.get("percentage"),
            job.get("progress"),
            job.pointer("/progress/progress"),
          ]
          .into_iter()
          .flatten()
          .find_map(Value::as_f64);
          self
            .open_jobs
            .lock()
            .await
            .insert(token.to_owned(), progress.clone());
          return Ok(progress.value(token));
        }
      }
    }
    if progress.phase == "opening" {
      progress.analysis = self.program_analysis(&progress.md5).await?;
      if progress.analyze_requested && !progress.analysis.analyzed && !progress.analysis.running {
        ensure!(
          !self.engine.read_state().pending.contains_key(&progress.md5),
          "Save or discard the pending rename before analysis"
        );
        let started = backend
          .call("analysis", "start", Some(&progress.md5), json!({}))
          .await?;
        progress.job_id =
          Some(job_id(&started).context("backend did not return an analysis job ID")?);
        progress.phase = "analysis";
      } else {
        progress.job_id = None;
        progress.phase = "ready";
      }
    } else {
      let session_guard = self.engine.lock_session(&progress.md5).await;
      workbench::persist(backend, &progress.md5)
        .await
        .context("Analysis completed, but project persistence failed")?;
      self.engine.bump_epoch(&progress.md5);
      self.view_cache.invalidate(&progress.md5).await;
      // Preserve in-flight rename previews started while analysis ran in the background.
      let has_pending = self.engine.read_state().pending.contains_key(&progress.md5);
      let changes = if has_pending {
        vec![]
      } else {
        self
          .engine
          .refresh_session_locked(&progress.md5, None)
          .await?
      };
      drop(session_guard);
      self.apply_refresh(changes).await?;
      progress.analysis = self.program_analysis(&progress.md5).await?;
      progress.phase = "ready";
      self.changed(&progress.md5).await;
    }
    let value = progress.value(token);
    self
      .open_jobs
      .lock()
      .await
      .insert(token.to_owned(), progress);
    Ok(value)
  }

  /// Opens a backend session from a binary or `.gpr` `path`, or from a saved program `md5`.
  async fn open_session(&self, arg: &Value, backend: &McpBackend) -> Result<Value> {
    ensure!(
      arg.get("path").is_some() != arg.get("md5").is_some(),
      "provide exactly one binary or .gpr path, or one saved program MD5"
    );
    let mut parameters = Map::new();
    let mut gpr_target = false;
    let md5 = if let Some(path) = arg.get("path") {
      let path = path
        .as_str()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .context("path must be a nonempty string")?;
      gpr_target = std::path::Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("gpr"));
      parameters.insert(String::from("path"), json!(path));
      None
    } else {
      ensure!(
        arg.get("md5").and_then(Value::as_str).is_some(),
        "md5 must be a string"
      );
      Some(self.scoped_md5(arg)?)
    };
    let has_options = copy_open_options(arg, &mut parameters)?;
    if gpr_target || has_options {
      backend.check_extended_open(gpr_target).await?;
    }
    let opened = backend
      .call("session", "open", md5.as_deref(), Value::Object(parameters))
      .await?;
    if let Some(expected) = md5 {
      let actual = opened
        .pointer("/session/md5")
        .or_else(|| opened.pointer("/session/id"))
        .and_then(Value::as_str)
        .context("session has no MD5")?;
      ensure!(
        actual.eq_ignore_ascii_case(&expected),
        "backend opened a different saved program"
      );
    }
    Ok(opened)
  }

  /// Synchronously opens a program session, optionally runs analysis, and selects it.
  async fn handle_open_binary(&self, arg: &Value, backend: &McpBackend) -> Result<Value> {
    let opened = self.open_session(arg, backend).await?;
    let md5 = opened
      .pointer("/session/md5")
      .or_else(|| opened.pointer("/session/id"))
      .and_then(Value::as_str)
      .context("session has no MD5")?
      .to_ascii_lowercase();
    if let Some(job) = opened.get("job") {
      self.wait_job(job).await?;
    } else if let Some(id) = opened.get("jobId") {
      self.wait_job(&json!({"id": id})).await?;
    }
    let mut analysis = self.program_analysis(&md5).await?;
    if arg.get("analyze").and_then(Value::as_bool) == Some(true)
      && !analysis.analyzed
      && !analysis.running
    {
      ensure!(
        !self.engine.read_state().pending.contains_key(&md5),
        "Save or discard the pending rename before analysis"
      );
      let started = backend
        .call("analysis", "start", Some(&md5), json!({}))
        .await?;
      self
        .wait_job(started.get("job").unwrap_or(&started))
        .await?;
      let session_guard = self.engine.lock_session(&md5).await;
      workbench::persist(backend, &md5)
        .await
        .context("Analysis completed, but project persistence failed")?;
      self.engine.bump_epoch(&md5);
      drop(session_guard);
      self.view_cache.invalidate(&md5).await;
      analysis = self.program_analysis(&md5).await?;
    }
    self.engine.select(&md5).await?;
    Ok(json!({"md5": md5, "analyzed": analysis.analyzed, "analysisRunning": analysis.running}))
  }

  /// Ends a clean program session with the backend `close` or `delete` operation and clears
  /// cached engine state for that session. `delete` also removes the project and checkpoints.
  async fn end_session(&self, arg: &Value, backend: &McpBackend, operation: &str) -> Result<Value> {
    let md5 = self.scoped_md5(arg)?;
    let session_guard = self.engine.lock_session(&md5).await;
    {
      let state = self.engine.read_state();
      ensure!(
        !state.pending.contains_key(&md5),
        "Save or discard this program's pending rename before closing or deleting it"
      );
      ensure!(
        !state.docs.values().any(|d| d.md5 == md5 && !d.clean()),
        "Discard this program's unsaved edits before closing or deleting it"
      );
    }
    let result = backend
      .call(
        "session",
        operation,
        Some(&md5),
        if operation == "close" {
          json!({"force": arg.get("force").and_then(Value::as_bool).unwrap_or(false)})
        } else {
          json!({})
        },
      )
      .await?;
    self.engine.forget_session(&md5);
    drop(session_guard);
    self.view_cache.invalidate(&md5).await;
    for progress in self
      .open_jobs
      .lock()
      .await
      .values_mut()
      .filter(|p| p.md5 == md5 && p.phase != "ready")
    {
      progress.error =
        Some("The program was closed or deleted while its operation was pending".into());
    }
    self.changed(&md5).await;
    Ok(result)
  }

  /// Starts program analysis and optionally waits for completion and document regeneration.
  async fn handle_reanalyze(&self, arg: &Value, backend: &McpBackend) -> Result<Value> {
    let md5 = self.scoped_md5(arg)?;
    ensure!(
      !self.engine.read_state().pending.contains_key(&md5),
      "Save or discard the pending rename before analysis"
    );
    crate::engine::record_checkpoint(backend, &md5, "Before program analysis").await?;
    let mut parameters = json!({});
    if let Some(analyzers) = arg.get("analyzers") {
      parameters["analyzers"] = analyzers.clone();
    }
    let started = backend
      .call("analysis", "start", Some(&md5), parameters)
      .await?;
    let wait = arg.get("wait").and_then(Value::as_bool).unwrap_or(true);
    if wait {
      self
        .wait_job(started.get("job").unwrap_or(&started))
        .await?;
      let session_guard = self.engine.lock_session(&md5).await;
      workbench::persist(backend, &md5)
        .await
        .context("Analysis completed, but project persistence failed")?;
      self.engine.bump_epoch(&md5);
      self.view_cache.invalidate(&md5).await;
      let changes = self.engine.refresh_session_locked(&md5, None).await?;
      drop(session_guard);
      self.apply_refresh(changes).await?;
    } else {
      self.engine.bump_epoch(&md5);
    }
    self.changed(&md5).await;
    Ok(json!({"md5": md5, "job": started.get("job").unwrap_or(&started), "waited": wait}))
  }

  /// Executes a policy-checked MCP write operation followed by project persistence and refresh.
  async fn handle_mutate(&self, arg: &Value, backend: &McpBackend) -> Result<Value> {
    let md5 = self.scoped_md5(arg)?;
    let (domain, operation, parameters) = workbench::operation(arg)?;
    workbench::allow_write(domain, operation, &parameters)?;
    let session_guard = self.engine.lock_session(&md5).await;
    Self::ensure_program_clean(&self.engine.read_state(), &md5)?;
    if (domain, operation) != ("program", "save") {
      crate::engine::record_checkpoint(backend, &md5, &format!("Before {domain}.{operation}"))
        .await?;
    }
    let (tool, tool_operation) = workbench::mcp_operation(domain, operation);
    self.engine.invalidate_symbols(&md5);
    let call_result = backend
      .call(tool, &tool_operation, Some(&md5), parameters)
      .await;
    self.engine.invalidate_symbols(&md5);
    let result = call_result.context(
      "Modification may have reached Ghidra; refresh and inspect the actual program state before retrying",
    )?;
    workbench::check_write_result(domain, operation, &result)?;
    let saved_result = ((domain, operation) == ("program", "save")).then_some(&result);
    self
      .commit_and_refresh(session_guard, backend, &md5, saved_result)
      .await?;
    Ok(json!({"md5": md5, "persisted": true, "result": result}))
  }

  /// Reports pending rename metadata and affected documents for the scoped session.
  fn handle_rename_state(&self, arg: &Value) -> Result<Value> {
    let md5 = self.scoped_md5(arg)?;
    let state = self.engine.read_state();
    let pending = state.pending.get(&md5).map(|plan| {
      let applied = plan.patched
        || plan.expected.iter().any(|(uri, expected)| {
          state
            .docs
            .get(uri)
            .is_some_and(|doc| doc.current != doc.base && matches_text(&doc.current, expected))
        });
      let origin_applied = plan.patched
        || plan.expected.get(&plan.origin).is_some_and(|expected| {
          state
            .docs
            .get(&plan.origin)
            .is_some_and(|doc| matches_text(&doc.current, expected))
        });
      json!({
        "origin": plan.origin,
        "oldName": plan.symbol.name,
        "newName": plan.new_name,
        "documents": plan.expected.keys().collect::<Vec<_>>(),
        "applied": applied,
        "originApplied": origin_applied,
        "patched": plan.patched,
      })
    });
    Ok(json!({"pending": pending}))
  }

  /// Saves a virtual document from an explicit editor payload, planning single-identifier renames.
  async fn handle_save_document(&self, arg: &Value) -> Result<Value> {
    let raw_uri: Uri = arg
      .get("uri")
      .and_then(Value::as_str)
      .context("uri is required")?
      .parse()?;
    let uri = canonical_virtual_uri(&raw_uri);
    let text = arg
      .get("text")
      .and_then(Value::as_str)
      .context("text is required")?
      .to_owned();
    let md5 = self
      .engine
      .read_state()
      .docs
      .get(&uri)
      .context("Unknown virtual document")?
      .md5
      .clone();
    let session_guard = self.engine.lock_session(&md5).await;
    let text_to_save = {
      let mut state = self.engine.write_state();
      let (base, saved) = {
        let doc = state.docs.get(&uri).context("Unknown virtual document")?;
        (doc.base.clone(), doc.saved.clone())
      };
      let is_clean = matches_text(&text, &base)
        || matches_text(&text, &saved)
        || state
          .refresh_allowed
          .get(&uri)
          .is_some_and(|exp| matches_text(&text, exp));
      if is_clean {
        if let Some(d) = state.docs.get_mut(&uri) {
          d.current = text.clone();
          d.saved = text;
        }
        state.refresh_allowed.remove(&uri);
        return Ok(Value::Null);
      }

      let matches_pending = state
        .pending
        .get(&md5)
        .and_then(|p| p.expected.get(&uri))
        .is_some_and(|expected| matches_text(&text, expected));
      if !matches_pending
        && !state.pending.contains_key(&md5)
        && let Some((pos, new_name)) = state.detect_rename(&uri, &text)
      {
        let _ = state.rename(&uri, pos, &new_name);
      }

      let matches_pending_after = state
        .pending
        .get(&md5)
        .and_then(|p| p.expected.get(&uri))
        .is_some_and(|expected| matches_text(&text, expected));
      ensure!(
        matches_pending_after,
        "Cannot save changes to read-only decompiled text. Use F2 or Rename Symbol to rename functions, variables, or parameters."
      );

      let text_to_save = state
        .pending
        .get(&md5)
        .and_then(|p| p.expected.get(&uri).cloned())
        .unwrap_or(text);
      state
        .docs
        .get_mut(&uri)
        .context("Unknown virtual document")?
        .current = text_to_save.clone();
      text_to_save
    };
    let changes = self
      .engine
      .save_locked(&md5, &uri, Some(text_to_save))
      .await?;
    drop(session_guard);
    self.apply_refresh(changes).await?;
    self.report(&uri).await;
    self.changed(&md5).await;
    Ok(Value::Null)
  }

  /// Regenerates one clean virtual document and pushes updated buffer text if changed.
  async fn handle_refresh_document(&self, arg: &Value) -> Result<Value> {
    let raw_uri: Uri = arg
      .get("uri")
      .and_then(Value::as_str)
      .context("uri is required")?
      .parse()?;
    let uri = canonical_virtual_uri(&raw_uri);
    let md5 = self
      .engine
      .read_state()
      .docs
      .get(&uri)
      .context("Unknown virtual document")?
      .md5
      .clone();
    let session_guard = self.engine.lock_session(&md5).await;
    let changes = self.engine.refresh_document_locked(&uri).await?;
    let changed = !changes.is_empty();
    let text = self
      .engine
      .read_state()
      .docs
      .get(&uri)
      .context("Unknown virtual document")?
      .base
      .clone();
    drop(session_guard);
    self.apply_refresh(changes).await?;
    self.report(&uri).await;
    if changed {
      self.changed(&md5).await;
    }
    Ok(json!({"uri": uri, "text": text}))
  }

  /// Executes program metadata, symbol table, or data-type catalog read commands.
  async fn handle_catalog_command(
    &self,
    command: &str,
    arg: &Value,
    backend: &McpBackend,
  ) -> Result<Value> {
    let md5 = self.scoped_md5(arg)?;
    match command {
      "ghidra.program" => backend.call("program", "get", Some(&md5), json!({})).await,
      "ghidra.type" => {
        let path = arg
          .get("path")
          .and_then(Value::as_str)
          .context("type path is required")?;
        backend
          .call(
            "data_type",
            "get",
            Some(&md5),
            json!({"selector": {"path": path}}),
          )
          .await
      }
      _ => {
        let domain = if command == "ghidra.types" {
          "data_type"
        } else {
          "symbol"
        };
        let items = list_all(backend, domain, &md5, json!({"page": {"limit": 1000}})).await?;
        let scope = workbench::coverage(domain, &json!({}), items.len(), true);
        Ok(json!({"items": items, "coverage": scope}))
      }
    }
  }
}

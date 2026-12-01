//! `host import --hook`: what Claude Code's `SessionEnd` hook and Antigravity's `Stop` hook send
//! on stdin, and the transcript sources they sweep, with no I/O.
//!
//! Both hooks deliver a JSON object on stdin: Claude Code uses `snake_case` (`transcript_path`,
//! `session_id`, `hook_event_name`) and expects empty stdout; Antigravity uses `camelCase`
//! (`transcriptPath`, `conversationId`, `hookEventName`, `workspacePaths`, `cwd`) and expects a
//! JSON object on stdout (`{}` to let the turn stop). Either hook exits 0 when it imported or the
//! record was busy, and 1 on a failure — never 2.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use crate::host::antigravity::{SUMMARIES_DB, app_data_dir_from_transcript};
use crate::host::import::Source;

/// Which host agent invoked `host import --hook`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookKind {
    Claude,
    Antigravity,
}

/// What the hook reads from stdin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    pub kind: HookKind,
    pub transcript_path: PathBuf,
    pub session_id: Option<String>,
    pub hook_event_name: Option<String>,
    pub workspace: Option<PathBuf>,
}

/// How the hook exits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Done,
    Failed,
}

/// Raw stdin payload accepting either Claude Code's `snake_case` or Antigravity's `camelCase`
/// fields.
#[derive(Debug, Deserialize)]
struct RawInput {
    #[serde(default)]
    transcript_path: Option<PathBuf>,
    #[serde(default)]
    session_id: Option<String>,
    #[serde(default)]
    hook_event_name: Option<String>,
    #[serde(default, rename = "transcriptPath")]
    agy_transcript_path: Option<PathBuf>,
    #[serde(default, rename = "conversationId")]
    agy_conversation_id: Option<String>,
    #[serde(default, rename = "hookEventName")]
    agy_hook_event_name: Option<String>,
    #[serde(default, rename = "workspacePaths")]
    agy_workspace_paths: Vec<PathBuf>,
    #[serde(default)]
    cwd: Option<PathBuf>,
}

impl Exit {
    /// The process's exit code: 0 or 1, never 2.
    pub fn code(self) -> u8 {
        match self {
            Self::Done => 0,
            Self::Failed => 1,
        }
    }
}

/// The hook's input from `stdin`.
///
/// # Errors
///
/// Fails when it is empty, not JSON, or has neither `transcript_path` nor `transcriptPath` as an
/// absolute path.
pub fn read_input(stdin: &str) -> Result<Input> {
    ensure!(!stdin.trim().is_empty(), "The hook's input is empty");
    let raw: RawInput = serde_json::from_str(stdin)
        .context("The hook's input is not the JSON Claude Code or Antigravity sends")?;
    let input = if let Some(transcript_path) = raw.transcript_path {
        Input {
            kind: HookKind::Claude,
            transcript_path,
            session_id: raw.session_id,
            hook_event_name: raw.hook_event_name,
            workspace: raw.cwd,
        }
    } else if let Some(transcript_path) = raw.agy_transcript_path {
        let workspace = raw.agy_workspace_paths.into_iter().next().or(raw.cwd);
        Input {
            kind: HookKind::Antigravity,
            transcript_path,
            session_id: raw.agy_conversation_id,
            hook_event_name: raw.agy_hook_event_name,
            workspace,
        }
    } else {
        bail!("The hook's input has neither transcript_path nor transcriptPath");
    };
    ensure!(
        input.transcript_path.is_absolute(),
        "The hook's transcript path is not an absolute path"
    );
    Ok(input)
}

/// The transcript sources to sweep: `configured` when non-empty, else derived from `input`.
///
/// # Errors
///
/// Fails when `configured` is empty and no source can be derived from `input`.
pub fn sources(configured: &[Source], input: &Input) -> Result<Vec<Source>> {
    if !configured.is_empty() {
        return Ok(configured.to_vec());
    }
    match input.kind {
        HookKind::Claude => {
            let dir = input
                .transcript_path
                .parent()
                .map(Path::to_owned)
                .context("The hook's transcript_path has no directory")?;
            Ok(vec![Source::Claude(dir)])
        }
        HookKind::Antigravity => {
            if let (Some(app_data_dir), Some(workspace)) = (
                app_data_dir_from_transcript(&input.transcript_path),
                &input.workspace,
            ) && app_data_dir.join(SUMMARIES_DB).is_file()
            {
                return Ok(vec![Source::Antigravity {
                    app_data_dir,
                    workspace: workspace.clone(),
                }]);
            }
            let conversation_id = input
                .session_id
                .clone()
                .or_else(|| {
                    input
                        .transcript_path
                        .parent()?
                        .parent()?
                        .parent()?
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                })
                .context("The hook's Antigravity input has no conversationId")?;
            Ok(vec![Source::AntigravityFile {
                path: input.transcript_path.clone(),
                conversation_id,
            }])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::{env, fs, process};

    use serde_json::json;

    #[test]
    fn claude_hook_input_names_the_transcript_and_the_rest_is_ignored() {
        let stdin = json!({
            "session_id": "s1",
            "transcript_path": "/home/u/.claude/projects/-home-u-code/s1.jsonl",
            "cwd": "/home/u/code",
            "hook_event_name": "SessionEnd",
            "reason": "exit"
        })
        .to_string();
        let input = read_input(&stdin).unwrap();
        assert_eq!(input.kind, HookKind::Claude);
        assert_eq!(input.session_id.as_deref(), Some("s1"));
        assert_eq!(input.hook_event_name.as_deref(), Some("SessionEnd"));
        assert_eq!(
            sources(&[], &input).unwrap(),
            vec![Source::Claude(PathBuf::from(
                "/home/u/.claude/projects/-home-u-code"
            ))]
        );
        let override_sources = vec![Source::Claude(PathBuf::from("/elsewhere"))];
        assert_eq!(
            sources(&override_sources, &input).unwrap(),
            override_sources
        );
    }

    #[test]
    fn antigravity_stop_hook_uses_summaries_db_when_present_else_single_file() {
        let dir = env::temp_dir().join(format!("agent-bus-agy-hook-{}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        let transcript = dir.join("brain/c1/.system_generated/logs/transcript.jsonl");
        fs::create_dir_all(transcript.parent().unwrap()).unwrap();
        fs::write(&transcript, "").unwrap();

        let stdin = json!({
            "conversationId": "c1",
            "workspacePaths": ["/home/u/code/rust/sherpa"],
            "transcriptPath": transcript,
            "hookEventName": "Stop",
            "cwd": "/home/u/code/rust/sherpa"
        })
        .to_string();
        let input = read_input(&stdin).unwrap();
        assert_eq!(input.kind, HookKind::Antigravity);
        assert_eq!(input.session_id.as_deref(), Some("c1"));
        assert_eq!(input.hook_event_name.as_deref(), Some("Stop"));
        // Without conversation_summaries.db: falls back to importing the single transcript.
        assert_eq!(
            sources(&[], &input).unwrap(),
            vec![Source::AntigravityFile {
                path: transcript.clone(),
                conversation_id: "c1".to_owned(),
            }]
        );
        // With conversation_summaries.db present: sweeps the whole workspace (including subagents).
        fs::write(dir.join(SUMMARIES_DB), "").unwrap();
        assert_eq!(
            sources(&[], &input).unwrap(),
            vec![Source::Antigravity {
                app_data_dir: dir.clone(),
                workspace: PathBuf::from("/home/u/code/rust/sherpa"),
            }]
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn empty_garbage_or_incomplete_input_is_refused() {
        for stdin in [
            String::new(),
            "  \n".to_owned(),
            "garbage".to_owned(),
            json!({ "session_id": "s1" }).to_string(),
            json!({ "transcript_path": "relative.jsonl" }).to_string(),
            json!({ "transcriptPath": "relative.jsonl" }).to_string(),
        ] {
            assert!(read_input(&stdin).is_err(), "{stdin:?}");
        }
    }
}

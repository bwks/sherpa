//! Discovering and parsing Antigravity host transcripts
//! (`brain/<id>/.system_generated/logs/transcript.jsonl`), using `conversation_summaries.db` to
//! filter by workspace and link subagents to their parent conversation.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use jiff::Timestamp;
use serde_json::Value;
use tracing::instrument;
use turso::Builder;

use crate::host::transcript::{Entry, Response};
use crate::price::{STANDARD_SPEED, Tokens};
use crate::timing::{Class, classify};

/// The SQLite file in an Antigravity app data directory holding workspace and parent metadata.
pub const SUMMARIES_DB: &str = "conversation_summaries.db";
/// Directory under the Antigravity app data directory holding per-conversation data.
const BRAIN_DIR: &str = "brain";
/// Relative path from a conversation's brain directory to its transcript.
const TRANSCRIPT_REL: &str = ".system_generated/logs/transcript.jsonl";
/// Source value on `USER_INPUT` steps typed by the human user.
const USER_EXPLICIT: &str = "USER_EXPLICIT";
/// Prefix on `GENERIC` tool-result content lines naming when the tool finished.
const COMPLETED_AT_PREFIX: &str = "Completed At: ";
/// Query returning every conversation's ID, workspace URIs JSON array, and parent ID.
const CONVERSATIONS_SQL: &str =
    "SELECT conversation_id, workspace_uris, parent_conversation_id FROM conversation_summaries";

/// One Antigravity transcript file belonging to a workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationTranscript {
    pub path: PathBuf,
    pub conversation_id: String,
    pub session: String,
    pub agent_id: Option<String>,
}

/// Per-file state needed while parsing Antigravity transcript lines in order, so positional
/// `GENERIC` tool results close the tool calls started by the preceding `PLANNER_RESPONSE`.
#[derive(Debug, Default)]
pub struct ParserState {
    pending_calls: VecDeque<String>,
}

impl ParserState {
    /// Seed `pending_calls` with open tool-call IDs of `conversation_id`, ordered by
    /// `(step_index, call_index)` so an incremental read closes calls started in an earlier pass.
    pub fn with_open_calls(conversation_id: &str, open: &[String]) -> Self {
        let prefix = format!("{conversation_id}:");
        let mut parsed: Vec<((u64, u64), String)> = open
            .iter()
            .filter_map(|id| {
                let rest = id.strip_prefix(&prefix)?;
                let (step, index) = rest.split_once(':')?;
                let step: u64 = step.parse().ok()?;
                let index: u64 = index.parse().ok()?;
                Some(((step, index), id.clone()))
            })
            .collect();
        parsed.sort_by_key(|(order, _)| *order);
        Self {
            pending_calls: parsed.into_iter().map(|(_, id)| id).collect(),
        }
    }
}

/// Derive the Antigravity app data directory from a transcript path
/// (`<app_data_dir>/brain/<id>/.system_generated/logs/transcript.jsonl`).
pub fn app_data_dir_from_transcript(path: &Path) -> Option<PathBuf> {
    let logs = path.parent()?;
    let system_generated = logs.parent()?;
    let conversation = system_generated.parent()?;
    let brain = conversation.parent()?;
    if brain.file_name().and_then(|name| name.to_str()) != Some(BRAIN_DIR) {
        return None;
    }
    brain.parent().map(Path::to_owned)
}

/// Discover Antigravity transcripts under `app_data_dir` whose `workspace_uris` include
/// `workspace`, mapping subagents to their root conversation as `session` and their own
/// conversation ID as `agent_id`.
///
/// # Errors
///
/// Fails when `conversation_summaries.db` cannot be opened or queried.
#[instrument(level = "debug", skip_all, fields(dir = %app_data_dir.display(), workspace = %workspace.display()))]
pub async fn discover(
    app_data_dir: &Path,
    workspace: &Path,
) -> Result<Vec<ConversationTranscript>> {
    let db_path = app_data_dir.join(SUMMARIES_DB);
    let location = db_path
        .to_str()
        .context("The Antigravity database path is not valid UTF-8")?;
    let db = Builder::new_local(location)
        .read_only(true)
        .experimental_without_rowid(true)
        .experimental_multiprocess_wal(true)
        .build()
        .await
        .with_context(|| format!("Unable to open {}", db_path.display()))?;
    let conn = db
        .connect()
        .with_context(|| format!("Unable to connect to {}", db_path.display()))?;
    let mut rows = conn
        .query(CONVERSATIONS_SQL, ())
        .await
        .with_context(|| format!("Unable to read conversations from {}", db_path.display()))?;

    let target_uri = workspace_uri(workspace);
    let mut all = Vec::new();
    while let Some(row) = rows
        .next()
        .await
        .with_context(|| format!("Unable to read a row from {}", db_path.display()))?
    {
        let id = row
            .get_value(0)
            .ok()
            .and_then(|v| v.as_text().cloned())
            .unwrap_or_default();
        let uris = row
            .get_value(1)
            .ok()
            .and_then(|v| v.as_text().cloned())
            .unwrap_or_default();
        let parent = row
            .get_value(2)
            .ok()
            .and_then(|v| v.as_text().cloned())
            .unwrap_or_default();
        if !id.is_empty() {
            all.push((id, uris, parent));
        }
    }

    let mut found = Vec::new();
    for (id, uris, parent) in &all {
        if !matches_workspace(uris, &target_uri) {
            continue;
        }
        let path = app_data_dir.join(BRAIN_DIR).join(id).join(TRANSCRIPT_REL);
        if !path.is_file() {
            continue;
        }
        let (session, agent_id) = if parent.is_empty() {
            (id.clone(), None)
        } else {
            (root_session(parent, &all), Some(id.clone()))
        };
        found.push(ConversationTranscript {
            path,
            conversation_id: id.clone(),
            session,
            agent_id,
        });
    }
    Ok(found)
}

/// Canonical `file://` URI for `workspace`, without a trailing slash (except `/`).
pub fn workspace_uri(workspace: &Path) -> String {
    let text = workspace.to_string_lossy();
    let trimmed = if text.len() > 1 {
        text.trim_end_matches('/')
    } else {
        text.as_ref()
    };
    format!("file://{trimmed}")
}

/// Whether the JSON array `uris_json` contains `target_uri` (tolerating trailing slashes).
fn matches_workspace(uris_json: &str, target_uri: &str) -> bool {
    let Ok(uris) = serde_json::from_str::<Vec<String>>(uris_json) else {
        return false;
    };
    uris.iter().any(|uri| {
        let normalized = if uri.len() > "file:///".len() {
            uri.trim_end_matches('/')
        } else {
            uri.as_str()
        };
        normalized == target_uri
    })
}

/// Walk `parent_conversation_id` links up to the root conversation, bounded against cycles.
fn root_session(parent: &str, all: &[(String, String, String)]) -> String {
    let mut current = parent;
    for _ in 0..16 {
        let Some((_, _, next)) = all.iter().find(|(id, _, _)| id == current) else {
            break;
        };
        if next.is_empty() {
            break;
        }
        current = next;
    }
    current.to_owned()
}

/// Parse one Antigravity `transcript.jsonl` JSON line for `conversation_id`, belonging to
/// `session` and optional subagent `agent_id`.
///
/// # Errors
///
/// Fails when the line is not JSON, or a line that needs a timestamp has none that parses.
pub fn parse_line(
    line: &str,
    conversation_id: &str,
    session: &str,
    agent_id: Option<&str>,
    state: &mut ParserState,
) -> Result<Entry> {
    let value: Value = serde_json::from_str(line).context("Not JSON")?;
    let Some(step_index) = value["step_index"].as_u64() else {
        return Ok(Entry::Nothing);
    };
    match value["type"].as_str() {
        Some("USER_INPUT") => {
            state.pending_calls.clear();
            let from_user = value["source"].as_str() == Some(USER_EXPLICIT);
            Ok(Entry::Prompt {
                id: format!("{conversation_id}:{step_index}"),
                session: session.to_owned(),
                agent_id: agent_id.map(str::to_owned),
                at_ms: parse_timestamp(&value["created_at"])?,
                from_user,
            })
        }
        Some("PLANNER_RESPONSE") => {
            let Some(model) = value["model"].as_str().filter(|m| !m.is_empty()) else {
                return Ok(Entry::Nothing);
            };
            let has_tokens = value.get("input_tokens").is_some()
                || value.get("output_tokens").is_some()
                || value.get("cache_read_tokens").is_some();
            if !has_tokens {
                return Ok(Entry::Nothing);
            }
            let at_ms = parse_timestamp(&value["created_at"])?;
            let calls: Vec<(String, Class)> = value["tool_calls"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
                .map(|(index, call)| {
                    let id = format!("{conversation_id}:{step_index}:{index}");
                    let name = call["name"].as_str().unwrap_or_default();
                    let class = classify(name, &call["args"]);
                    state.pending_calls.push_back(id.clone());
                    (id, class)
                })
                .collect();
            let tokens = Tokens {
                input: value["input_tokens"].as_u64().unwrap_or_default(),
                output: value["output_tokens"].as_u64().unwrap_or_default(),
                cache_read: value["cache_read_tokens"].as_u64().unwrap_or_default(),
                cache_write_5m: 0,
                cache_write_1h: 0,
            };
            Ok(Entry::Response(Response {
                message_id: format!("{conversation_id}:{step_index}"),
                session: session.to_owned(),
                agent_id: agent_id.map(str::to_owned),
                at_ms,
                model: model.to_owned(),
                speed: STANDARD_SPEED.to_owned(),
                tokens,
                calls,
            }))
        }
        Some("GENERIC") => {
            let Some(id) = state.pending_calls.pop_front() else {
                return Ok(Entry::Nothing);
            };
            let at_ms = completed_at_ms(&value)?;
            Ok(Entry::Results {
                session: session.to_owned(),
                agent_id: agent_id.map(str::to_owned),
                at_ms,
                ids: vec![id],
            })
        }
        _ => Ok(Entry::Nothing),
    }
}

/// Completion timestamp of a `GENERIC` tool-result step: `Completed At: <rfc3339>` in its first
/// lines when present, else `created_at`.
fn completed_at_ms(value: &Value) -> Result<u64> {
    if let Some(content) = value["content"].as_str() {
        for line in content.lines().take(4) {
            if let Some(rest) = line.strip_prefix(COMPLETED_AT_PREFIX)
                && let Ok(ms) = parse_rfc3339(rest.trim())
            {
                return Ok(ms);
            }
        }
    }
    parse_timestamp(&value["created_at"])
}

fn parse_timestamp(value: &Value) -> Result<u64> {
    let text = value.as_str().context("The line has no created_at")?;
    parse_rfc3339(text)
}

fn parse_rfc3339(text: &str) -> Result<u64> {
    let at: Timestamp = text
        .parse()
        .with_context(|| format!("The timestamp '{text}' is not one"))?;
    u64::try_from(at.as_millisecond()).context("The timestamp is before 1970")
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use serde_json::json;

    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("agent-bus-agy-{name}-{}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn antigravity_steps_parse_into_prompts_responses_and_tool_results() {
        let mut state = ParserState::default();
        let prompt = json!({
            "step_index": 0,
            "source": "USER_EXPLICIT",
            "type": "USER_INPUT",
            "status": "DONE",
            "created_at": "2026-12-01T18:54:59Z",
            "content": "Run tests"
        });
        assert_eq!(
            parse_line(&prompt.to_string(), "c1", "c1", None, &mut state).unwrap(),
            Entry::Prompt {
                id: "c1:0".to_owned(),
                session: "c1".to_owned(),
                agent_id: None,
                at_ms: parse_rfc3339("2026-12-01T18:54:59Z").unwrap(),
                from_user: true,
            }
        );

        let response = json!({
            "step_index": 1,
            "source": "MODEL",
            "type": "PLANNER_RESPONSE",
            "status": "DONE",
            "created_at": "2026-12-01T18:54:59Z",
            "model": "gemini-4-neon-high",
            "input_tokens": 11_755,
            "cache_read_tokens": 2_000,
            "output_tokens": 548,
            "tool_calls": [
                { "name": "read_file", "args": { "Path": r#""/src/lib.rs""# } },
                { "name": "run_command", "args": { "CommandLine": r#""cargo test -p agent-bus""# } }
            ]
        });
        assert_eq!(
            parse_line(&response.to_string(), "c1", "c1", None, &mut state).unwrap(),
            Entry::Response(Response {
                message_id: "c1:1".to_owned(),
                session: "c1".to_owned(),
                agent_id: None,
                at_ms: parse_rfc3339("2026-12-01T18:54:59Z").unwrap(),
                model: "gemini-4-neon-high".to_owned(),
                speed: "standard".to_owned(),
                tokens: Tokens {
                    input: 11_755,
                    output: 548,
                    cache_read: 2_000,
                    cache_write_5m: 0,
                    cache_write_1h: 0,
                },
                calls: vec![
                    ("c1:1:0".to_owned(), Class::Work),
                    ("c1:1:1".to_owned(), Class::Testing),
                ],
            })
        );

        let result_0 = json!({
            "step_index": 2,
            "source": "MODEL",
            "type": "GENERIC",
            "status": "DONE",
            "created_at": "2026-12-01T18:55:06Z",
            "content": "Created At: 2026-12-01T18:55:06Z\nCompleted At: 2026-12-01T18:55:08Z\nok"
        });
        assert_eq!(
            parse_line(&result_0.to_string(), "c1", "c1", None, &mut state).unwrap(),
            Entry::Results {
                session: "c1".to_owned(),
                agent_id: None,
                at_ms: parse_rfc3339("2026-12-01T18:55:08Z").unwrap(),
                ids: vec!["c1:1:0".to_owned()],
            }
        );

        let result_1 = json!({
            "step_index": 3,
            "source": "MODEL",
            "type": "GENERIC",
            "status": "DONE",
            "created_at": "2026-12-01T18:55:07Z",
            "content": "Created At: 2026-12-01T18:55:07Z\nCompleted At: 2026-12-01T18:55:18Z\nok"
        });
        assert_eq!(
            parse_line(&result_1.to_string(), "c1", "c1", None, &mut state).unwrap(),
            Entry::Results {
                session: "c1".to_owned(),
                agent_id: None,
                at_ms: parse_rfc3339("2026-12-01T18:55:18Z").unwrap(),
                ids: vec!["c1:1:1".to_owned()],
            }
        );
    }

    #[test]
    fn open_calls_seed_resumes_positional_tool_results_in_step_order() {
        let open = vec![
            "c1:10:0".to_owned(),
            "c1:2:1".to_owned(),
            "c1:2:0".to_owned(),
            "other:1:0".to_owned(),
        ];
        let mut state = ParserState::with_open_calls("c1", &open);
        let generic = json!({
            "step_index": 3,
            "source": "MODEL",
            "type": "GENERIC",
            "status": "DONE",
            "created_at": "2026-12-01T18:55:07Z",
            "content": "ok"
        });
        for expected in ["c1:2:0", "c1:2:1", "c1:10:0"] {
            assert_eq!(
                parse_line(&generic.to_string(), "c1", "c1", None, &mut state).unwrap(),
                Entry::Results {
                    session: "c1".to_owned(),
                    agent_id: None,
                    at_ms: parse_rfc3339("2026-12-01T18:55:07Z").unwrap(),
                    ids: vec![expected.to_owned()],
                }
            );
        }
        assert_eq!(
            parse_line(&generic.to_string(), "c1", "c1", None, &mut state).unwrap(),
            Entry::Nothing
        );
    }

    #[test]
    fn app_data_dir_is_derived_only_from_brain_transcript_paths() {
        let path = Path::new(
            "/home/u/.gemini/antigravity-cli/brain/c1/.system_generated/logs/transcript.jsonl",
        );
        assert_eq!(
            app_data_dir_from_transcript(path).as_deref(),
            Some(Path::new("/home/u/.gemini/antigravity-cli"))
        );
        assert_eq!(
            app_data_dir_from_transcript(Path::new("/home/u/.claude/projects/x/s1.jsonl")),
            None
        );
    }

    #[tokio::test]
    async fn discover_filters_by_workspace_and_links_nested_subagents() {
        let dir = scratch("discover");
        let db_path = dir.join(SUMMARIES_DB);
        let db = Builder::new_local(db_path.to_str().unwrap())
            .build()
            .await
            .unwrap();
        let conn = db.connect().unwrap();
        conn.execute_batch(
            r#"CREATE TABLE conversation_summaries (
                conversation_id TEXT PRIMARY KEY,
                workspace_uris TEXT NOT NULL,
                parent_conversation_id TEXT NOT NULL DEFAULT ''
            );
            INSERT INTO conversation_summaries VALUES
                ('root1', '["file:///work/sherpa"]', ''),
                ('sub1', '["file:///work/sherpa/"]', 'root1'),
                ('sub2', '["file:///work/sherpa"]', 'sub1'),
                ('other', '["file:///work/elsewhere"]', ''),
                ('missing', '["file:///work/sherpa"]', '');"#,
        )
        .await
        .unwrap();
        drop(conn);
        drop(db);

        for id in ["root1", "sub1", "sub2", "other"] {
            let path = dir.join(BRAIN_DIR).join(id).join(TRANSCRIPT_REL);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "").unwrap();
        }

        let mut found = discover(&dir, Path::new("/work/sherpa")).await.unwrap();
        found.sort_by(|a, b| a.conversation_id.cmp(&b.conversation_id));
        assert_eq!(
            found
                .iter()
                .map(|c| (
                    c.conversation_id.as_str(),
                    c.session.as_str(),
                    c.agent_id.as_deref()
                ))
                .collect::<Vec<_>>(),
            [
                ("root1", "root1", None),
                ("sub1", "root1", Some("sub1")),
                ("sub2", "root1", Some("sub2")),
            ]
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}

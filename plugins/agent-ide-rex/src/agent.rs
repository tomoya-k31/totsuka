//! The Rex adapter logic: translate the Orchestrator's agent_ide calls into
//! `rex` CLI invocations, keeping the herdr / orca contract — hook-reported
//! completion, an exit deadman for a state stream, pane control and screen
//! snapshots ([ADR-0082] for why that contract). Facts below were measured on
//! Rex 1.0.1 (see `ai-docs/references/rex-cli-control.md`).
//!
//! - **One Rex session per task.** `session.create` makes an empty session
//!   labelled `{repo}: {title}` (what the session picker shows), and `rex run`
//!   opens the agent's terminal in it with the block label
//!   `totsuka {task_id}` — the ownership marker herdr puts on its workspace
//!   and `doctor` strips to find the task. Cancel and release end the whole
//!   session, so nothing of the task is left behind.
//! - **The session id is `<session>/<block>`.** Both are UUIDs Rex never
//!   reuses, and every block call needs its session.
//! - **The launch is `tool_launch`, verbatim, as argv**: `rex run -- argv…`
//!   starts it with the login shell's environment but no shell parsing, so
//!   nothing needs quoting. The env goes through a FIFO
//!   ([`plugin_sdk::env_handoff`]): Rex saves `--env` with the terminal.
//! - **`env -u OSC7577_TOKEN` comes first.** Rex resumes a program that
//!   reports itself through the Program Resume Protocol when its server
//!   restarts, and Claude Code does: Rex would run `claude --resume <id>` on
//!   its own, outside totsuka and without the launch env. Without the token
//!   nothing in the terminal can report (measured: no resume record).
//! - **The prompt is pasted once the agent is ready**: `block.event` paste
//!   (bracketed, so a multi-line prompt is one turn), then Enter. Ready is
//!   the first program status the agent reports (Claude Code: `idle`, ~0.4s
//!   after launch), or bracketed paste mode held for a moment by a tool that
//!   reports none.
//!
//! [ADR-0082]: https://github.com/tomoya-k31/totsuka/blob/main/ai-docs/decisions/adr-0082-orca-herdr-parity.md

use std::path::Path;
use std::time::Duration;

use plugin_protocol::methods::{
    AgentState, DiagnosticsSnapshotResult, NotReleased, SessionAttachResult, SessionFocusResult,
    SessionInfo, SessionListResult, SessionReleaseParams, SessionReleaseResult, StateNotification,
    TaskDispatchParams, TaskDispatchResult,
};
use plugin_sdk::env_handoff::{EnvHandoff, reader_argv};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::cli::{Output, RexCli};
use crate::error::RexError;
use crate::state::map_rex_state;

/// The block label that marks a terminal as totsuka's, followed by the task's
/// `source_task_id`.
const OWNED_PREFIX: &str = "totsuka ";

/// How long a freshly launched agent is given to become ready before the
/// prompt is pasted anyway. Also the env FIFO's wait: the reader runs before
/// the agent does, so a terminal that has not got that far by now never will.
pub const STARTUP_WAIT: Duration = Duration::from_secs(60);

/// The spacing of the readiness checks.
const READY_POLL: Duration = Duration::from_millis(250);

/// How long bracketed paste mode must stay on before a tool that reports no
/// program status counts as ready.
const PASTE_SETTLE: Duration = Duration::from_secs(2);

/// One `rex wait` in the deadman loop. The loop asks again when it runs out,
/// so this only bounds how long one CLI process lives.
const EXIT_WAIT_SECS: u64 = 600;

/// The first pause after a wait that settled nothing; doubles up to
/// [`MAX_ERROR_BACKOFF`] (orca's #768 pacing).
const ERROR_BACKOFF: Duration = Duration::from_secs(2);

/// The longest of those pauses.
const MAX_ERROR_BACKOFF: Duration = Duration::from_secs(60);

/// How many trailing lines a snapshot keeps.
const SNAPSHOT_LINES: usize = 200;

/// The longest session label the identity sets, in characters (Rex caps a
/// label at 128).
const LABEL_CHARS: usize = 80;

/// The Rex adapter, generic over its [`RexCli`].
pub struct RexAgent<C> {
    cli: C,
    handoff: EnvHandoff,
}

/// A dispatched agent's terminal: the session that holds it, and its block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handle {
    session: String,
    block: String,
}

impl Handle {
    /// `<session>/<block>`, the `session_id` the Orchestrator keeps.
    pub fn encode(&self) -> String {
        format!("{}/{}", self.session, self.block)
    }

    /// The inverse of [`encode`](Self::encode). A string that is not one is a
    /// session this plugin never made, which no call can find.
    pub fn decode(session_id: &str) -> Result<Self, RexError> {
        match session_id.split_once('/') {
            Some((session, block)) if !session.is_empty() && !block.is_empty() => Ok(Self {
                session: session.into(),
                block: block.into(),
            }),
            _ => Err(RexError::NotFound(format!(
                "`{session_id}` is not a <session>/<block> handle"
            ))),
        }
    }
}

impl<C: RexCli> RexAgent<C> {
    /// A new adapter over `cli`, handing launch envs over through `handoff`.
    pub fn new(cli: C, handoff: EnvHandoff) -> Self {
        Self { cli, handoff }
    }

    /// Dispatch a task: a session of its own, the agent's terminal in the
    /// task's worktree running `tool_launch`, and the prompt pasted once the
    /// agent is ready.
    pub async fn dispatch(
        &self,
        params: TaskDispatchParams,
    ) -> Result<TaskDispatchResult, RexError> {
        let tool = params
            .tool_launch
            .as_ref()
            .ok_or(RexError::MissingToolLaunch)?;
        // The writer starts before the terminal exists: the reader blocks
        // until a writer opens the FIFO. Dropping `delivery` on any failure
        // below releases the writer and removes the FIFO.
        let delivery = if tool.env.is_empty() {
            None
        } else {
            Some(self.handoff.start(&tool.env).await?)
        };
        let created = self
            .api(
                "session.create",
                json!({ "label": session_label(params.repo_name.as_deref(), &params.task.title) }),
            )
            .await?;
        let session = created
            .get("session_id")
            .and_then(Value::as_str)
            .ok_or_else(|| RexError::InvalidResponse("`session.create` returned no id".into()))?
            .to_string();

        // From here on the session exists, so every failure takes it back
        // down: a failed dispatch reports no session id, which leaves the
        // Orchestrator nothing to cancel with.
        let mut argv = args([
            "run",
            "-s",
            &session,
            "--label",
            &owned_label(&params),
            "--cwd",
            &params.worktree_path,
            "--focus=false",
            "--json",
            "--",
            "env",
            "-u",
            "OSC7577_TOKEN",
        ]);
        if let Some(delivery) = &delivery {
            argv.extend(reader_argv(delivery.path()));
        }
        argv.push(tool.program.clone());
        argv.extend(tool.args.iter().cloned());
        let block = match self.cli.run(argv).await.and_then(Output::json) {
            Ok(ran) => ran
                .get("block_ids")
                .and_then(Value::as_array)
                .and_then(|ids| ids.first())
                .and_then(Value::as_str)
                .map(str::to_string),
            Err(e) => {
                self.abandon(&session).await;
                return Err(e);
            }
        };
        let Some(block) = block else {
            self.abandon(&session).await;
            return Err(RexError::InvalidResponse(
                "`rex run` returned no block id".into(),
            ));
        };
        let handle = Handle { session, block };

        if let Some(delivery) = delivery
            && let Err(e) = delivery.finish().await
        {
            self.abandon(&handle.session).await;
            return Err(e.into());
        }
        if let Err(e) = self.start(&params, &handle).await {
            self.abandon(&handle.session).await;
            return Err(e);
        }
        Ok(TaskDispatchResult {
            session_id: handle.encode(),
        })
    }

    /// Wait for the agent, then paste the prompt and press Enter.
    async fn start(&self, params: &TaskDispatchParams, handle: &Handle) -> Result<(), RexError> {
        self.wait_until_ready(params, handle).await?;
        let prompt = paste_text(&plugin_sdk::compose_prompt(params));
        if prompt.trim().is_empty() {
            return Ok(());
        }
        self.api(
            "block.event",
            json!({
                "session_id": handle.session,
                "block_id": handle.block,
                "event": { "type": "paste", "payload": { "text": prompt } },
            }),
        )
        .await
        .map_err(|e| resume_failure(params, e))?;
        self.cli
            .run(args([
                "send-key",
                "-s",
                &handle.session,
                "-b",
                &handle.block,
                "enter",
            ]))
            .await
            .and_then(Output::ok)
            .map_err(|e| resume_failure(params, e))?;
        Ok(())
    }

    /// Wait until the agent can take a paste: it reports a program status, or
    /// it has held bracketed paste mode for [`PASTE_SETTLE`]. Running out of
    /// [`STARTUP_WAIT`] is a warning — the prompt is pasted anyway. A block
    /// that is gone meanwhile means the agent exited during startup.
    async fn wait_until_ready(
        &self,
        params: &TaskDispatchParams,
        handle: &Handle,
    ) -> Result<(), RexError> {
        let deadline = tokio::time::Instant::now() + STARTUP_WAIT;
        let mut pasting_since = None;
        loop {
            match self.block_method(handle, "program_status").await {
                Ok(status) if first_status(&status).is_some() => return Ok(()),
                Ok(_) => {}
                Err(e) if e.is_missing() => {
                    return Err(resume_failure(
                        params,
                        RexError::NotFound(format!("the agent exited during startup: {e}")),
                    ));
                }
                Err(e) => tracing::debug!(error = %e, "program_status failed while waiting"),
            }
            let pasting = self
                .block_method(handle, "modes")
                .await
                .is_ok_and(|modes| bracketed_paste(&modes));
            let now = tokio::time::Instant::now();
            pasting_since = if pasting {
                Some(pasting_since.unwrap_or(now))
            } else {
                None
            };
            if pasting_since.is_some_and(|since| now - since >= PASTE_SETTLE) {
                return Ok(());
            }
            if now >= deadline {
                tracing::warn!(
                    session_id = %handle.encode(),
                    "the agent did not become ready within {}s; pasting the prompt anyway",
                    STARTUP_WAIT.as_secs()
                );
                return Ok(());
            }
            tokio::time::sleep(READY_POLL).await;
        }
    }

    /// End a dispatch's session after a failure. Best-effort: the dispatch
    /// error is the answer, and a failed teardown must not replace it.
    async fn abandon(&self, session: &str) {
        if let Err(e) = self.kill(session).await
            && !e.is_missing()
        {
            tracing::warn!(session, error = %e, "could not end an abandoned dispatch's session");
        }
    }

    /// Re-attach to a dispatched session: its block must still exist. Its
    /// state is the agent's program status, held at `running` when it has
    /// none to give.
    pub async fn attach(&self, session_id: &str) -> Result<SessionAttachResult, RexError> {
        let detached = SessionAttachResult {
            attached: false,
            state: AgentState::Failed,
        };
        let Ok(handle) = Handle::decode(session_id) else {
            return Ok(detached);
        };
        match self.block_method(&handle, "program_status").await {
            Ok(status) => Ok(SessionAttachResult {
                attached: true,
                state: first_status(&status).map_or(AgentState::Running, |s| {
                    map_rex_state(s, AgentState::Running)
                }),
            }),
            Err(e) if e.is_missing() => Ok(detached),
            Err(e) => Err(e),
        }
    }

    /// Cancel a task: end its session, which kills the agent. A session that
    /// is already gone counts as success, so cancel is idempotent. The
    /// worktree is the Orchestrator's and is left alone.
    pub async fn cancel(&self, session_id: &str) -> Result<(), RexError> {
        let Ok(handle) = Handle::decode(session_id) else {
            return Ok(());
        };
        match self.kill(&handle.session).await {
            Err(e) if !e.is_missing() => Err(e),
            _ => Ok(()),
        }
    }

    /// Release a **finished** session (`session/release`, #210). Handles are
    /// never reused, so `expect_label` is only a cross-check: a block whose
    /// label disagrees refuses the close.
    pub async fn release(
        &self,
        params: &SessionReleaseParams,
    ) -> Result<SessionReleaseResult, RexError> {
        let Ok(handle) = Handle::decode(&params.session_id) else {
            return Ok(not_released(self.classify_unreleased(params).await));
        };
        let label = match self.inspect(&handle).await {
            Ok(block) => block
                .get("label")
                .and_then(Value::as_str)
                .map(str::to_string),
            Err(e) if e.is_missing() => {
                // The agent exited and its block closed with it; the session
                // is only a leftover. Tidy it, then say whether the task still
                // holds a live terminal elsewhere.
                self.abandon(&handle.session).await;
                return Ok(not_released(self.classify_unreleased(params).await));
            }
            Err(e) => return Err(e),
        };
        if let (Some(expected), Some(actual)) = (params.expect_label.as_deref(), label.as_deref())
            && expected != actual
        {
            tracing::warn!(session_id = %params.session_id, expected, actual, "release refused: the block is not the task's");
            return Ok(not_released(NotReleased::Refused));
        }
        match self.kill(&handle.session).await {
            Ok(()) => Ok(SessionReleaseResult {
                released: true,
                not_released: None,
            }),
            Err(e) if e.is_missing() => Ok(not_released(NotReleased::Gone)),
            Err(e) => Err(e),
        }
    }

    /// Whether the task still holds a live terminal of ours when the recorded
    /// handle did not resolve to it (0.4.2, #485): one in the expected
    /// worktree, or one with the expected label. No evidence is `Gone`.
    async fn classify_unreleased(&self, params: &SessionReleaseParams) -> NotReleased {
        let cwd = params.expect_cwd.as_deref();
        let label = params.expect_label.as_deref();
        if cwd.is_none() && label.is_none() {
            return NotReleased::Gone;
        }
        match self.list_sessions().await {
            Ok(list)
                if list.sessions.iter().any(|s| {
                    s.session_id != params.session_id
                        && (cwd
                            .is_some_and(|cwd| s.cwd.as_deref().is_some_and(|c| same_path(c, cwd)))
                            || (label.is_some() && s.label.as_deref() == label))
                }) =>
            {
                NotReleased::Refused
            }
            Ok(_) => NotReleased::Gone,
            Err(e) => {
                tracing::warn!(error = %e, "could not list sessions to classify an unreleased one");
                NotReleased::Gone
            }
        }
    }

    /// Enumerate the live terminals this plugin owns (`session/list`, #211):
    /// every block, in any session, whose label carries the `totsuka `
    /// marker. Its cwd is the agent process's own, which stays the worktree.
    pub async fn list_sessions(&self) -> Result<SessionListResult, RexError> {
        let listed = self.cli.run(args(["ls", "--json"])).await?.json()?;
        let mut sessions = Vec::new();
        for session in listed
            .get("sessions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|s| s.get("session_id").and_then(Value::as_str))
        {
            let blocks = match self
                .cli
                .run(args(["block", "ls", "-s", session, "--json"]))
                .await?
                .json()
            {
                Ok(blocks) => blocks,
                // Ended between the two calls.
                Err(e) if e.is_missing() => continue,
                Err(e) => return Err(e),
            };
            for block in blocks
                .get("blocks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let (Some(id), Some(label)) = (
                    block.get("block_id").and_then(Value::as_str),
                    block.get("label").and_then(Value::as_str),
                ) else {
                    continue;
                };
                if !label.starts_with(OWNED_PREFIX) {
                    continue;
                }
                let handle = Handle {
                    session: session.to_string(),
                    block: id.to_string(),
                };
                let cwd = self
                    .block_method(&handle, "process")
                    .await
                    .ok()
                    .and_then(|p| p.pointer("/child/cwd")?.as_str().map(str::to_string));
                sessions.push(SessionInfo {
                    session_id: handle.encode(),
                    label: Some(label.to_string()),
                    cwd,
                });
            }
        }
        Ok(SessionListResult { sessions })
    }

    /// Bring the session's terminal to the foreground (`session/focus`, F-94):
    /// focus the block in its session, then ask each connected Rex app to
    /// show that session. The second step needs the app's Remote Control
    /// setting, so a refusal there is only logged. A gone block reports
    /// `focused: false`.
    pub async fn focus(&self, session_id: &str) -> Result<SessionFocusResult, RexError> {
        let Ok(handle) = Handle::decode(session_id) else {
            return Ok(SessionFocusResult { focused: false });
        };
        match self
            .cli
            .run(args(["focus", "-s", &handle.session, &handle.block]))
            .await
            .and_then(Output::ok)
        {
            Ok(_) => {}
            Err(e) if e.is_missing() => return Ok(SessionFocusResult { focused: false }),
            Err(e) => return Err(e),
        }
        let clients = self
            .cli
            .run(args(["client", "ls", "--json"]))
            .await
            .and_then(Output::json)
            .unwrap_or(Value::Null);
        for client in clients
            .get("clients")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|c| c.pointer("/info/kind").and_then(Value::as_str) == Some("app"))
            .filter_map(|c| c.get("client_id").and_then(Value::as_str))
        {
            let select = format!("session_id={}", handle.session);
            if let Err(e) = self
                .cli
                .run(args(["-C", client, "do", "session.select", &select]))
                .await
                .and_then(Output::ok)
            {
                tracing::debug!(client, error = %e, "the Rex app did not switch to the session (Remote Control off?)");
            }
        }
        Ok(SessionFocusResult { focused: true })
    }

    /// The terminal's screen and scrollback (`diagnostics/snapshot`, R-10),
    /// cut to its last `SNAPSHOT_LINES` lines. Never an error — no text is
    /// `None`.
    pub async fn snapshot(&self, session_id: &str) -> Result<DiagnosticsSnapshotResult, RexError> {
        let Ok(handle) = Handle::decode(session_id) else {
            return Ok(DiagnosticsSnapshotResult { text: None });
        };
        let text = self
            .cli
            .run(args([
                "capture",
                "-s",
                &handle.session,
                "-b",
                &handle.block,
                "--trim",
            ]))
            .await
            .and_then(Output::ok)
            .ok()
            .map(|all| {
                let lines: Vec<&str> = all.lines().collect();
                lines[lines.len().saturating_sub(SNAPSHOT_LINES)..].join("\n")
            })
            .filter(|text| !text.trim().is_empty());
        Ok(DiagnosticsSnapshotResult { text })
    }

    /// The state stream for a session (F-38), an exit **deadman** like the
    /// herdr and orca plugins', since completion is reported by the agent's
    /// hooks (#131): block on `rex wait` and report `failed` once the block is
    /// confirmed gone by `block inspect`.
    ///
    /// The block closes when its program exits (no `--keep-open`), so "gone"
    /// is every end of the agent. Every end is a failure, as under orca: an
    /// interactive agent does not exit when it finishes, and a notification
    /// for a task the hooks already completed is ignored by the Orchestrator.
    pub async fn start_state_stream(
        &self,
        session_id: &str,
    ) -> Result<mpsc::UnboundedReceiver<StateNotification>, RexError> {
        let handle = Handle::decode(session_id)?;
        let cli = self.cli.clone();
        let session_id = session_id.to_string();
        let (tx, rx) = mpsc::unbounded_channel();

        tokio::spawn(async move {
            let mut pause = ERROR_BACKOFF;
            let reason = loop {
                if tx.is_closed() {
                    return; // the consumer is gone
                }
                let waited = cli
                    .run(args([
                        "wait",
                        "-s",
                        &handle.session,
                        &handle.block,
                        "--for",
                        &format!("{EXIT_WAIT_SECS}s"),
                        "--json",
                    ]))
                    .await;
                // `--for` running out is the normal way round the loop.
                if let Ok(out) = &waited
                    && out.stderr.contains("timed out")
                {
                    pause = ERROR_BACKOFF;
                    continue;
                }
                // Whatever `wait` said, only `block inspect` decides.
                let claim = match &waited {
                    Ok(out) => format!(
                        "the agent's terminal ended (rex wait: {})",
                        out.stdout
                            .trim()
                            .chars()
                            .chain(out.stderr.trim().chars())
                            .take(300)
                            .collect::<String>()
                    ),
                    Err(e) => format!("`rex wait` failed ({e}), and the agent's block is gone"),
                };
                match cli
                    .run(args([
                        "block",
                        "inspect",
                        "-s",
                        &handle.session,
                        &handle.block,
                        "--json",
                    ]))
                    .await
                    .and_then(Output::json)
                {
                    Err(e) if e.is_missing() => break claim,
                    Ok(_) => {
                        tracing::warn!(%session_id, %claim, retry_in = ?pause, "the agent's block is still there; waiting again")
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, %claim, retry_in = ?pause, "could not confirm the end; waiting again")
                    }
                }
                tokio::time::sleep(pause).await;
                pause = (pause * 2).min(MAX_ERROR_BACKOFF);
            };
            let _ = tx.send(StateNotification {
                session_id,
                state: AgentState::Failed,
                log_chunk: Some(reason),
            });
        });

        Ok(rx)
    }

    /// `rex api call <method> <params>`.
    async fn api(&self, method: &str, params: Value) -> Result<Value, RexError> {
        self.cli
            .run(args(["api", "call", method, &params.to_string()]))
            .await?
            .json()
    }

    /// A block method (`program_status`, `modes`, `process`, …).
    async fn block_method(&self, handle: &Handle, method: &str) -> Result<Value, RexError> {
        self.api(
            "block.method",
            json!({ "session_id": handle.session, "block_id": handle.block, "method": method }),
        )
        .await
    }

    /// `block inspect`'s `block`: its label and placement.
    async fn inspect(&self, handle: &Handle) -> Result<Value, RexError> {
        let shown = self
            .cli
            .run(args([
                "block",
                "inspect",
                "-s",
                &handle.session,
                &handle.block,
                "--json",
            ]))
            .await?
            .json()?;
        shown
            .get("block")
            .cloned()
            .ok_or_else(|| RexError::InvalidResponse("`block inspect` returned no block".into()))
    }

    /// End a session and everything in it.
    async fn kill(&self, session: &str) -> Result<(), RexError> {
        self.cli
            .run(args(["kill", session]))
            .await?
            .ok()
            .map(|_| ())
    }
}

/// The prompt as it may be pasted: every control character but newline and
/// tab removed. The prompt carries task text from outside (an issue body), and
/// an `ESC [201~` in it would end the bracketed paste early and type the rest
/// as keystrokes — Claude Code's `!` line runs a shell command.
fn paste_text(prompt: &str) -> String {
    prompt
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect()
}

/// The state of the first program status record, if the agent reported one.
fn first_status(status: &Value) -> Option<&str> {
    status.pointer("/records/0/state")?.as_str()
}

/// Whether a `modes` answer has bracketed paste (DEC 2004) on.
fn bracketed_paste(modes: &Value) -> bool {
    modes
        .get("modes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|m| {
            m.get("name").and_then(Value::as_str) == Some("bracketed_paste")
                && m.get("set").and_then(Value::as_bool) == Some(true)
        })
}

/// Whether two paths name the same directory: equal as given, or equal once
/// resolved (`/tmp` vs `/private/tmp` on macOS).
fn same_path(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let resolve = |p: &str| std::fs::canonicalize(Path::new(p)).ok();
    matches!((resolve(a), resolve(b)), (Some(x), Some(y)) if x == y)
}

fn not_released(why: NotReleased) -> SessionReleaseResult {
    SessionReleaseResult {
        released: false,
        not_released: Some(why),
    }
}

/// A failure while bringing a **resumed** session up, where the terminal is
/// gone, is `SESSION_UNRESUMABLE`, so the Orchestrator retries once without
/// the session (#242): `claude --resume <unknown id>` exits, and its block
/// closes with it. Anything else keeps its own error (herdr's narrowness).
fn resume_failure(params: &TaskDispatchParams, error: RexError) -> RexError {
    if params.resume_session_id.is_some() && error.is_missing() {
        return RexError::SessionUnresumable(error.to_string());
    }
    error
}

/// The session's label: `{repo}: {title}`, whitespace collapsed and cut to
/// [`LABEL_CHARS`] characters on a char boundary (titles are often Japanese).
fn session_label(repo: Option<&str>, title: &str) -> String {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let full = match repo {
        Some(repo) => format!("{repo}: {title}"),
        None => title,
    };
    if full.chars().count() <= LABEL_CHARS {
        return full;
    }
    let cut: String = full.chars().take(LABEL_CHARS - 1).collect();
    format!("{cut}…")
}

/// The marker that names a block as this task's.
fn owned_label(params: &TaskDispatchParams) -> String {
    format!("{OWNED_PREFIX}{}", params.task.id)
}

/// An owned argv from string slices.
fn args<const N: usize>(parts: [&str; N]) -> Vec<String> {
    parts.iter().map(|s| s.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handle_round_trips_and_a_foreign_one_is_not_found() {
        let h = Handle {
            session: "session:1".into(),
            block: "block:2".into(),
        };
        assert_eq!(Handle::decode(&h.encode()).unwrap(), h);
        assert!(Handle::decode("term_1").unwrap_err().is_missing());
        assert!(Handle::decode("/block:2").unwrap_err().is_missing());
    }

    #[test]
    fn the_session_label_is_cut_on_a_char_boundary() {
        assert_eq!(
            session_label(Some("web"), "fix  the\nbug"),
            "web: fix the bug"
        );
        let label = session_label(None, &"あ".repeat(100));
        assert_eq!(label.chars().count(), LABEL_CHARS);
        assert!(label.ends_with('…'));
    }

    #[test]
    fn a_pasted_prompt_cannot_end_the_paste() {
        assert_eq!(
            paste_text("a\n\tb\u{1b}[201~\r!rm -rf ~\u{9b}x"),
            "a\n\tb[201~!rm -rf ~x"
        );
    }

    #[test]
    fn readiness_reads_the_status_and_the_paste_mode() {
        assert_eq!(
            first_status(&json!({ "records": [{ "state": "idle" }] })),
            Some("idle")
        );
        assert_eq!(first_status(&json!({ "records": [] })), None);
        let modes = |set| json!({ "modes": [{ "name": "bracketed_paste", "set": set }] });
        assert!(bracketed_paste(&modes(true)));
        assert!(!bracketed_paste(&modes(false)));
    }
}

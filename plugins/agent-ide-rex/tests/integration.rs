//! End-to-end plugin flow over a **fake rex CLI** (answers keyed by
//! subcommand, in the shapes measured on Rex 1.0.1): initialize →
//! task/dispatch → the exit deadman, and the pane-control surface — attach,
//! cancel, release, list, focus, snapshot — plus config/validate.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tokio::sync::mpsc;

use agent_ide_rex::cli::{Output, RexCli};
use agent_ide_rex::config::RexConfig;
use agent_ide_rex::error::RexError;
use agent_ide_rex::server::{CliFactory, Server};
use plugin_protocol::jsonrpc::error_code;
use plugin_sdk::{AgentIdeServer, LineHandler, Writer};

const SESSION: &str = "session:s1";
const BLOCK: &str = "block:b1";
const HANDLE: &str = "session:s1/block:b1";
const WORKTREE: &str = "/wt/agent-1";

/// A fake rex CLI. Each key holds a queue of answers; the last one repeats
/// once the queue drains. An unscripted key answers `{}` with status 0.
#[derive(Clone, Default)]
struct FakeCli {
    scripts: Arc<Mutex<HashMap<String, Vec<Output>>>>,
    calls: Arc<Mutex<Vec<Vec<String>>>>,
    /// What the "terminal" of each `rex run` read from its env FIFO.
    handoffs: Arc<Mutex<Vec<String>>>,
}

fn ok(v: Value) -> Output {
    Output {
        code: 0,
        stdout: v.to_string(),
        stderr: String::new(),
    }
}

fn missing() -> Output {
    Output {
        code: 3,
        stdout: String::new(),
        stderr: "Error: block target not found".into(),
    }
}

/// Key an invocation: `api call <method>`, `block <verb>`, `client <verb>`,
/// `do` for a client action, else the subcommand.
fn cli_key(a: &[String]) -> String {
    let at = |i: usize| a.get(i).map(String::as_str).unwrap_or_default();
    match at(0) {
        "api" => format!("api {}", at(2)),
        "--autostart=false" => format!("api {}", at(3)),
        "block" | "client" => format!("{} {}", at(0), at(1)),
        "-C" => "do".into(),
        other => other.into(),
    }
}

impl FakeCli {
    fn on(&self, key: &str, answers: Vec<Output>) {
        self.scripts.lock().unwrap().insert(key.into(), answers);
    }

    fn calls_to(&self, key: &str) -> Vec<Vec<String>> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| cli_key(c) == key)
            .cloned()
            .collect()
    }

    /// Stand in for the terminal: read the env FIFO that follows the reader
    /// script (`sh -c <script> sh <fifo>`), on a thread, as `sh` would.
    fn read_env_fifo(&self, args: &[String]) {
        let Some(at) = args.iter().position(|a| a == "-c") else {
            return;
        };
        let Some(fifo) = args.get(at + 3).cloned() else {
            return;
        };
        let handoffs = self.handoffs.clone();
        std::thread::spawn(move || {
            if let Ok(content) = std::fs::read_to_string(&fifo) {
                let _ = std::fs::remove_file(&fifo);
                handoffs.lock().unwrap().push(content);
            }
        });
    }
}

impl RexCli for FakeCli {
    fn run(&self, args: Vec<String>) -> impl Future<Output = Result<Output, RexError>> + Send {
        let key = cli_key(&args);
        let out = {
            let mut scripts = self.scripts.lock().unwrap();
            match scripts.get_mut(&key) {
                Some(queue) if queue.len() > 1 => queue.remove(0),
                Some(queue) => queue.first().cloned().unwrap_or_else(|| ok(json!({}))),
                None => ok(json!({})),
            }
        };
        if key == "run" && out.code == 0 {
            self.read_env_fifo(&args);
        }
        self.calls.lock().unwrap().push(args);
        async move { Ok(out) }
    }
}

struct FakeFactory {
    cli: FakeCli,
}

impl CliFactory for FakeFactory {
    type Cli = FakeCli;
    fn build(&self, _config: &RexConfig) -> FakeCli {
        self.cli.clone()
    }
}

struct Driver {
    server: AgentIdeServer<Server<FakeFactory>>,
    replies: mpsc::UnboundedSender<String>,
    out: mpsc::UnboundedReceiver<String>,
    next_id: i64,
}

impl Driver {
    fn new(cli: FakeCli) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "totsuka-rex-it-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let (tx, rx) = mpsc::unbounded_channel();
        Self {
            server: AgentIdeServer::new(
                Server::new(FakeFactory { cli })
                    .with_handoff(dir, std::time::Duration::from_secs(10)),
                Writer::from_channel(tx.clone()),
            ),
            replies: tx,
            out: rx,
            next_id: 0,
        }
    }

    async fn call(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        let line = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        let reply = self.server.handle_line(&line.to_string()).await;
        if let Some(line) = reply.line {
            self.replies.send(line).unwrap();
        }
        let resp = self.recv().await;
        assert_eq!(resp["id"], id, "response id must match request");
        resp
    }

    async fn recv(&mut self) -> Value {
        let line = tokio::time::timeout(std::time::Duration::from_secs(30), self.out.recv())
            .await
            .expect("timed out waiting for plugin output")
            .expect("a line");
        serde_json::from_str(&line).expect("valid JSON line")
    }

    async fn init(&mut self) -> Value {
        self.call(
            "initialize",
            json!({ "protocol_version": "0.7.0", "config": {} }),
        )
        .await
    }
}

fn dispatch_params(resume: Option<&str>) -> Value {
    let mut p = json!({
        "task": { "id": "T-1", "source": "github", "title": "Do  it", "body": "line one\nline two" },
        "worktree_path": WORKTREE,
        "mode": "implement",
        "repo_name": "web",
        "tool_launch": {
            "program": "claude",
            "args": ["--settings", "/cfg/hooks settings.json"],
            "env": { "TOTSUKA_JOB_ID": "3.1" }
        }
    });
    if let Some(sid) = resume {
        p["resume_session_id"] = json!(sid);
    }
    p
}

/// A `rex` that creates the session and block, and an agent that reports
/// `idle` at once.
fn launching() -> FakeCli {
    let cli = FakeCli::default();
    cli.on(
        "api session.create",
        vec![ok(json!({ "session_id": SESSION }))],
    );
    cli.on(
        "run",
        vec![ok(
            json!({ "window_id": "window:w1", "block_ids": [BLOCK] }),
        )],
    );
    cli.on(
        "api block.method",
        vec![ok(json!({ "records": [{ "state": "idle" }] }))],
    );
    cli
}

fn api_params(call: &[String]) -> Value {
    serde_json::from_str(call.last().unwrap()).unwrap()
}

#[tokio::test]
async fn initialize_declares_the_herdr_capability_set_and_so_does_the_manifest() {
    let mut d = Driver::new(FakeCli::default());
    let init = d.init().await;
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.toml"))
        .expect("plugin.toml");
    for declared in [
        "pane_control",
        "state_stream",
        "hook_completion",
        "diagnostics_snapshot",
    ] {
        assert_eq!(init["result"]["capabilities"][declared], true, "{init}");
        assert!(
            manifest.contains(&format!("{declared} = true")),
            "plugin.toml lacks {declared}"
        );
    }
}

#[tokio::test]
async fn dispatch_runs_tool_launch_in_a_session_of_its_own_and_pastes_the_prompt() {
    let cli = launching();
    let mut d = Driver::new(cli.clone());
    d.init().await;
    let disp = d.call("task/dispatch", dispatch_params(None)).await;
    assert_eq!(disp["result"]["session_id"], HANDLE, "{disp}");

    let create = api_params(&cli.calls_to("api session.create")[0]);
    assert_eq!(create["label"], "web: Do it");

    let run = &cli.calls_to("run")[0];
    let value = |flag: &str| run[run.iter().position(|a| a == flag).unwrap() + 1].as_str();
    assert_eq!(value("-s"), SESSION);
    assert_eq!(value("--label"), "totsuka T-1", "the ownership marker");
    assert_eq!(value("--cwd"), WORKTREE);
    let argv = &run[run.iter().position(|a| a == "--").unwrap() + 1..];
    assert_eq!(
        argv[..3],
        ["env", "-u", "OSC7577_TOKEN"],
        "nothing in the terminal may report itself for Rex's own resume"
    );
    assert_eq!(
        argv[3..6],
        ["sh", "-c", plugin_sdk::env_handoff::READ_ENV_SCRIPT]
    );
    assert!(
        argv.ends_with(&[
            "claude".to_string(),
            "--settings".into(),
            "/cfg/hooks settings.json".into()
        ]),
        "{argv:?}"
    );
    // The env goes through the FIFO, never on the command line (#744).
    assert!(!run.iter().any(|a| a.contains("TOTSUKA_JOB_ID")), "{run:?}");
    assert_eq!(
        cli.handoffs.lock().unwrap().clone(),
        vec!["export TOTSUKA_JOB_ID='3.1'\n"]
    );

    let paste = api_params(&cli.calls_to("api block.event")[0]);
    assert_eq!(paste["block_id"], BLOCK);
    assert_eq!(paste["event"]["type"], "paste");
    assert_eq!(paste["event"]["payload"]["text"], "line one\nline two");
    assert_eq!(
        cli.calls_to("send-key")[0],
        ["send-key", "-s", SESSION, "-b", BLOCK, "enter"]
    );
    assert!(cli.calls_to("kill").is_empty());
}

/// A tool that reports no program status is prompted once it has held
/// bracketed paste mode for a moment.
#[tokio::test(start_paused = true)]
async fn a_tool_without_program_status_is_prompted_once_it_takes_pastes() {
    let cli = launching();
    cli.on(
        "api block.method",
        vec![ok(json!({
            "records": [],
            "modes": [{ "name": "bracketed_paste", "set": true }]
        }))],
    );
    let mut d = Driver::new(cli.clone());
    d.init().await;
    let disp = d.call("task/dispatch", dispatch_params(None)).await;
    assert_eq!(disp["result"]["session_id"], HANDLE, "{disp}");
    assert_eq!(cli.calls_to("api block.event").len(), 1);
}

#[tokio::test]
async fn a_failed_run_ends_the_session_it_made() {
    let cli = launching();
    cli.on(
        "run",
        vec![Output {
            code: 1,
            stdout: String::new(),
            stderr: "Error: no such directory".into(),
        }],
    );
    let mut d = Driver::new(cli.clone());
    d.init().await;
    let disp = d.call("task/dispatch", dispatch_params(None)).await;
    assert!(
        disp["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no such directory"),
        "{disp}"
    );
    assert_eq!(
        cli.calls_to("kill"),
        vec![vec!["kill".to_string(), SESSION.into()]]
    );
}

/// `claude --resume <unknown id>` exits at once and its block closes with it.
#[tokio::test]
async fn a_resume_that_kills_the_agent_is_unresumable_and_cleaned_up() {
    let cli = launching();
    cli.on("api block.method", vec![missing()]);
    let mut d = Driver::new(cli.clone());
    d.init().await;
    let disp = d.call("task/dispatch", dispatch_params(Some("sid"))).await;
    assert_eq!(
        disp["error"]["code"],
        error_code::SESSION_UNRESUMABLE,
        "{disp}"
    );
    assert_eq!(cli.calls_to("kill").len(), 1);

    // Not resuming, the same death keeps its own error.
    let disp = d.call("task/dispatch", dispatch_params(None)).await;
    assert_eq!(disp["error"]["code"], error_code::INTERNAL_ERROR, "{disp}");
}

#[tokio::test]
async fn list_reports_only_blocks_with_the_marker() {
    let cli = FakeCli::default();
    cli.on(
        "ls",
        vec![ok(json!({ "sessions": [
            { "session_id": SESSION, "label": "web: Do it" },
            { "session_id": "session:mine", "label": "rolling-willow" },
        ]}))],
    );
    cli.on(
        "block ls",
        vec![
            ok(json!({ "blocks": [{ "block_id": BLOCK, "label": "totsuka T-1" }] })),
            ok(json!({ "blocks": [{ "block_id": "block:x", "label": "shell" }] })),
        ],
    );
    cli.on(
        "api block.method",
        vec![ok(json!({ "child": { "cwd": WORKTREE } }))],
    );
    let mut d = Driver::new(cli);
    d.init().await;
    let list = d.call("session/list", json!({})).await;
    assert_eq!(
        list["result"]["sessions"],
        json!([{ "session_id": HANDLE, "label": "totsuka T-1", "cwd": WORKTREE }]),
        "{list}"
    );
}

#[tokio::test]
async fn release_ends_a_live_session_and_tidies_a_dead_one() {
    let cli = FakeCli::default();
    cli.on(
        "block inspect",
        vec![
            ok(json!({ "block": { "block_id": BLOCK, "label": "totsuka T-1" } })),
            missing(),
        ],
    );
    cli.on("ls", vec![ok(json!({ "sessions": [] }))]);
    let mut d = Driver::new(cli.clone());
    d.init().await;
    let live = d
        .call(
            "session/release",
            json!({ "session_id": HANDLE, "expect_cwd": WORKTREE }),
        )
        .await;
    assert_eq!(live["result"]["released"], true, "{live}");
    let dead = d
        .call(
            "session/release",
            json!({ "session_id": HANDLE, "expect_cwd": WORKTREE }),
        )
        .await;
    assert_eq!(dead["result"]["released"], false, "{dead}");
    assert_eq!(dead["result"]["not_released"], "gone", "{dead}");
    // Both end the session: the live one to release it, the dead one's
    // leftover (an empty session) to tidy it.
    assert_eq!(cli.calls_to("kill").len(), 2);
}

/// The recorded handle is gone, but the task holds a live terminal in the
/// same worktree under another dispatch: the worktree must not be removed.
#[tokio::test]
async fn release_is_refused_while_another_session_runs_in_the_worktree() {
    let cli = FakeCli::default();
    cli.on("block inspect", vec![missing()]);
    cli.on(
        "ls",
        vec![ok(
            json!({ "sessions": [{ "session_id": "session:s2", "label": "x" }] }),
        )],
    );
    cli.on(
        "block ls",
        vec![ok(
            json!({ "blocks": [{ "block_id": "block:b2", "label": "totsuka T-1" }] }),
        )],
    );
    cli.on(
        "api block.method",
        vec![ok(json!({ "child": { "cwd": WORKTREE } }))],
    );
    let mut d = Driver::new(cli);
    d.init().await;
    let r = d
        .call(
            "session/release",
            json!({ "session_id": HANDLE, "expect_cwd": WORKTREE }),
        )
        .await;
    assert_eq!(r["result"]["not_released"], "refused", "{r}");
}

#[tokio::test]
async fn release_refuses_a_block_with_another_label() {
    let cli = FakeCli::default();
    cli.on(
        "block inspect",
        vec![ok(
            json!({ "block": { "block_id": BLOCK, "label": "totsuka T-9" } }),
        )],
    );
    let mut d = Driver::new(cli.clone());
    d.init().await;
    let r = d
        .call(
            "session/release",
            json!({ "session_id": HANDLE, "expect_label": "totsuka T-1" }),
        )
        .await;
    assert_eq!(r["result"]["not_released"], "refused", "{r}");
    assert!(cli.calls_to("kill").is_empty());
}

#[tokio::test]
async fn cancel_is_idempotent_and_attach_reads_the_program_status() {
    let cli = FakeCli::default();
    cli.on("kill", vec![missing()]);
    cli.on(
        "api block.method",
        vec![
            ok(json!({ "records": [{ "state": "blocked" }] })),
            missing(),
        ],
    );
    let mut d = Driver::new(cli);
    d.init().await;
    let cancel = d.call("task/cancel", json!({ "session_id": HANDLE })).await;
    assert!(cancel["error"].is_null(), "{cancel}");
    let live = d
        .call("session/attach", json!({ "session_id": HANDLE }))
        .await;
    assert_eq!(
        live["result"],
        json!({ "attached": true, "state": "waiting_input" })
    );
    let gone = d
        .call("session/attach", json!({ "session_id": HANDLE }))
        .await;
    assert_eq!(gone["result"]["attached"], false);
}

#[tokio::test]
async fn focus_selects_the_session_in_each_rex_app() {
    let cli = FakeCli::default();
    cli.on(
        "client ls",
        vec![ok(json!({ "clients": [
            { "client_id": "client:app", "info": { "kind": "app" } },
            { "client_id": "client:cli", "info": { "kind": "cli" } },
        ]}))],
    );
    cli.on("focus", vec![ok(json!({})), missing()]);
    let mut d = Driver::new(cli.clone());
    d.init().await;
    let f = d
        .call("session/focus", json!({ "session_id": HANDLE }))
        .await;
    assert_eq!(f["result"]["focused"], true, "{f}");
    assert_eq!(
        cli.calls_to("do"),
        vec![vec![
            "-C".to_string(),
            "client:app".into(),
            "do".into(),
            "session.select".into(),
            format!("session_id={SESSION}"),
        ]]
    );
    let gone = d
        .call("session/focus", json!({ "session_id": HANDLE }))
        .await;
    assert_eq!(gone["result"]["focused"], false);
}

#[tokio::test]
async fn snapshot_keeps_the_tail_of_the_capture() {
    let cli = FakeCli::default();
    let screen: String = (1..=300).map(|n| format!("line {n}\n")).collect();
    cli.on(
        "capture",
        vec![Output {
            code: 0,
            stdout: screen,
            stderr: String::new(),
        }],
    );
    let mut d = Driver::new(cli);
    d.init().await;
    let s = d
        .call("diagnostics/snapshot", json!({ "session_id": HANDLE }))
        .await;
    let text = s["result"]["text"].as_str().unwrap();
    assert!(
        text.starts_with("line 101\n") && text.ends_with("line 300"),
        "{text}"
    );
}

/// `wait` running out (`--for`) is the normal loop; a claim of the end that
/// `block inspect` does not bear out waits again; only a gone block fails.
/// `start_paused` because the re-wait is paced.
#[tokio::test(start_paused = true)]
async fn the_deadman_fails_the_session_only_once_its_block_is_gone() {
    let cli = FakeCli::default();
    cli.on(
        "wait",
        vec![
            Output {
                code: 1,
                stdout: String::new(),
                stderr: "Error: wait timed out after 600s".into(),
            },
            ok(json!({ "exit_code": 0 })),
            Output {
                code: 7,
                stdout: json!({ "exit_code": 7, "error": "exit status 7" }).to_string(),
                stderr: String::new(),
            },
        ],
    );
    cli.on(
        "block inspect",
        vec![ok(json!({ "block": { "block_id": BLOCK } })), missing()],
    );
    let mut d = Driver::new(cli.clone());
    d.init().await;
    let ack = d
        .call("state/subscribe", json!({ "session_id": HANDLE }))
        .await;
    assert!(ack["error"].is_null(), "{ack}");
    let note = d.recv().await;
    assert_eq!(note["method"], "state/notification");
    assert_eq!(note["params"]["state"], "failed");
    assert!(
        note["params"]["log_chunk"]
            .as_str()
            .unwrap()
            .contains("exit status 7"),
        "{note}"
    );
    assert_eq!(cli.calls_to("wait").len(), 3);
    assert_eq!(cli.calls_to("block inspect").len(), 2);
}

#[tokio::test]
async fn config_validate_reports_an_unreachable_server_without_starting_one() {
    let cli = FakeCli::default();
    cli.on(
        "api server.version",
        vec![
            ok(json!({ "rex_version": "1.0.1" })),
            Output {
                code: 4,
                stdout: String::new(),
                stderr: "Error: server unreachable".into(),
            },
        ],
    );
    let mut d = Driver::new(cli.clone());
    let up = d.call("config/validate", json!({ "config": {} })).await;
    assert_eq!(up["result"]["valid"], true, "{up}");
    let down = d.call("config/validate", json!({ "config": {} })).await;
    assert_eq!(down["result"]["valid"], false);
    assert!(
        down["result"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("not reachable"),
        "{down}"
    );
    assert_eq!(
        cli.calls_to("api server.version")[0][0],
        "--autostart=false"
    );
    let typo = d
        .call("config/validate", json!({ "config": { "rexbin": "x" } }))
        .await;
    assert!(
        typo["result"]["errors"][0]
            .as_str()
            .unwrap()
            .contains("rexbin"),
        "{typo}"
    );
}

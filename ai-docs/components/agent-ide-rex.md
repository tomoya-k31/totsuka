---
type: Component
title: agent-ide-rex プラグイン
description: Rex（端末マルチプレクサ）を Agent IDE として接続する公式 agent_ide プラグイン。herdr / orca と同じ契約（tool_launch をそのまま起動・hook で完了報告・exit の deadman・pane_control・diagnostics_snapshot）を rex CLI で実現する。タスクごとに Rex セッションを作り、エージェントの端末をその中に argv のまま開く。
resource: https://github.com/tomoya-k31/totsuka/tree/main/plugins/agent-ide-rex
tags: [rust, crate, plugin, agent-ide, rex, cli, terminal, hooks]
generated: { by: claude-code/opus-5.5, at: 2026-12-19T07:00:00+09:00 }
stale_after: 2027-06-19
status: stable
owner: tomoya-k31
---

# 責務

Rex を totsuka の Agent IDE として接続する公式プラグイン。[plugin-protocol](/components/plugin-protocol.md) を実装する単体バイナリ（`rex`）で、**Orchestrator から見た契約は [agent-ide-herdr](/components/agent-ide-herdr.md) / [agent-ide-orca](/components/agent-ide-orca.md) と同じ**。設計の根拠は [ADR-0122](/decisions/adr-0122-rex-agent-ide.md)、Rex 側の事実は [Rex CLI 制御サーフェス](/references/rex-cli-control.md)。

前提は Rex のサーバーが動いていること（Rex アプリを起動しておく）だけ。`rex` は PATH に無くてよい（Mac アプリ内のものへ自動で回る）。

# モジュール構成

| モジュール | 内容 |
|---|---|
| `cli` | `RexCli` trait（`run(args) → Output { code, stdout, stderr }`）＋ `ProcessCli`。`Output::ok` / `json` が終了コードを読む: 0 成功・**3 は `NotFound`**（セッション/ブロックが無い）・**4 は `Unreachable`**・他は `Failed`。`rex wait` だけは子の終了コードで終わるので、呼び出し側が `Output` をそのまま読む。1 回の呼び出しは `request_timeout_secs` で打ち切り、`rex wait --for <n>s` には n＋10 秒を与える。`rex_bin` が既定の `rex` で PATH に無ければ `MAC_APP_REX` を使う |
| `error` | `RexError`。`is_missing()` は `NotFound`。`MissingToolLaunch`・`EnvHandoff`（plugin-sdk の `HandoffError` から）・`SessionUnresumable` |
| `config` | `[rex]` = `rex_bin`（既定 `rex`）/ `request_timeout_secs`（既定 30）。`deny_unknown_fields` |
| `state` | Rex の program status（OSC 7501）の state → `AgentState`。**`session/attach` 専用** |
| `agent` | `RexAgent<C: RexCli>`。下のメソッド写像のすべて。`Handle`（`<session>/<block>` の encode / decode） |
| `server` | `Server<F: CliFactory>`: plugin-sdk の `AgentIdeHandler` の実装（orca と同形）。env FIFO の置き場は `${XDG_RUNTIME_DIR:-<state_dir>}/totsuka/rex-env/<pid>`、待ち時間は起動の待ち時間（60 秒） |
| `main` | SDK の `stdio()` / `serve` に `AgentIdeServer` で載せる |

# メソッド写像

| メソッド | rex CLI |
|---|---|
| `task/dispatch` | env FIFO の書き手を起動 → `api call session.create {"label": "{repo}: {title}"}` → `run -s <session> --label "totsuka <task_id>" --cwd <worktree> --focus=false --json -- env -u OSC7577_TOKEN [sh -c <FIFO reader> sh <fifo>] <program> <args…>` → FIFO が読まれるのを待つ → `block.method program_status` / `modes` を 250ms ごとに見て、status の報告か bracketed paste が 2 秒続くのを待つ（最大 60 秒、過ぎたら警告して進む）→ `api call block.event`（paste）→ `send-key enter`。`session_id` = `<session>/<block>`。セッションを作った後の失敗はすべて `kill <session>` してから返す |
| `task/cancel` | `kill <session>`（not found は成功扱い） |
| `session/attach` | `block.method program_status`。ブロックが無ければ `attached: false`、あれば最初の record の state（無ければ `running`） |
| `session/release` | `block inspect` → `expect_label` がブロックのラベルと食い違えば `refused`。生きていれば `kill <session>` で `released`。ブロックが無ければ空のセッションを片付け、`session/list` に別のセッションで同じ worktree（`expect_cwd`）か同じラベル（`expect_label`）があれば `refused`、無ければ `gone` |
| `session/list` | `ls --json` の各セッションで `block ls -s <session> --json`、ラベルが `totsuka ` で始まるブロックだけ。cwd は `block.method process` の `child.cwd`（エージェントのプロセス自身の cwd = worktree） |
| `session/focus` | `focus -s <session> <block>`（not found は `focused: false`）→ `client ls --json` の `kind: app` の各クライアントに `-C <client> do session.select session_id=<session>`（Remote Control が無効なら断られ、ログだけ） |
| `diagnostics/snapshot` | `capture -s <session> -b <block> --trim` の末尾 200 行。失敗・空は `text: None` |
| `state/subscribe` | `wait -s <session> <block> --for 600s --json` を繰り返す deadman。`--for` 切れ（stderr に `timed out`）は待ち直し。それ以外で返ったら `block inspect` で**ブロックが消えたことを確かめてから** `failed` を 1 回送る。残っていれば 2 秒から倍々で最長 60 秒あけて待ち直す |
| `config/validate` | `--autostart=false api call server.version {}`。サーバーを起動しない |

# 依存

- `plugin-protocol` / `plugin-sdk`（`AgentIdeServer`・`compose_prompt`・`env_handoff`・`config_schema`）/ `serde` / `serde_json` / `schemars` / `semver` / `tokio` / `thiserror` / `tracing`

# テスト

- `tests/integration.rs`: 偽の rex CLI（サブコマンドごとの応答キュー、`rex run` で FIFO を読む）で dispatch の argv（`env -u OSC7577_TOKEN`・FIFO 読み手・マーカー・cwd）、FIFO 経由の env、貼り付けと Enter、status を報告しないツールの合図、失敗時のセッション片付け、`SESSION_UNRESUMABLE`、list の絞り込み、release の 3 分岐、attach の写像、focus の `session.select`、snapshot の末尾切り出し、deadman の確認、`config/validate` の `--autostart=false`
- `tests/conformance.rs`: 共通の適合キット（#767）

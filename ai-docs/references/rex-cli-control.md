---
type: Reference
title: Rex CLI 制御サーフェス（外部一次情報ミラー + 実測）
description: Rex（superlogical の端末マルチプレクサ）を rex CLI / API から制御する手段の要約。セッション・ブロック・run・wait・capture・block.event、終了コード、Program Status Protocol（OSC 7501）と Program Resume Protocol（OSC 7577）、--env が保存されること、rex が PATH に無いこと。agent-ide-rex（ADR-0122）の根拠で、Rex 1.0.1（API revision 31）の実測を含む。
resource: https://www.superlogical.com/rex/docs/what-is-rex
tags: [rex, cli, terminal, multiplexer, integration, agent-ide, external]
generated: { by: claude-code/opus-5.5, at: 2026-12-19T07:00:00+09:00 }
verified:
  - { by: claude-code/opus-5.5, at: 2026-12-19T07:00:00+09:00 }
stale_after: 2027-06-19
status: stable
owner: tomoya-k31
sources:
  - id: what-is-rex
    resource: https://www.superlogical.com/rex/docs/what-is-rex
    title: "Rex — What is Rex（2026-12-19 参照）"
  - id: cli
    resource: https://www.superlogical.com/rex/docs/automate/cli.md
    title: "Rex — CLI（2026-12-19 参照）"
  - id: program-status
    resource: https://www.superlogical.com/rex/docs/build/program-status.md
    title: "Rex — Program Status Protocol, OSC 7501（2026-12-19 参照）"
  - id: program-resume
    resource: https://www.superlogical.com/rex/docs/build/program-resume.md
    title: "Rex — Program Resume Protocol, OSC 7577, rev 0.6（2026-12-19 参照）"
  - id: session-restore
    resource: https://www.superlogical.com/rex/docs/features/session-restore.md
    title: "Rex — Session restore / resume rules（2026-12-19 参照）"
  - id: measured
    resource: Rex 1.0.1（commit fd6318a、API revision 31）+ Claude Code 2.1.353、macOS での実測
    title: 実測（2026-12-19）
---

# 概要

Rex は libghostty ベースの端末とマルチプレクサ。**サーバー**が端末とプログラムを持ち、**クライアント**（Mac / iOS / Windows アプリ、`rex` CLI）が Unix ソケット・SSH・Tailscale で接続する。クライアントが切れてもセッションは残る。[^what-is-rex]

構造は **セッション ⊃ ウィンドウ（タブ）⊃ ブロック（ペイン）**。ID はすべて UUID（`session:…` / `window:…` / `block:…`）。[^measured]

# CLI（`rex help` が正）

- **場所**: `rex` は Rex の端末の中でしか PATH に無い（`REX_BIN_DIR`）。Mac アプリでは `/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex`。[^measured]
- **対象の指定**: 完全な ID・ラベル（大文字小文字無視）・位置・4 文字以上の ID 接尾辞の順に解決。曖昧なら終了 3。[^cli] ブロックへの多くのコマンドは `-s <session>` を要る（`block inspect <block>` だけでは引けない）。[^measured]
- **終了コード**: 0 成功・1 失敗・2 コマンドライン不正・**3 見つからない/曖昧**・**4 サーバーに届かない**・130 中断。失敗は stderr に `Error: …`。[^cli]
- **`--autostart`**（既定 true）: サーバーが無ければ起動する。

| コマンド | 使い方（実測した形） |
|---|---|
| `rex api call <method> <JSON>` | API を直接呼ぶ。`session.create {"label": …}` は**ウィンドウの無い空のセッション**を作り `{"session_id"}` を返す |
| `rex run -s S --label L --cwd D --focus=false --json -- argv…` | S に新しいウィンドウとブロックを作って argv を起動。`{"window_id", "block_ids": [B]}`。**ログインシェルの環境で、シェルに解釈させずに起動**（`it's` / `$HOME` がそのまま届き、親は Rex サーバー）。`--shell=none` はログインシェルの環境も使わない。子の終了でブロックは閉じる（`--keep-open` で残す） |
| `rex run --env NAME=VALUE` | **端末と一緒に保存される。help に「秘密には使うな」** |
| `rex ls --json` | `{"sessions": [{session_id, label}]}` |
| `rex block ls -s S --json` | `{"blocks": [{block_id, label, window_id, …}]}`（`-A` は `--json` と併用不可） |
| `rex block inspect -s S B --json` | `{session_id, block: {label, …}, api: {events, methods}}`。無ければ終了 3 |
| `rex wait -s S B --for 600s --json` | 子の終了まで待つ。**子の終了コードで終わり**、stdout に `{"exit_code": N, "error"?}`。ブロックが閉じられると終了 1・stdout `{"block_id"}`・stderr `… closed`。`--for` 切れは終了 1・stderr `wait timed out after …` |
| `rex kill S` | セッションごと終わらせる。2 回目は終了 3 |
| `rex focus -s S B` | セッション内でブロックを前面に |
| `rex -C <client> do session.select session_id=S` | アプリにセッションを表示させる。**アプリ設定の Remote Control が無効だと拒否**（`Rex.app is not accepting actions`） |
| `rex send-key -s S -b B enter` / `rex send` | キー / テキスト（改行は付かない） |
| `rex capture -s S -b B --trim` | 画面＋スクロールバックのテキスト（約 64 MiB まで） |
| `rex client ls --json` | `{"clients": [{client_id, info: {kind: "app"/…}}]}` |

## ブロックのメソッド（`api call block.method {session_id, block_id, method}`）

| method | 返すもの |
|---|---|
| `program_status` | `{"records": [{state, app, …}]}`。Claude Code は `idle` → `working` → `done` を報告する |
| `program_resume_records` | Rex がサーバー再起動時に走らせるコマンド |
| `modes` | 端末モード。`bracketed_paste`（2004）の `set` |
| `process` | `child` / `foreground` の pid・argv0・**cwd** |
| `title` / `pwd` / `size` / … | — |

`block.event` は `{"type": "paste", "payload": {"text": …}}` などの入力イベントを送る（bracketed paste として届く）。[^measured]

# Program Status Protocol（OSC 7501）

プログラムが `ESC ] 7501 ; state=…` で自分の状態（`idle` / `working` / `done` / `blocked`（`kind` = permission / question / auth）/ `error` / `clear`）を端末に知らせる。Rex はセッションピッカーとタブに出し、Lua イベントにもする。[^program-status] **Claude Code 2.1.353 は報告する**: 起動後約 0.4 秒で `idle`、その時点で貼った本文は 1 ターンとして受理された。[^measured]

# Program Resume Protocol（OSC 7577）とセッション復元

サーバーの再起動時、Rex はセッション・タブ・ペインを復元し、各ペインのプログラムを (1) 自分を報告した信頼済みプログラム、(2) `detect` ルールに合うもの、(3) それ以外はシェル、の順で戻す。[^session-restore] 組み込みルールで Claude Code は `claude --resume <uuid>`（一部フラグを保持）として再開される。設定はグローバル（`resume.defaults` / `resume.trust.<name>`）で、端末ごとの無効化は無い。[^session-restore]

報告は端末が最初のプロセスに渡すトークン **`OSC7577_TOKEN`** で署名する。トークンが無ければ報告できない（仕様は「子に起動させるプログラムからトークンを外せ」と書く）。[^program-resume] 実測で、Rex の端末の Claude Code は resume 記録を `chosen: true, trusted: true` で作り、`env -u OSC7577_TOKEN claude …` で起動すると記録は空のまま、program status の報告は続いた。[^measured]

# Claude Code / Codex との統合

`rex skill setup` は `~/.claude/skills/rex` と SessionStart hook（`rex __internal session-start --agent claude`、Rex の中にいることを伝える文脈を出すだけ）を入れる。Codex には `~/.codex/hooks.json`。[^measured]

[^what-is-rex]: Rex — What is Rex
[^measured]: 実測（2026-12-19）
[^cli]: Rex — CLI
[^program-status]: Rex — Program Status Protocol, OSC 7501
[^session-restore]: Rex — Session restore / resume rules
[^program-resume]: Rex — Program Resume Protocol, OSC 7577, rev 0.6

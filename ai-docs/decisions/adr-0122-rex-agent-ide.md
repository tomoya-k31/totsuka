---
type: Decision
title: ADR-0122 Rex を herdr / orca と同じ契約の agent_ide プラグインとして足す — タスクごとの Rex セッション、argv 起動、Rex 自身の resume を止める
description: "端末マルチプレクサ Rex を 3 本目の agent_ide（agent-ide-rex）として足す決定。契約は herdr / orca と同じ（tool_launch をそのまま起動・hook で完了報告・exit の deadman・pane_control・diagnostics_snapshot）。タスクごとに Rex セッションを作り、rex run で argv のまま起動する。env は FIFO で渡し（Rex は --env を端末と一緒に保存する）、OSC7577_TOKEN を外して Rex 自身の resume を止める。プロンプトは Rex が受け取る program status か bracketed paste を合図に貼り付ける。env FIFO は orca から plugin-sdk へ移した。すべて Rex 1.0.1 の実測に基づく。"
resource: https://github.com/tomoya-k31/totsuka/tree/main/plugins/agent-ide-rex
tags: [decision, adr, rex, agent-ide, plugin, hooks, pane-control, tool-launch]
generated: { by: claude-code/opus-5.5, at: 2026-12-19T07:00:00+09:00 }
status: stable
owner: tomoya-k31
sources:
  - id: rex-cli
    resource: /references/rex-cli-control.md
    title: Rex CLI 制御サーフェス（実測節を含む）
---

# Status

stable。実装と同じ PR で確定した。実機の Rex 1.0.1 + Claude Code 2.1.353 で、ビルドしたプラグインを JSON-RPC で駆動し dispatch → list → attach → snapshot → deadman → release まで通した（プラグイン単体のスモーク。`totsuka run` を通した実機 e2e は未実施）。

# Context

[Rex](https://www.superlogical.com/rex/docs/what-is-rex) は libghostty ベースの端末 + マルチプレクサで、サーバーが端末を持ちクライアント（Mac アプリ・CLI）が接続する。`rex` CLI と JSON の API（`rex api call <method>`）で、セッション・ウィンドウ・ブロック（= ペイン）を外から操作できる。herdr / orca の並びに置けるかを調べ（[Rex CLI 制御サーフェス](/references/rex-cli-control.md)）、置けると分かったので足す。

orca に足したときの教訓（[ADR-0082](/decisions/adr-0082-orca-herdr-parity.md)）から、**契約は最初から herdr / orca と同じ**にする。Orchestrator 側の変更は無い。

# Decision

## D-1. タスクごとに Rex セッションを 1 つ作る

`rex api call session.create {"label": "{repo}: {title}"}` で空のセッションを作り、`rex run -s <session> --label "totsuka {task_id}" --cwd <worktree> --focus=false --json -- …` でエージェントの端末を開く。セッションのラベルはセッションピッカーに出る表示名（herdr / orca の identity に当たる）、**ブロックのラベルが所有マーカー**（`doctor` が `totsuka ` を剥がしてタスクを探す、herdr の workspace ラベルと同じ文字列）。

cancel / release はセッションごと `rex kill` する。タスクの端末以外に何も無いので、残骸が残らない。エージェントが終了するとブロックは閉じるがセッションは空で残るので、release がそれを片付ける。

`session_id` は `<session>/<block>`。どちらも Rex が再利用しない UUID で、ブロックへの呼び出しはセッションの指定を要求する（`rex block inspect` はセッション無しでは引けない、実測）。

## D-2. `tool_launch` は argv のまま起動する

`rex run -- argv…` は**ログインシェルの環境（PATH など）で、シェルに解釈させずに** argv を起動する（実測: `it's` / `$HOME` / `` `x` `` がそのまま届き、親はシェルでなく Rex サーバー）。orca のように全語をクォートして打ち込む必要が無い。ブロックは子プロセスの終了で閉じる（`--keep-open` を付けない）ので、端末の寿命がエージェントの寿命になる。

## D-3. env は FIFO で渡す。FIFO の仕組みは plugin-sdk へ移す

`rex run --env` は help に「端末と一緒に保存される。秘密には使うな」とある。hook トークンと `env_file` の秘密が Rex の状態ファイルに残るので使わない。orca の FIFO（[ADR-0089](/decisions/adr-0089-orca-env-fifo.md)）をそのまま使い、そのために orca の `handoff` を plugin-sdk の [`env_handoff`](/components/plugin-sdk.md) へ移した。Rex では読み手（`sh -c '<FIFO を読んで消し eval して exec>' sh <fifo>`）を argv の前に置くだけでよい。

## D-4. `env -u OSC7577_TOKEN` で Rex 自身の resume を止める

Rex はサーバーの再起動時に、Program Resume Protocol（OSC 7577）で自分を報告したプログラムを再開する。**Claude Code は報告する**（実測: `program_resume_records` に `claude --resume <uuid> --model haiku` が `chosen: true, trusted: true` で載った）。放っておくと、Rex の再起動で totsuka の外から `claude --resume` が launch env 抜きで走り、Orchestrator 自身の resume（#242）と二重になる。

報告には端末ごとのトークン `OSC7577_TOKEN` が要る。argv の先頭を `env -u OSC7577_TOKEN` にすると、その端末の中の何も報告できない（実測: resume 記録が空。program status の報告は続く）。Rex の設定（`resume.trust.claude = false`）はグローバルで利用者の他の Claude も巻き込むので使わない。

## D-5. プロンプトは「準備できた」合図の後に貼り付ける

`block.event` の `paste`（bracketed paste なので複数行が 1 ターン）→ `rex send-key enter`。合図は 2 つのどちらか:

- **エージェントが program status（OSC 7501）を報告した。** Claude Code は報告する（起動後約 0.4 秒で `idle`、実測）。その時点で貼った本文は 1 ターンとして受理された
- **bracketed paste モードが 2 秒続いた。** status を報告しないツール向け

60 秒で合図が無ければ警告して貼る。合図を待つ間にブロックが消えたら起動時の終了で、resume 中なら `SESSION_UNRESUMABLE`。

## D-6. 状態・deadman・focus

- **attach**: `program_status` の state（`working` / `blocked` / `done` / `idle` / `error`）を写像する。完了判定には使わない（hook が持つ）
- **deadman**: `rex wait <block> --for 600s` を繰り返し、終わるたびに `block inspect` で**ブロックが消えたことを確かめてから** `failed` を 1 回送る（orca #768 と同じ慎重さ）。`--for` 切れは通常の周回
- **focus**: `rex focus` でブロックをセッション内の前面にし、接続中の Mac アプリに `session.select` を頼む。後者は Rex の設定「Remote Control」が要り、断られてもログだけ残す。アプリ自体の前面化はメニューバーアプリが `Rex` を開いて行う

## D-7. `rex` が PATH に無いことを前提にする

Rex は `rex` を自分の端末の中でしか PATH に入れない。`rex_bin` の既定 `rex` が見つからないときは Mac アプリ内の `/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex` を使う（プラグインとメニューバーアプリの両方）。`config/validate` は `--autostart=false` で `server.version` を呼ぶ — `doctor` が止まっているサーバーを起動してしまわないように。

# Consequences

- 利用者は Rex アプリを起動しておくだけでよく、リポジトリの登録（orca の `repo add`）のような前準備は無い
- タスクのセッションは Rex のセッションピッカーに `{repo}: {title}` で並び、Claude Code の状態（作業中・入力待ち）がそこに出る — Rex の機能で、プラグインは何もしていない
- Rex を再起動すると走っていたエージェントは止まり、deadman が `failed` を送る。再開は Orchestrator の retry（resume）が担う
- 未検証: `totsuka run` を通した実機 e2e、Linux の Rex サーバー、Remote Control を有効にしたときのアプリの切り替え

# Alternatives

- **共有セッション 1 つにタスクごとのウィンドウ**: ピッカーが散らからない代わりに、cancel がウィンドウ単位になり、利用者が同じセッションに開いたものと混ざる。herdr の「タスクごとの workspace」に揃えた
- **`rex new` でセッションと端末を 1 回で作る**: ブロックにラベルを付けられず、マーカーを別の場所に置くことになる
- **`--env` で env を渡す**: D-3 のとおり秘密が残る
- **Rex の `resume.defaults = false` を案内する**: 利用者の Rex 全体の挙動を変える。D-4 は totsuka の端末だけで済む

---
type: Guide
title: 設定リファレンス（config.toml）
description: "config.toml の全キー・デフォルト値・意味の一覧。設定ファイルは 1 本で、プラグイン個別設定もトップレベルの [<name>] テーブルに入る。シークレット参照、設定スキーマのバージョニング方針、[[projects]] の domain 宣言とワークフローからの参照、プラグインが定義する追加プロパティ、出力ポリシー、掃除ポリシー、並列上限、[hooks]・検収設定、task-source-github の [github]、task-source-notion の [notion]、task-source-slack の [slack]、task-source-discord の [discord]、task-source-routine の [routine]、agent-ide-herdr の [herdr]、agent-ide-orca の [orca]、agent-ide-rex の [rex]、notifier-macos の [macos] を含む。"
resource: https://github.com/tomoya-k31/totsuka/blob/main/crates/orchestrator-core/src/config/schema.rs
tags: [config, reference, toml, secrets, workflow, worktree, github, notion, slack, routine, hooks, versioning]
generated: { by: claude-code/opus-5.5, at: 2026-12-19T07:30:00+09:00 }
status: stable
owner: tomoya-k31
---

> **このファイルは人間向け `docs/config-reference.md` / `.ja.md` の生成元である。** 変更したら `human-docs` スキルで生成物も作り直すこと（`scripts/docs-freshness.sh` が CI で検査する）。
<!-- generates: docs/config-reference.md docs/config-reference.ja.md -->

本ドキュメントはキーの一覧・型・既定値を扱う。実際に貼って動く設定例、選択肢を持つキーの選び分け基準、
シナリオ別レシピは [設定例集](/development/config-examples.md) を参照。

# 場所

**1 回の起動で読む設定ファイルは 1 本だけ**。既定は `$XDG_CONFIG_HOME/totsuka/config.toml`（`~/.config/totsuka/config.toml`）で、`--config` や `hosts/<host>.toml` があればそちらが代わりに読まれる。

- `--config <path>` で場所を上書き可能（最上位の優先レイヤ）
- マシンごとに別ファイルを置ける（下の「config ファイルの選択」）
- プラグイン個別設定は同じファイルのトップレベル `[<name>]` テーブル（Orchestrator は無解釈で保持し、シークレット解決後に `initialize` へ渡す）

`[<name>]` は **#554 で廃止**した（[ADR-0058](/decisions/adr-0058-config-ownership-boundary.md)）。所有をファイル位置で表現していたため、`[[workflows]]` のような core の構造体の中には届かなかった。

**残っていても読まれない。** `version` は上げず検出もしないと決めたので、旧ファイルはパースエラーにもならず、プラグインが空設定で起動する。移行時に消すこと。

## config ファイルの選択

**1 回の起動で読むのは次のうち最初に見つかった 1 本だけ**（#832、[ADR-0106](/decisions/adr-0106-per-host-config-file.md)）。マージや include はしない。

1. `--config <path>` の指定
2. `$XDG_CONFIG_HOME/totsuka/hosts/<host>.toml` が存在すれば、それ
3. `$XDG_CONFIG_HOME/totsuka/config.toml`

`<host>` はホスト名（`gethostname(2)`）の最初の `.` より前を ASCII 小文字にしたもの。例: `M2.local` → `hosts/m2.toml`。ホスト名が取れない・空・`/` を含むときは 2 を飛ばす（エラーにはしない）。

```text
~/.config/totsuka/          # dotfiles で全マシン共有してよい
├── hosts/
│   ├── macbook.toml
│   └── mac-mini.toml
└── config.toml             # 一致する hosts/ ファイルが無いマシンの既定
```

- **どれが選ばれたかは `totsuka doctor` の `config-file` 行**に出る（パスと host キー）。`hosts/` があるのに一致するファイルが無く `config.toml` に落ちたときは warn になり、`hosts/` の中身を列挙する。macOS のホスト名はネットワークで変わりうるので、黙って別の設定で動くのを防ぐため
- `totsuka run` も起動時に `config: <path> (host=<key>)` をログに 1 行出す
- `setup` / `plugin install|uninstall|enable|disable` は**選ばれたファイル**へ書く。`hosts/` のファイルを新規作成することはない（無ければ従来どおり `config.toml` を作る）
- ディレクトリには config 以外の実行時ファイルを置かないので、`~/.config/totsuka/` をディレクトリごと symlink（GNU Stow 等）してよい。`setup` の書き込み（一時ファイル + rename）もその実体ディレクトリ内で完結し、symlink を壊さない

`totsuka setup` が雛形を生成する。**本ドキュメントが記述するキーはすべてその雛形にコメント付きで入っており**、載っていることは `scripts/config-template-lint.sh` が機械検証する（[config.toml 雛形とその網羅性検査](/development/config-template.md)）。`totsuka config validate` で検証、`totsuka config show [--redacted]` で表示。

# シークレット参照

文字列値は次のいずれか。**プレーンなシークレットは設定に書かない**（F-62）。

**通常は `op://`（1Password）か `bw:`（Bitwarden）を使う。** どちらも
クロスプラットフォームで動くシークレットストアで（`keychain:` は macOS 専用）、
`config.toml` の任意の文字列 leaf に書ける。`${ENV_VAR}` と `cmd:` は
用途がはまるときの選択肢、`keychain:` は macOS 専用。

- `op://<vault>/<item>/<field>` — 1Password から解決（#156、[ADR-0006](/decisions/adr-0006-onepassword-secret-backend.md)）。1Password CLI（`op read --no-newline`）へのシェルアウトで、事前に `op signin` 済みの対話セッションが前提。`config.toml` の**任意の文字列 leaf** で使える（例 `api_key_ref = "op://Dev/Openrouter/api_key"`、Slack の `user_token = "op://Dev/Slack/user_token"`）。`op` は cross-platform のため **非 macOS でも動く**（`keychain:` は macOS 専用。`bw:` も同じく cross-platform なストア。`${ENV_VAR}` と `cmd:` もどこでも動くが、値を持つのは環境や別ツールでありストアではない）。未導入はインストール導線（macOS は `brew install 1password-cli`、他プラットフォームは公式ドキュメント）、item 不在は not found、未サインインは「`op signin` を実行」の actionable エラーになり、`totsuka doctor` は設定に `op://` があるときのみ `op --version` / `op whoami`（非プロンプト）を検査する
- `bw:<item>/<field>` — Bitwarden から解決（#699、[ADR-0076](/decisions/adr-0076-bitwarden-secret-backend.md)）。公式 Bitwarden CLI（`bw get <field> <item> --nointeraction`）へのシェルアウト（例 `token = "bw:totsuka-slack/password"`）。**`bw://` ではない** —— `op://` は `op read` が実際に受理する本物の URI だが、Bitwarden に URI 表記は存在しないので、`//` を付けると存在しない URI を発明することになる（ADR-0044 が `cmd://` を蹴ったのと同じ理由）。`<field>` は `bw get <object>` の object 名をそのまま書く（`password` / `username` / `totp` / `uri` …）ので、**指定の仕方が公式 CLI と一致する**。語彙は totsuka 側で検証しない（Bitwarden が object を増やしたときに totsuka のリリースを待たせないため）。**分割は最後の `/`** —— アイテム名は `/` を含みうる（`bw:github.com/myorg/password` は item = `github.com/myorg`、field = `password`）一方、object 名は含まない。`keychain:` とは規則が逆なので注意する。**`BW_SESSION` が要る** —— `bw` は `op` と違い常駐セッションを持たないので、`bw unlock` が吐くセッションキーを export したシェルから `totsuka run` を起動する。未設定のときは `bw` を**起動する前に**エラーで落とす（`bw` は stdin でマスターパスワードを訊くので、常駐プロセスがそれを踏むと画面に何も出ないまま止まる）。アイテムが複数ヒットしたら item id で指定するよう案内するエラーになる。`totsuka doctor` は設定に `bw:` があるときのみ `bw --version` / `bw status`（非プロンプト）を検査する —— `bw status` は locked でも exit 0 なので、判定は JSON の `status` が `unlocked` であること。**カスタムフィールドは対象外**（公式 CLI に単一コマンドの取得手段が無い）。必要なら `cmd:bw get item x | jq …` を使う
- `cmd:<command>` — コマンドを `/bin/sh -c` で実行し、その **stdout を秘密値**として使う（#444、[ADR-0044](/decisions/adr-0044-cmd-secret-scheme.md)）。`gh auth token` のように**別ツールが管理・ローテートする credential** 向け — 解決のたびに現在値を取るので、コピーの陳腐化が起きない（例 `token = "cmd:gh auth token"`）。末尾の改行は除去される。非ゼロ exit と空出力は起動時エラー（stderr の先頭行を引用、stdout は §5.2 により決して引用しない）。実行は `totsuka run` の解決時のみで、parse や `config show` はコマンドを実行しない。`totsuka doctor` は `op://` と同じ理由（非対話原則、#289）で `cmd:` を含むプラグインの probe を skip する。**コマンド文字列に秘密を直書きしないこと** — 参照文字列は設定の一部としてエラーメッセージに引用されうる。「設定に平文の秘密を書かない」規則はコマンド文字列にも適用され、秘密はコマンドに**取得させる**（それがこの形式の目的）
- `${ENV_VAR}` を含む文字列 — 環境変数から展開。export 済みの値をそのまま使いたいときに。**`totsuka setup --secret-backend env` が書く名前は `TOTSUKA_SECRET_<ACCOUNT>`**（#705）で、この接頭辞は設定オーバーライドの未知キー警告から除外されている —— `TOTSUKA_*` は設定オーバーライドの名前空間なので、素朴な `TOTSUKA_GITHUB_TOKEN` は毎回 `unknown environment override` の警告を出す
- `keychain:<service>/<account>` — macOS Keychain から解決。**macOS でしか動かない**ので、
  他プラットフォームへ持ち運ぶ設定には使わない
- `secret:<name>` — **親プロセスが渡す値**（#754、[ADR-0100](/decisions/adr-0100-secrets-stdin.md)）。メニューバーアプリのように機密を自分で持つランチャーが `totsuka run --secrets-stdin` を起動し、stdin の 1 行目に `{"<name>": "<value>", …}` を書く。`<name>` は `[A-Za-z0-9_.-]+`。ストアを指さないので、値をどこから取るかはランチャーが決める。**`--secrets-stdin` を付けたプロセスは `keychain:` / `op://` / `cmd:` / `bw:` を一切解決しない**（backend を呼ばずにエラー）ので、その構成の config は全部 `secret:` で書く（`${ENV}` は使える）。フラグなしで `secret:` を解決しようとすると「`--secrets-stdin` で渡すか、別のスキームを使う」エラーになり、`totsuka run` は exit 4 で止まる。マップに無い名前もエラー、使われない名前は無視する。`totsuka doctor` と `totsuka config validate` は、`--secrets-stdin` を付ければ同じ 1 行を読んで実際の値で検査し、付けなければ `secret:` を解決せずに注記して、それを使うプラグインの検査を飛ばす（失敗にはしない）。`[tools.<name>].env_file` の値にも書ける
- `~` / `${ENV}` はパスでも展開される

# トップレベル

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `version` | int | 1 | 設定スキーマ版。不一致は起動時検証でエラーになる（[バージョニング方針](#設定スキーマのバージョニング方針)。自動マイグレーションは無い） |
| `max_concurrency` | int? | 4 | グローバル同時実行上限（F-40） |
| `[[repositories]]` | 配列 | — | 対象リポジトリ（下記） |
| `[[projects]]` | 配列 | — | リポジトリの起票先トラッカー（下記、#554） |
| `[plugins.{name}]` | テーブル | — | プラグインのロスター + 共通項目（下記） |
| `[<name>]` | テーブル | — | プラグイン自身の設定（下記）。`{name}` は `[plugins.*]` のロスターに居る名前だけ |
| `[[workflows]]` | 配列 | — | ワークフロー定義（下記） |
| `[llm]` | テーブル | なし | リポジトリ分類の設定（下記。chat 形式の LLM か decisions モデル）。無い場合、分類が必要なリポジトリ選択は `pending` にフォールバック |
| `[worktree]` | テーブル | — | worktree 配置・掃除（下記） |
| `[log]` | テーブル | — | ログ設定（下記） |
| `[hooks]` | テーブル | — | エージェント CLI フックイベント受信の設定（下記、#131） |
| `default_tool` | string? | `"claude"` | グローバル既定の AI ツール名（#196）。workflow / repo が指定しない場合に適用 |
| `[tools.{name}]` | テーブル | — | AI ツールレジストリ（下記、#196）。組み込み既定 `claude` を上書き・拡張 |

# 設定スキーマのバージョニング方針

現行のスキーマは **v1 のみ**（`CURRENT_SCHEMA_VERSION = 1`。一度も上がっていない）。

`version` が `CURRENT_SCHEMA_VERSION` と一致しない config.toml は起動時検証でエラーになり、
**totsuka が設定を書き換えることはない**。`config validate` / `run` / `doctor` は同じ検証
（`Cx::validate_config`）を共有するため 3 つとも同じ不一致を検出するが、扱いは異なる:
`config validate` と `run` は**エラーで停止**（`config validate` は exit 1、`run` は exit 4 — 起動時の設定エラー。[ADR-0095](/decisions/adr-0095-run-startup-exit-codes.md)）、`doctor` は `config` チェックの
**失敗として報告**する（exit 3。診断コマンドなので他のチェックは続行する）。

エラーは向きによって案内が逆になる（#276）:

- `version` が新しい → totsuka 側が古い。「そのスキーマ版に対応した totsuka へ更新しろ」
- `version` が古い → config 側が古い。「config.toml を現行版へ更新し `version` を書き換えろ」

**`totsuka config migrate` は存在しない。** 移行すべき差分がゼロの段階で移行フレームワークだけ先に
建てても、使われないコードパスが増えるだけで、v2 の移行方式も今は決められないため。

## v2 を切るときに決めること

1. **移行方式** — 起動時自動マイグレーション / 明示コマンド（`config migrate`）/ 手動編集の案内、のいずれか。
   state.db 側は #275 で「`run` だけが移行を適用し、他の入口は `SchemaOutdated` で止める」を選んでいる
   （[ADR-0017](/decisions/adr-0017-state-db-compatibility-policy.md)）。config でも同じ線を採るかを先例として判断する。
2. **`version` 省略時のデフォルト** — 現在 `#[serde(default)]` は `CURRENT_SCHEMA_VERSION` を返す。
   つまり **`version` を書いていない config.toml は常に「現行版」として読まれる**。
   v1 時代に書かれた `version` 無しの config.toml は、totsuka が v2 になった瞬間に v2 の設定として
   黙って解釈され、バージョンガードを素通りする。v2 を切る時点で既定値を 1 に固定するか、
   `version` を必須キーにするかを決める必要がある。

この 2 点を決めるまで `config migrate` は実装しない。

# `[[repositories]]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | ブランチ名・ログで使う安定 ID |
| `path` | string | 必須 | ローカルクローンのパス（`~`/`${ENV}` 展開） |
| `summary` | string? | なし | LLM リポジトリ選択の説明（F-11） |
| `tool` | string? | `default_tool` | このリポジトリへディスパッチされるタスクの既定 AI ツール（#196）。`[[workflows]].tool` のピンが優先。旧 `default_agent`（未消費のまま削除）とは別軸: agent = pane runner、tool = pane 内 CLI |
| `max_concurrency` | int? | 無制限 | リポジトリ単位の同時実行上限（F-41） |
| `worktree_location` | string? | `[worktree].location` | このリポジトリの worktree 配置テンプレート上書き |
| `project` | string? | なし | 起票先トラッカー（`[[projects]].name`、#554）。**1 つだけ**。無いのは正常な状態（トラッカーを設定していない） |

# `[[projects]]`（ソースの domain、#554 / #626）

**1 つのタスクソースが持つ、名前で指せる管轄単位**（[glossary/project](/glossary/project.md)）。GitHub Project のボード / Notion database / Slack ワークスペース / Discord ギルド / 将来の Jira project を同じ形で並べる。

2 方向から指される: `[[workflows]].projects` が**取り込み元**として（配列、#626）、`[[repositories]].project` が**起票先**として（スカラー、#554）。github / notion では両者が一致するが、別の関係である。

**domain を持たないソースもエントリを 1 本書く。** slack / discord は今のところ singleton なので `name` と `source` だけの 2 行になるが、省略はできない —— ワークフローがプラグインではなく domain を名指すので、エントリが無いと指す先が無い。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | `[[repositories]].project` と `[[workflows]].projects` が指す安定 ID |
| `source` | string | 必須 | この domain を所有する task_source プラグイン名 |
| その他のキー | — | — | そのプラグインのもの。core は**無解釈**で `initialize` へ渡す |

```toml
[[projects]]
name = "tomo-prj"
source = "github"
owner = "tomoya-k31"        # ← github が読む
owner_type = "user"
project_number = 6
triage_status = "📥 Inbox"

[[projects]]
name = "design-db"
source = "notion"
database_id = "…"           # ← notion が読む

[[repositories]]
name = "totsuka"
path = "~/Workspace/github/tomoya-k31/totsuka"
project = "tomo-prj"
```

**`source` を書かせるのは推測できないからではない。** `project_number` を理解するのは github だけなので推測はできる。書かせるのは、**参照連鎖 `[[repositories]].project` / `[[workflows]].projects` → `[[projects]].name` → `[plugins.<source>]` をプラグインを起動せずに辿れる**ようにするため —— 壊れた参照は `config validate --offline` でも、ファイルを読む人間にも見える。#626 でワークフローの側もこの連鎖に乗った（`source` を書かなくなったのは、**この 1 本があれば導出できる**ため）。

**`[[workflows]]` と違い引き取り規則は要らない。** 要素は `source` でちょうど 1 つのプラグインを名指すので所有が曖昧にならず、プラグイン自身の `deny_unknown_fields` がタイポを弾く。

検証（`config validate`）:

- `name` の重複はエラー
- `source` が有効な task_source でなければエラー
- `[[repositories]].project` が実在しない `name` を指したらエラー

## 逆引きリストは無くなった（ADR-0056 §4 の置き換え）

以前は各プラグインの設定に `[[projects]].repos` / `[[databases]].repos` を書き、それが**取り込みフィルタ兼 repo→ボードのマッピング**という 2 役を負っていた。#554 でその 1 箇所（`[[repositories]].project`）へ移した。複製ではなく移動である。

得られたもの:

- **2 プラグインが同じリポジトリを主張する状態が書けない。** 1 リポジトリ → 1 project → 1 source なので、`ClaimConflict` の検出機構ごと削除した
- github / notion / jira と増えても `repos = [...]` が 3 本に分かれない
- `repos` と `[[repositories]].name` を一致させる運用上の前提が消えた

# `[plugins.{name}]`

`{name}` は `[[projects]].source` / ワークフローの `agent` と対応するインスタンス名。**ロスターであって設定ではない** —— プラグイン自身の設定はトップレベルの `[<name>]` に書く。

このロスターは、`[<name>]` を正当と認める根拠でもある: **ロスターに無い名前のトップレベルテーブルは検証エラー**になる（#554）。`RootConfig` の `deny_unknown_fields` を外した代わりで、検査はむしろ強くなった —— core キーのタイポ（`[worktre]`）もプラグイン名のタイポ（`[slak]`）も落ちる。以前は前者しか落ちなかった。

**プラグイン名に core のトップレベルキーは使えない**（`version` / `max_concurrency` / `repositories` / `projects` / `plugins` / `default_tool` / `tools` / `workflows` / `llm` / `worktree` / `log` / `hooks` / `prompts`）。使うと `[<name>]` が core のキーとして読まれ、**プラグインが空設定で黙って起動する**。プラグイン名はバイナリ名と同一で改名できない（[ADR-0027](/decisions/adr-0027-plugin-artifact-naming.md)）ので、ロスター登録の時点で拒否する。

なおこの予約リストは将来 core がトップレベルキーを増やせば伸びる。つまり**その名のサードパーティプラグインを後から使えなくする**。名前空間を共有した代償である。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `enabled` | bool | false | 有効化フラグ（F-56）。`totsuka plugin enable/disable` でも操作 |
| `kind` | enum | 必須 | `task_source` / `agent_ide` / `notifier` |
| `max_concurrency` | int? | 無制限 | agent プラグイン単位の同時実行上限（F-42） |
| `timeout_secs` | int? | 120 | RPC タイムアウト秒 |
| `restart` | bool | true | クラッシュしたら再起動するか（#495 / [ADR-0051](/decisions/adr-0051-plugin-supervision.md)）。指数バックオフ（1s / 2s / 4s …）で**最大 5 回・5 分のスライディング窓**、尽きたら `escalated` を通知する。**`false` にしても検知は残る** — ログに出て `RunSummary.plugin_crashes` に計上され、`escalated` も飛ぶ（`plugin_restarts` のほうは 0 のまま。だから死亡を数える counter が別に要る）。agent なら在席タスクも畳まれる。止まるのは再起動だけで、プラグインを手で調べたいときの形。バックオフの形は設定に出していない（運用者が調整する材料を持たないため） |

`log_level` も**無い**（[ADR-0096](/decisions/adr-0096-plugin-log-relay.md) で削除 — どこからも読まれていなかった。プラグインのログも `[log] level` で判定する。書いてあると起動時にエラーになる）。

`poll_interval_secs` はここには**無い**（0.6.0 / #554 で各ソースの `[<name>]` へ移動 — core は使わず転送するだけだった）。下の `[github]` の節を参照。

# `[[workflows]]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | ワークフロー名 |
| `projects` | 文字列配列 | 必須 | このワークフローが**タスクを引く先**の `[[projects]].name`（#626、[ADR-0069](/decisions/adr-0069-workflow-projects.md)）。**タスクソースは書かない** —— 名指した domain の所有者として導出される。空配列はエラー（配る先が無い）。複数書くのは「**これらの domain は同じレーン語彙を共有する**」という主張で、`source` が全ボードを暗黙に含んでいたのを列挙に変えたもの。異なる source の domain を混ぜるのはエラー（下記の引き取り規則が claimant を一意に決められない）。スカラーの `[[repositories]].project` と arity が違うので**キー名が複数形**である |
| `trigger` | テーブル | `{}` | トリガー条件。**中身を解釈してタスクを選ぶのはプラグインである**（#554）。キー同士は AND・配列は OR・`exclude` はどれか 1 つに一致したら除外、という共通規則と、ソースごとに読めるキーは下の「`trigger` の語彙」節にまとめてある |
| `profile` | enum? | なし | 5 原型のいずれか（`answer` / `triage` / `design` / `implement` / `unattended`）。`mode` / `output` / `verification` の 3 つをまとめて決める。うち `mode` / `verification` は併記不可、`output` は併記すればそちらが勝つ（下記） |
| `mode` | enum | `profile` が無ければ必須 | `plan`（設計・起案。worktree は作るが push・PR は**想定していない** — F-82。ただし**強制はされていない**、下記）/ `implement` |
| `agent` | string | 必須 | agent_ide インスタンス名 |
| `output` | enum | `profile` が無ければ必須 | `source` / `none`。**`pull_request` は廃止** — push と PR 作成はエージェントの責務になった（F-86、[ADR-0026](/decisions/adr-0026-agent-owned-branch-and-push.md)）。残っていると起動時に `unknown variant` で落ちるので `source` に変更し、PR 作成手順はリポジトリの規約に書く |
| `on_start` | `{ status?, labels? }`? | なし | dispatch 直前にソース側ステータスを更新（#556、[ADR-0059](/decisions/adr-0059-task-claim-exclusion.md)）。ボードが「実行中」を映し、多人数運用では `in_progress_statuses` による取り込み除外の第 2 防御線になる。**未設定なら何も書かない**（従来挙動）。**使うなら `on_failure` も設定すること** — 失敗時に列が実行中のまま残り、ボードと実態が食い違う。**`on_start` / `on_success` / `on_failure` の未知キーは起動時エラーになる**（#574、有効キーは `status` と `labels`）。`trigger` と違いこれは core が読むテーブルなので、検査も `config validate`（`run` が共有する）の側にある。検査が要るのは壊れ方が無言だからで、`set_stauts` と書くと**タスクは成功したのにボードだけ動かない** |
| `on_success` | `{ status?, labels? }`? | なし | 成功時にソース側ステータスを更新（F-84） |
| `on_failure` | `{ status?, labels? }`? | なし | 失敗時にソース側ステータスを更新（publish 失敗など retry 可能な失敗では書き戻さない） |
| `on_*.labels` | string 配列? | なし | タスクのラベルを付け外しする（[ADR-0108](/decisions/adr-0108-label-writeback.md)）。各要素は `"+name"`（付ける）か `"-name"`（外す）で、**接頭辞の無い要素・空の名前・配列でない値は起動時エラー**。`status` と併記しても単独でもよい（`on_failure = { labels = ["-ai:running"] }`）。送る順は status → labels で互いに独立、失敗は status と同じく warn ログのみ。付いていないラベルを外すのは成功扱い。**`label_writeback` を宣言するソース（現状 github のみ）でしか書けず**、他のソースの workflow に書くと起動時エラー。github では Project カードに紐づく Issue / PR のリポジトリに書き、付けるラベルが無ければ既定色で作る。**再実行のループにはならない** —— 配送キーは status セルの更新時刻から作られ、ラベルの変化では再配送されない。例: `on_start = { status = "In progress", labels = ["+ai:running"] }` / `on_success = { status = "In review", labels = ["+ai:needs-human", "-ai:running"] }` と `trigger.exclude = { label = "ai:needs-human" }` を組み合わせると、人に渡したタスクを二度と拾わない |
| `verification` | enum | `llm` | 完了自己申告の検収方式（D-01）: `llm`（prompt 型 Stop フックで in-session 検収）/ `human`（`totsuka task verify` 待ち。有効な notifier が無いと警告）/ `none`（検収なし）。`profile` 指定時は書けない |
| `timeout_secs` | int? | 0 | 最終フックシグナルからの無応答上限秒。超過でエスカレーション（D-03）。**`0`（既定）はこのワークフローを掃引の対象外にする**（#439、[ADR-0042](/decisions/adr-0042-timeout-zero-opt-out.md)、[ADR-0086](/decisions/adr-0086-timeout-default-off.md)）。止まったエージェントも検知されなくなるので、無人ワークフローには値を明示すること。権限 / idle プロンプト待ち（`Notification`）の間は数えない |
| `rubric` | string? | なし | llm 検収の判定基準文（prompt 型フックに埋め込む）。`verification != "llm"` に設定すると警告。**唯一のプロンプト上書き面**（下記）で、profile の既定より強い |
| `tool` | string? | なし | AI ツールの明示ピン（#196）。優先順位は workflow > repo > `default_tool`。`verification = "llm"` は Claude の prompt 型 Stop フックが必要なので、非 claude 系へ解決されうる構成では `tool = "claude"` のピンを警告で提案 |
| `initial_prompt` | string? | なし | このワークフローのエージェントに渡す**追加の前置き指示**（#415、[ADR-0038](/decisions/adr-0038-workflow-initial-prompt.md)）。**可視**（pane に見える）・**タスク本文の前**・**新規会話のときだけ**。下記 |
| `cleanup` | `[worktree]` と同じ語彙 | なし | この workflow のタスクの worktree 掃除を **`[worktree]` の mode 既定より優先**して上書き（#548、ADR-0057）。`manual` にすると pane も worktree も残る（pane の寿命は worktree に従う、ADR-0010）。**タスク完了後に workflow を削除・改名すると引けなくなり mode 既定へ縮退する**（仕様。sweep が 1 行 log に出す） |

定義順に first-match（F-81）。**その判定を走らせるのはソースプラグインである**（#554） —— `initialize` で workflow 群を定義順に受け取り、`task/submit` でどれに属するかを名指す。Orchestrator は名前が実在し、その workflow の `projects` の所有プラグインが submit してきたプラグインかだけを検証する。

## `trigger` の語彙（#554 / #574 / [ADR-0091](/decisions/adr-0091-trigger-exclude.md)）

`trigger` の中身はソースプラグインの語彙である。ただし `status` は **core 所有のキー**で（#575、[ADR-0062](/decisions/adr-0062-status-vocabulary.md)）、Orchestrator が閉路検査の列グラフを組むために読む —— `on_*` の書き戻し先と文字列を突き合わせるだけで、タスクの照合には使わない。受理するかは各ソースの自由（状態列を持たない slack は未知キーとして拒否する）。 プラグインが `initialize` の `workflows` として受け取り、first-match を走らせる。

### 共通規則

github / notion のトリガーは次の規則で読む（slack / discord は起動の種別そのものが違うので、下の「slack / discord のキー」を参照）:

- **キー同士は AND、配列は OR。** `trigger = { status = "Todo", label = ["bug", "chore"] }` は「`Todo` 列にあり、かつ `bug` か `chore` のどちらかが付いている」。キー名は配列を取るものも単数形のまま（`label` / `assignee`）
- **`exclude` はどれか 1 つに一致したら取り込まない**（[ADR-0091](/decisions/adr-0091-trigger-exclude.md)）。中身は trigger と同じキー・同じ値の語彙で、下記
- **trigger の未知キーは `initialize` の硬い失敗になる**（#574）。トリガーの解釈は `.get("…")` なので、読み手の居ないキーは黙って捨てられ、条件が 1 つ減る —— つまりタイポはトリガーを**狭めず広げる**（`assinee` と書くと「条件なし」になり、除外したかったタスクにこそ発火する）。エラーはそのソースが読む有効キーを列挙するので、改名からの移行案内も兼ねる。 **`exclude` の中のキーも同じ検査を受ける**
- `trigger = {}` はキーが無いので未知キー検査は常に通る —— ただし**それが「全マッチ」を意味するかはソース次第**で、slack は「起動条件が 1 つも無い」として `CONFIG_INVALID` にする（[ADR-0080](/decisions/adr-0080-slack-mention-trigger-marker.md)）。

| ソース | 取り込み条件のキー | `exclude` の中で書けるキー |
|---|---|---|
| github | `status`（文字列）/ `label`（文字列か配列）/ `assignee` / `exclude` | `status` / `label` / `assignee`（`status` / `label` は配列可） |
| notion | `status`（文字列）/ `assignee` / `filter` / `exclude` | `status`（配列可）/ `assignee`。**`filter` は書けない**（下記） |
| slack | `mention` / `to_group` / `reaction` / `from_bot` / `channel` / `channel_name` / `repo` / `from` | なし |
| discord | `channel` / `channel_name` / `repo` / `from` | なし |
| routine | なし（`trigger = {}`。何を走らせるかは各 routine のファイルが持つ） | なし |

### `status`

github の `status` トリガーは**列への入場がリクエスト**（#556）: 完了後でも人間がカードをトリガー列へ差し戻せば同じワークフローが再実行される（誰が再実行するかは assignee と claim が決める）。**別のワークフローのトリガー列へ入った場合は、その会話がそのワークフローへ引き渡される**（#565、列パイプライン）— worktree とエージェントのセッションを保ったまま次の段が始まる。引き渡しは**完了済みの会話だけ**。実行中に別ワークフローの列へ移された配送は見送られ、**github なら次の tick で運び直されて引き渡しが成立する**が（notion は 1 ページ 1 回なのでそもそも引き渡しが無い、[ADR-0064](/decisions/adr-0064-notion-at-most-once.md)）、ack を先に返す Slack は再配送しないのでそのトリガーは失われる（実行が終わってから付け直すこと）。

### `label`（github）

Issue / PR に付いているラベルのどれかに一致すれば通る。文字列 1 つか配列（OR）。**大文字小文字を区別しない**（[ADR-0091](/decisions/adr-0091-trigger-exclude.md)。GitHub がラベル名を大小無視で一意にしているのに合わせた。それまでは `label = "Bug"` が `bug` に一致しなかった）。`label` 単独のトリガーは lane identity を持たないので **1 タスク 1 回**である（下記 `[github]`）。

### `assignee`

**`assignee` は取り込みの assignee ゲートそのものである**（#572、[ADR-0063](/decisions/adr-0063-trigger-assignee.md)）。`"@me"` / `"@none"` / `"@any"` / ログイン名 / それらの配列（OR）で、**省略時は `["@me", "@none"]`** —— これは #572 以前のプラグイン全体のゲートと同一である。旧ゲートは削除したので**二重にはならない**（書いた条件を書いていない条件が上書きすることが構造的に起きない）。`@` はログイン名に使えない文字なので、`me` / `none` / `any` という実在しうるログイン名と衝突しない。**`@any` は他人のタスクも取り込む**ので、書くときは意図的であること。**`@any` だけは assignee を読まない**ので、notion で `property_map.assignee` が未マップでも書ける（#582）—— 「assignee で絞り込まない」と明示する唯一の書き方である。他の値は未マップだと `initialize` で落ちる。何と突き合わせるかはソース固有で、github は Issue 組み込みの assignee と `github_login`、notion は `property_map.assignee` が名指すプロパティと `notion_user_id` を使う。`assignee` を単独で書く（`status` を併記しない）と配送に lane identity が付かず **1 タスク 1 回**になるので、起動時に警告が 1 行出る

### `exclude` — 除外条件（[ADR-0091](/decisions/adr-0091-trigger-exclude.md)）

```toml
[[workflows]]
name     = "spec"
projects = ["my-board"]
agent    = "herdr"
profile  = "design"
trigger  = { status = "🤖 Spec", assignee = "@none", exclude = { label = "waiting" } }
```

`🤖 Spec` 列にある未アサインの Issue のうち、`waiting` ラベルが付いたものを取り込まない。人間が `waiting` を外すと次のポーリングで取り込まれる（それまで一度も取り込んでいないので、`message_key` は衝突しない）。**取り込み後に `waiting` を付けても実行中のタスクは止まらない** —— `exclude` は取り込みの条件である。

- 中身は trigger と同じキー・同じ値の語彙で、**どれか 1 つに一致したら除外**する（`NOT (a OR b)`）。値の配列も OR なので、`exclude = { label = ["waiting", "blocked"], assignee = "bot" }` は「`waiting` か `blocked` が付いている、または `bot` がアサインされている」を除外する
- `exclude.assignee` は `@me` / `@none` / ログイン名とその配列が書ける。取り込み側と違って**省略時の既定は無い**（書かなければ誰も除外しない）。評価に必要な設定（notion の `property_map.assignee` / `@me` なら `notion_user_id`）が欠けていると、取り込み側と同じく `initialize` で落ちる —— 評価できない除外条件は「何も除外しない」まま黙るため
- `exclude.status` は配列を書ける。取り込み側の `status` が文字列 1 つなのは core の閉路検査の都合で、core は `exclude` を読まない
- **意味の検査はしない。** `exclude = {}`（何も除外しない）や `exclude = { assignee = "@any" }`（全部除外する）は書いたとおりに動く。検査するのはキーの綴りだけで、`exclude = { lable = "waiting" }` や入れ子の `exclude` は `initialize` の硬い失敗になる
- 取り込み条件を書かず `exclude` だけの trigger も書ける。取り込み側の既定（`assignee = ["@me", "@none"]`）はそのまま効く
- **`in_progress_statuses`（F-08）とは別物である。** あちらはボードの「実行中」列を全 workflow 共通で弾くプラグイン設定で、`exclude` を書いても消えない

### notion の `filter` — 生の Notion filter

`filter` は Notion API の `databases/query` に渡す [`filter`](https://developers.notion.com/reference/post-database-query-filter) をそのまま書くキーで、totsuka は中身を解釈せずにクエリへ渡す。プロパティの型ごとの演算子（`does_not_contain` / `does_not_equal` / `is_empty` / `and` / `or` の入れ子 …）が全部使えるので、**notion では「〜を含まない」を `filter` の中に直接書ける**:

```toml
trigger = { assignee = "@none", filter = { and = [
  { property = "Status", status = { equals = "🤖 Spec" } },
  { property = "Tags",   multi_select = { does_not_contain = "waiting" } },
] } }
```

`filter` を書くと `status` はサーバー側のクエリには使われず、取得後の照合にだけ残る。値に `@{name}` を書くと `[notion.dynamic.{name}]` で動的に解決される（下記 `[notion]`）。

`filter` と `exclude` は役割が違う:

| | `filter`（notion のみ） | `exclude`（github / notion） |
|---|---|---|
| 評価する場所 | Notion サーバー（クエリ） | totsuka（取得後） |
| 語彙 | Notion API の構文そのもの | totsuka 共通の `status` / `label` / `assignee` |
| 否定の書き方 | 演算子ごと（`does_not_contain` 等） | `exclude` テーブル 1 つ |
| 位置づけ | 何でも書ける脱出口 | ソースを乗り換えても同じ書き方になる共通語彙 |

**`exclude` の中に `filter` は書けない。** Notion API に汎用の NOT が無く、生の filter を否定で包む方法が無いため。否定は `filter` の中の演算子で書く。

### slack / discord のキー

**`mention` はメンショントリガ**（slack のみ、[ADR-0080](/decisions/adr-0080-slack-mention-trigger-marker.md)）で、`mention = true` を書いた workflow が自分宛メンションの行き先になる。**宛先 ID は持たない** —— 誰宛が「自分宛」かは `[slack] target_user_id` と `usergroups.list` が解決した所属ユーザーグループで、trigger に書き写さないので実態とずれない。`reaction` / `channel` との併記は拒否される（起動する種別が 2 つになり、設定からどちらか読めない）。`mention = false` は真偽値として素直に読むので `reaction` の横に書いてよいが、**`mention = false` だけの trigger は起動条件が無い**ので拒否される。

**`to_group` はメンションの宛先による振り分け**（[ADR-0081](/decisions/adr-0081-slack-group-mention-routing.md)）で、`mention = true` と併記したときだけ意味を持つ。書いたユーザーグループ宛のメンションがこの workflow へ行き、**`to_group` を持つ workflow は素の `mention = true`（catch-all）より常に優先する —— `[[workflows]]` の並び順は影響しない**。定義順が効くのは、別々のグループを名指した 1 メッセージが 2 つの workflow に一致したとき（`@oncall @design` のような場合）の tie-break だけで、そこは先に書いた方が勝つ。名指しされていない所属グループ宛は catch-all に落ちるので、`to_group` を 1 つ足しても他のグループのメンションは今までどおり来る。**書けるのは自分が所属しているグループだけ**で、所属外は `initialize` で拒否される（自分が関与していない会話がエージェントを走らせる経路を作らないため）。`repo` を併記するとリポジトリを固定し、`task/lookup` も LLM 分類も飛ばして即起票する（会話が既に決めたリポジトリより優先する）。**`repo` は `to_group` を伴わなくても書ける** —— `trigger = { mention = true, repo = "web-app" }` は「どのメンションもこのリポジトリ」になり、分類 LLM を一切呼ばない（候補が 1 つの構成向け）。`to_group` を書いた時点で `usergroups:read` スコープが必須になり、無ければ `CONFIG_INVALID`。**所属の照合は `totsuka config validate` では行えない** —— `usergroups.list` を引く必要があり、そちらは意図的にオフラインだからで、失効トークンを検出できないのと同じ区分である。

**反応するグループそのものを絞るのは `to_group` ではなく `[slack] mention_groups`**（[ADR-0110](/decisions/adr-0110-slack-mention-groups.md)）。`to_group` は「どの workflow に渡すか」を決めるだけで、名指ししなかった所属グループ宛は catch-all に落ちてタスクになる。全体連絡用のグループなど、そもそも反応したくないグループがあるなら `mention_groups` に反応したいグループだけを書く。リストに無いグループ宛はどの workflow にも渡らず、個人メンションは影響を受けない。`to_group` に書けるのは `mention_groups` に含まれるグループだけで、外れていると `initialize` が `CONFIG_INVALID` を返す（その workflow は決して動かないため）。

```toml
[slack]
mention_groups = ["S0ONCALL", "S0TEAM"]   # この 2 つ以外の所属グループ宛は無視する

[[workflows]]
name = "slack-oncall"
projects = ["slack"]
trigger = { mention = true, to_group = ["S0ONCALL"] }   # mention_groups の中から選ぶ

[[workflows]]
name = "slack-reply"
projects = ["slack"]
trigger = { mention = true }   # 個人メンションと S0TEAM 宛
```

**`from_bot` はリアクショントリガの許可リスト**（[ADR-0079](/decisions/adr-0079-reaction-on-bot-posts.md)）で、`reaction` と併記したときだけ意味を持つ（bot 投稿にもその絵文字を効かせる）。`reaction` 抜き・`channel` との併記・空配列はいずれも `CONFIG_INVALID` で弾かれる。

**`channel` はチャンネル監視トリガ**（#617、[ADR-0068](/decisions/adr-0068-channel-watch-trigger.md)）で、`channel_name`（照合用・必須）/ `repo`（固定するリポジトリ・必須）/ `from`（起動を許す投稿者の追加、既定は操作者本人のみ）を伴う。`reaction` との併記は拒否され、`channel` 抜きで他の 3 つだけ書くのも拒否される（これらは有効キーなので未知キー検査では捕まらない）。監視ワークフローはそれ自体が 1 つの種別なので、`mention = true` を書く必要は無い（書くと併記として拒否される）

## プラグインが定義する追加プロパティ（#554）

プラグインは `[[workflows]]` に自分のキーを**フラットに**足せる。core のキーと同格に書く。

```toml
[[workflows]]
name = "slack-books"
projects = ["slack"]
agent = "herdr"
profile = "triage"
publish = "direct"      # ← slack が定義するプロパティ
```

**所有者は core が決めず、聞いて解決する。** workflow はタスクソース（`projects` の所有者として導出）と `agent` の両方に届くので、そのキーがどちらのものか Orchestrator には分からない。余ったキーは `initialize` で両方へ渡り、各プラグインが消費するものを答える:

| 引き取り手 | 判定 |
|---|---|
| 0 | **エラー**。タイポ（`profil = "triage"` はここで落ちる）か、その workflow が名指していないプラグイン向けのキー |
| 1 | そのプラグインのもの |
| 2 | **エラー**。1 つのキーが 2 つの意味を持つので、Orchestrator は勝手に決めない |

`WorkflowConfig` の `deny_unknown_fields` はこのために外したが、**タイポ検出は失われていない** —— 誰も引き取らないキーが同じ場所で落ちる。

検査は `totsuka run` と `totsuka config validate` の**両方**にある。`run` は後者を呼ばないので、片方だけだと「`config validate` を実行しない運用者には何も検出されない」。**`--offline` は検査できない**（プラグインに聞けないため）。

現時点で存在する追加プロパティ:

| キー | 所有 | 意味 |
|---|---|---|
| `publish` | slack | `draft`（承認フロー、既定）/ `direct`（承認なしで即投稿）。#548 / [ADR-0057](/decisions/adr-0057-per-workflow-publish-and-cleanup.md)。読めない値は**起動時エラー**（承認ゲートを外したつもりのタイポが黙らない） |

### `reaction` — 絵文字でワークフローを選ぶ（#396）

```toml
[[projects]]
name = "slack"          # domain を持たないソースもエントリが要る（#626）
source = "slack"

[[workflows]]
name = "slack-implement"
projects = ["slack"]
trigger = { reaction = "hammer" }     # :hammer: を本人が付けたら実装タスク
profile = "implement"
agent = "herdr"

[[workflows]]
name = "slack-reply"                  # メンション（順序は無関係）
projects = ["slack"]
trigger = { mention = true }
profile = "answer"
agent = "herdr"
```

- 絵文字名は Slack が報告する形（コロン無し）の**文字列**。`":eyes:"` と書いても剥がされる。👀 は `eyes`、👁 は `eye` で別物
- **同一絵文字を 2 つの workflow に書くと `CONFIG_INVALID`**。first-match で片方が黙って勝つのを許さない
- **`mention = true` の workflow が 2 つあっても `CONFIG_INVALID`**（#554）。同じ理由
- 本人限定の不変条件は不変（他人のリアクションでは起動しない、→ [ADR-0025](/decisions/adr-0025-reaction-task-trigger.md)）

#### `from_bot` — その絵文字を bot 投稿にも効かせる（[ADR-0079](/decisions/adr-0079-reaction-on-bot-posts.md)）

```toml
[[workflows]]
name = "pr-approval-review"
projects = ["slack"]
trigger = { reaction = "mag", from_bot = ["B0123ABC"] }
profile = "implement"
agent = "herdr"
```

既定（キー無し）は**人間の投稿のみ**で、これはこのキーができる前の全トリガの挙動と同じである。`from_bot` に書いた `bot_id` の投稿に限り、その絵文字を付けてタスクにできるようになる。

- **起動のジェスチャは本人のリアクションのまま**である。許可した bot が投稿しただけでは何も起きない（[ADR-0025](/decisions/adr-0025-reaction-task-trigger.md) 決定 1 は不変）。広がるのは「何に向けて付けられるか」だけ
- 照合するのは投稿に付く `bot_id`（`B…`）で、アプリ名でもチャンネルでもない。**チャンネル単位の許可にしなかった**のは、それだとそのチャンネルに居る全 bot を許すことになるため。本文のパターン照合にしないのは、本文を書くのが投稿者側だから
- **`from_bot` が効くのは投稿者の判定だけで、イベント種別には効かない。** 許可した bot の投稿でも `message_changed`（編集）は従来どおり落ちる。通るのは `bot_message` か subtype 無しのみ
- bot 投稿は `user` を持たないので、pane に出る送信者名は `bot_id` そのものになる（表示名の解決はしない）
- **グローバル設定にしていない。** `[slack]` に 1 本置くと既存の全絵文字がその bot へ一斉に開き、1 つ自動化の入口を足しただけで手持ちの絵文字の意味が変わる
- `reaction` を伴わない `from_bot`、および `channel`（監視トリガ）との併記は `initialize` が `CONFIG_INVALID` で弾く。**どちらも有効キーの組み合わせなので未知キー検査では捕まらず**、放置すると「bot を許可したのに無反応」として現れる。空配列 `[]`、および **`B…` の形をしていない値**（`U…` のユーザー id、アプリの表示名）も同じ理由で拒否する —— どれも文字列としては正しいので通ってしまい、その後どの `bot_id` とも一致しないまま黙って効かなくなる
- **チャンネル監視経路は変わらない。** bot 投稿は一切タスクにならない。メンション経路は `from_bot` と無関係に、自アプリ以外の bot のメンションをすべてタスクにする（[ADR-0109](/decisions/adr-0109-slack-bot-mentions.md)）

**定義順の危険は #554 で消えた。** 以前は「リアクション workflow を catch-all より前に書け」という制約があり、後ろに置くと絵文字が無反応になった。これは Orchestrator が 1 本のリストを first-match していたことに由来する。今は Slack プラグインが判定し、**メンションとリアクションは別のイベント経路**なので、順序で隠れることがない。`reaction` の値が文字列でないときの「逆方向に 2 つ壊れる」状態も同様に消えた —— core にはもう `reaction` という語彙が無い。

## `initial_prompt` — ワークフローごとの前置き指示（#415）

```toml
[[workflows]]
name = "github-design"
projects = ["tomo-prj"]
trigger = { status = "Design" }
profile = "design"
agent = "herdr"
on_success = { status = "Design Review" }
initial_prompt = "/grill-me スキルを使用して、詳細設計を行ってください"
```

これ以前、エージェントへの追加指示は **Slack ソースの `reply_instructions` / `implement_instructions` しか手段が無く**、GitHub / Notion ソースには存在しなかった。しかもソース単位でワークフロー単位ではなかった。`initial_prompt` はその穴を、プラグインに手を入れずに塞ぐ。

| 性質 | 内容 |
|---|---|
| **可視** | pane に見える形で入る。タスクの進め方を丸ごと変えうる指示なので、後から「なぜこの動きをしたのか」を追えるようにする。不可視の `TOTSUKA_PROMPT_CONTEXT` は「requester に届く成果物に混ぜたくないもの」専用で、中身は変えていない |
| **先頭** | タスク本文の**前**に置かれる（`{initial_prompt}\n\n{従来の extra_context}`）。位置に選択肢は無く、herdr が `{extra_context}\n\n---\n{task_body}` を組み立てる |
| **新規会話のみ** | resume ディスパッチ（スレッド返信・retry の会話継続）では入らない。`/grill-me` のような**開始宣言**は 3 ターン目に再入力されるとスキルが再起動して文脈を壊す。resume 非対応ツールは毎回が新規会話なので毎回入る（正しい） |
| **リテラル** | `template::render` を通さない。`{` はそのまま書ける（JSON 例・コード断片） |
| **未設定なら現状と同一** | 空文字列・空白のみは「未設定」と同じ扱いで無言で無視。設定していないワークフローの `extra_context` はバイト同一 |

**無人ハングは設定した運用者の責任。** `AskUserQuestion` のように人間へ問いかけるツールを使わせる指示を書くと、無人 pane では Stop すら発火せず（ツール応答待ちで停止）、`timeout_secs` を書いていればそこで Escalated になり、書いていなければ（既定 `0`）止まったままになる。core は但し書きを自動で足さない — 足すと `initial_prompt` に書いた内容と矛盾する指示が混ざりうるため。

`rubric`（下記）とは**別レイヤ**。あちらは llm 検収の判定条件の置換で、プレースホルダ検査に照らして厳格に検証される。`initial_prompt` は指示の上乗せで、置換対象が存在せず、送り先も違う。

## `profile` — 5 原型（#394、[ADR-0033](/decisions/adr-0033-workflow-profile.md)。`unattended` は #918）

`mode` / `output` / `verification` の噛み合う組み合わせに名前を付けたもの。解決テーブルは Rust 固定で、設定側からは原型名を選ぶだけになる（deny セットのような権限に関わる決定を設定文字列から到達可能にしないため — [ADR-0023](/decisions/adr-0023-configurable-prompt-surface.md) と同じ理由）。

| profile | mode | output | verification | 想定用途 |
|---|---|---|---|---|
| `answer` | `plan` | `source` | `llm` | 質問に答え、ソースへ返信する |
| `triage` | `plan` | `source` | `llm` | 依頼を GitHub / Notion へ起票する |
| `design` | `plan` | `none` | `llm` | 詳細設計を issue コメント / ページへ書く |
| `implement` | `implement` | `none` | `llm` | 実装して PR を出す |
| `unattended` | `implement` | `none` | `llm` | **pane に誰も居ない**前提で最後まで走る（routine など）。完了の人間承認を待たず、`AskUserQuestion` だけを deny し、成果物 URL も要求しない（[ADR-0117](/decisions/adr-0117-routines.md)） |

```toml
[[workflows]]
name = "gh-design"
projects = ["tomo-prj"]
trigger = { status = "設計待ち" }
profile = "design"
agent = "herdr"
on_success = { status = "設計済み" }
```

併用の規則:

| 構成 | 結果 |
|---|---|
| `profile` + `mode` / `verification` | **エラー**。profile が決める値なので、書くと「生きて見える死んだ設定」が残る |
| `profile` + `output` | **可**。`output` が profile の値に勝つ。権限ではなく配線先の選択なので上書きを許している（Slack 起点の implement が PR URL をスレッドへ返すのに要る） |
| `profile` 無し + `mode` / `output` の欠落 | **エラー**。`profile` を書くか、両方を明示するか |
| `profile` + `rubric` / `tool` / `timeout_secs` / `on_start` / `on_success` / `on_failure` | 可 |
| ボードに存在しない `status` を名指す | **エラー**（#626）。`trigger.status` と `on_start` / `on_success` / `on_failure`、および `[[projects]].triage_status` を、名指した各 domain の実際の option と突き合わせる。**`config validate` のオンライン部と `doctor` だけ**で走り、`initialize` では落とさない（ボードから列を 1 つ消しただけで無関係なワークフローまで止めないため）。ネットワークが要るので **`--offline` では走らない**。検査するのは workflow が名指した domain だけで、1 domain 1 クエリ。列の値を名指すキーのうち `in_progress_statuses` は対象外である（`[github]` / `[notion]` の全 domain 共通なので、あるボードに無い値が正しく存在しうる）。**この検査が無いと、綴り違いは「無言で 0 件」のまま残る** —— `projects` で走査範囲を絞っても、存在しない列名は「一致しない」だけで、エラーも警告もログも出ない |
| 存在しない `on_*.labels` のラベルを名指す | **エラー**（ADR-0108）。付ける側も外す側も、workflow が名指したボードに紐づく各 `[[repositories]]` で存在を確かめる（綴り違いの `-name` は何にも一致せず黙って成功するので、`+name` と同じだけ危ない）。走るのは status の検査と同じく **`config validate` のオンライン部と `doctor` だけ**。`[[repositories]]` は owner を持たないので**ボードの owner の下**で探し、見つからないリポジトリは検査できなかったとして**警告**にする（ボードと owner が違うリポジトリでは設定が正しくてもそうなる） |
| `status`（`on_start` / `on_success` / `on_failure`）が作る**列の閉路** | **エラー**（#556 → #565 で一般化）。列を節点・書き戻しを辺とするグラフに閉路があると、**人間が 1 人も挟まらないまま永久に再実行され続ける**（毎周エージェントが起動して実費が出る）。自分のトリガー列へ書き戻す構成はその長さ 1 の場合。エラー文は実際の経路を名指しする。直し方は「どのワークフローもトリガーにしていない列を 1 hop 挟む」（人がそこからカードを動かす）。検査は**同一 `[[projects]]` エントリ内・字面の一致のみ** — 列名がたまたま同じだけの別のボードは閉路ではなく、グラフが domain ごとに分かれている（#626、[ADR-0069](/decisions/adr-0069-workflow-projects.md)）。**#626 より前はこの分割が `source` 単位で、同一プラグインの 2 枚のボードは同じ節点になっていた** —— ボード A の `Done` とボード B の `Done` が繋がり、走らない閉路が報告されえた。ボード跨ぎのカード移動は人間が動かすので毎周人手が要り、この検査の対象ではない。`projects` に複数書いた workflow は各 domain に辺を張るが、報告は 1 グループ 1 件で（直す構造は 1 つなので）、メッセージが到達したボードを名指す |

`profile` は必須ではない。5 原型で表せない組み合わせ（例: `verification = "human"` — 5 原型はいずれも `llm` に解決する）は明示記法で書く。ただし**明示記法には permissions ブロックが入らない**（`permissions.defaultMode = "auto"` も deny も無い）ので、claude の pane は既定の許可プロンプトで止まりうる。無人で走らせるなら `unattended` を使う。

**ロールバック時の注意**: `profile` を書いた config は旧バイナリでは未知キーとして**パースエラー**になる。totsuka を前のバージョンへ戻すときは config も戻すこと。

**profile が追加で決めるもの**（#394 の時点では mode/output/verification だけだった）:

| 追加された挙動 | 対象 profile | issue |
|---|---|---|
| claude の `--settings` へ `permissions.deny` を注入 | answer / triage / design（unattended は `AskUserQuestion` だけ、#918） | #395 |
| `Bash` を**ツールごと** deny（コマンドを 1 つも実行できない） | answer | #410 |
| claude の `--permission-mode plan` を**渡さない** | answer / triage / design | #410 / #409 |
| worktree がブランチ上にあったら**成功として扱わず失敗**させる（走行中の検知では pane も閉じる） | answer / triage / design | #409 / #410 |
| claude の `--settings` へ `permissions.defaultMode = "auto"` を注入 | 全 profile | #420 |
| ソースプラグインへ `instructions_kind` を伝え、書き込み先の指示を出させる | triage / design / implement | #398 |
| 検収 rubric を「成果物 URL の実在」に差し替え | triage | #398（design / implement は #440 で下記の承認検収へ移行） |
| 完了自己申告の指示を「先に NEEDS_INPUT で人間に確認を求め、pane 上の明示承認後にのみ COMPLETED」版に差し替え | design / implement | #440 |
| 検収 rubric を「人間が会話上で完了を明示承認済みか」に差し替え | design / implement | #440 |
| ソースプラグインへ `task_id_prefix` を伝え、会話とは別 ID のタスクを立てさせる | implement (`impl:`) / triage (`books:`) | #397 |
| 必要な外部ツール（`gh`）の不在を dispatch 前に検知して待機させる | implement | #399 |

### design / implement の完了は人間が pane 上で承認する（#440）

`design` / `implement` は attended pane（人間が pane を見ている）前提の profile で、**完了の最終判断は人間が行う**（[ADR-0043](/decisions/adr-0043-human-approved-completion.md)）。エージェントへの完了自己申告の指示が差し替わり、次の流れになる:

1. エージェントは作業を終えたと思ったら `COMPLETED` を**出さず**、内容を要約して確認を求め、`NEEDS_INPUT reason="awaiting completion confirmation"` で停止する。**この reason は運用者の目に届く** — `WaitingInput` の通知本文としてそのまま Slack へ出る
2. totsuka はタスクを `waiting_input` に park する（D-03 掃引対象外・notifier 通知 — 従来動作。並列 slot は保持する → [ADR-0093](/decisions/adr-0093-waiting-holds-slot.md)）
3. 人間が pane 上で明示的に承認すると、エージェントが `COMPLETED` を出して終端する

llm 検収の rubric も「この完了申告より前の会話で人間が明示的に承認しているか」の条件に差し替わる。ジャッジはセッション内で会話を見られるので、**確認を飛ばして COMPLETED を出したエージェントは、マーカー欠落を止めるのと同じ層でブロックされる**。確認依頼の停止自体は NEEDS_INPUT なので non-claim 枝（#389）を満たし、ブロックされない。

長い自走中の誤エスカレートを避けたい attended workflow は `timeout_secs` を書かない（既定 `0` = D-03 掃引のオプトアウト、#439 / [ADR-0042](/decisions/adr-0042-timeout-zero-opt-out.md) / [ADR-0086](/decisions/adr-0086-timeout-default-off.md)）。

既知の制限: `WaitingInput` 中の 2 回目の NEEDS_INPUT（修正指示 → 再確認）は冪等 no-op で**再通知が飛ばない**。attended pane では人間が会話の当事者なので実害は小さい（質問ツール経路は下記のとおり #487 で解消）。

#### 訊き方は質問ツールの選択 UI（#487）

上の流れの「確認を求める」部分は、ツールに native の質問ツールがあればそれを使う（[ADR-0050](/decisions/adr-0050-question-tool-asking.md)）:

- **claude**: `AskUserQuestion`（単一選択ピッカー。「Approve completion / Request changes」等）。ダイアログ待機中はターンが終わらず `NEEDS_INPUT` が届かないため、design / implement の `--settings` にだけ描画される PreToolUse フック（`on-ask-user-question.sh`）が `QuestionPending` イベントを送り、totsuka はそれで従来どおり `waiting_input` へ park する（通知本文は質問文の要約）
- **opencode**: native の `question` ツール（同じ指示がプラグインの `context` フックで不可視に届く、[ADR-0107](/decisions/adr-0107-opencode-hook-parity.md)）。`totsuka-opencode.js` が質問のフォーム（`form.created`）を受けて同じ `QuestionPending` を送る。ダイアログ待機中はターン終了イベントが来ないので、UNKNOWN の誤判定も起きない（opencode v2、[ADR-0105](/decisions/adr-0105-opencode-v2-plugin.md)）
- **codex**: 質問ツールが Default mode に無い（`request_user_input` は Plan Mode 限定）ため従来どおり `NEEDS_INPUT` で停止するが、選択肢を**番号付きリスト**で提示し、人間は番号 1 文字で回答できる

質問ツールが使えない・失敗した場合のフォールバックは常に「番号付きリスト + `NEEDS_INPUT`」で、プロンプト自体に含まれている。park 中に**新しい**質問が来た場合、質問経路では再通知される（NEEDS_INPUT 経路の既知の制限を解消）。

### 成果物 URL 検収の落とし穴（#398）

`triage` の検収 rubric は「最終メッセージに成果物（issue コメント / Notion ページ / PR）の URL が実際に含まれているか」を条件にする。この profile は `result/publish` を通らないので、**この URL が「成果物がどこかに存在する」ことを Orchestrator が知る唯一の経路**である（`design` / `implement` も #440 までは同じ URL 検収だったが、人間承認検収へ移行した — 人間が成果物を見て承認しているのに URL を要求し直すのは二重検収になるため）。

rubric の優先順位（強い順）: `[[workflows]].rubric` > **profile の既定**（triage = URL 検収 #398、design / implement = 承認検収 #440）> 汎用既定。

**#465 より前は、この上にグローバルな段があった。** `[prompts].verification_rubric` を設定済みの構成は `triage` workflow でも URL 検収にならず、`[prompts].marker_self_report` を設定済みだと `design` / `implement` が確認プロトコルにならなかった。症状はどちらも「投稿していない設計を『書いた』と申告したタスクが通る」方向 — つまり検収が緩くなる方向 — なので、梯子の順序を入れ替えるのではなく**グローバルな段そのものを削除**した。今この既定に勝てるのは同じワークフローの `rubric` だけである。

### 外部ツールの未整備で待機する（#399）

`profile = "implement"` のタスクは PR を作るので `gh` が要る。**未整備なら dispatch されず `Queued` のまま待機**し、通知が一度出る。整備すれば数分以内（検査結果のキャッシュ TTL）に自分で流れ出すので、操作は不要。

通知は流れて消えるので、`totsuka status` にも待機理由が出る（#407、[ADR-0037](/decisions/adr-0037-task-notes-in-the-event-log.md)）:

```text
not starting yet:
  task 12 (2026-08-11T09:00:00Z): gh unavailable in the orchestrator's environment → …
```

`--json` では該当タスクの `wait_reason`（`kind` / `since` / `message`）に入る。待機していないタスクにはキーごと出ない。**表示は Orchestrator が記録した内容で、`totsuka status` はツールを再検査しない** — status はオペレータのシェルで走るので、そこで `gh` が見えても Orchestrator から見えているとは限らないため。表示は dispatch できた時点で自動的に消えるが、**`totsuka run` が止まっている間に環境を直しても消えない**（次に `run` が回ったときに消える）。

`totsuka doctor` に `agent-tool:gh` の行が出る（必要とする workflow がある構成でのみ）。

**この検査は間違うことがある。** 判定は totsuka のプロセスで走り、エージェントは pane（`.zshenv` / mise が効いた環境）で走るので、**pane からしか `gh` が見えない構成では「無い」と判定されます**。そのため:

- doctor は `fail` ではなく **`warn`**（exit code を動かさない）
- dispatch は失敗させず**待機**（偽陰性でもタスクは消えない）

心当たりがあればこの警告は無視して構いません。

**検査しない範囲**: `triage` / `design` も外部へ書きますが、**どこへ**書くか（GitHub の `gh` か Notion MCP か）は source 依存で、totsuka はプラグインのインスタンス名からそれを判別できません。推測して誤ると動いたはずのタスクを止めるので、検査しません。doctor はその旨を `agent-tool:external-write` の skip 行で明示します。

**検査は「設定してあるか」だけ**で、`gh auth status` は実行しません（dispatch 経路にネットワーク呼び出しを持ち込まないため）。期限切れトークンは通ってしまい、従来どおり pane で失敗します。

### リアクションで実装タスクを起こす（#397）

Slack の「質問 → 方針決定 → 実装」は、**実行中タスクの権限を広げるのではなく、本人のリアクションで別タスクを起こす**。

```toml
[[workflows]]
name = "slack-implement"
projects = ["slack"]
trigger = { reaction = "hammer" }
profile = "implement"
output = "source"                 # PR の URL をスレッドへ返すため（profile 既定は none）
agent = "herdr"

[[workflows]]
name = "slack-reply"              # メンション（順序は無関係）
projects = ["slack"]
trigger = { mention = true }
profile = "answer"
agent = "herdr"
```

- タスク ID は `impl:{channel}:{反応したメッセージの ts}`。スレッドの `answer` タスク（`{channel}:{thread_ts}`）と衝突しない
- **文脈のスコープは反応した位置で決まる**: スレッドの先頭（またはスレッド外の単独メッセージ）→ **スレッド全会話**、スレッド内の返信 1 つ → **そのメッセージのみ**
- リポジトリは会話から継承する（`answer` タスクが解決済みならそれを使い、LLM 呼び出しもピッカーも走らない）
- 報告は**承認ゲートを通る**。実装報告こそ誤送信の影響が大きい

**制限**: 親リアクションはスレッド全体を文脈にするが、`conversations.replies` の取得は **200 件でクランプ**している。それを超えるスレッドは古い方から欠ける（ページング未実装）。

**注意**: `answer` タスクが実行中のうちに `:hammer:` を付けると 2 つのタスクが並走する。別 worktree なので壊れないが、「方針が決まる前に実装が始まる」ことになる。

### ソースプラグインの `[prompts]`（#398）

`[github.prompts]` / `[notion.prompts]` が増えた。profile が `instructions_kind` を伝えたときに、そのプラグインがタスクへ載せる書き込み先の指示文。

| キー | 使われるとき | プレースホルダ |
|---|---|---|
| `triage_instructions` | `profile = "triage"` | github: `{issue_number}` `{repo}` / notion: `{page_url}` `{title}` |
| `design_instructions` | `profile = "design"` | 同上 |
| `implement_instructions` | `profile = "implement"` | 同上 |
| `design_pr_instructions` | `profile = "design"` で、タスクが **PR** のとき（github のみ、#734） | `{pr_number}` `{repo}` |
| `implement_pr_instructions` | `profile = "implement"` で、タスクが **PR** のとき（github のみ、#734） | `{pr_number}` `{repo}` |

いずれも省略可（埋め込みの既定を使う）。**profile を使わない構成ではこのキー群は一切使われず、タスクの `instructions` は従来どおり空**になる。

Slack ソースは同じ `instructions_kind` を読んで自前の 3 キー（`reply_instructions` / `implement_instructions` / `triage_instructions`）から選ぶ（#450）。**選択は kind であって task-id 接頭辞ではない** — `triage` と `implement` は**どちらも接頭辞を持つ**（`books` / `impl`）ので、接頭辞で分岐すると triage のタスクに実装指示が渡る。kind が不明・不在のときは成果物を推測せず `reply_instructions` に縮退する。

**`profile = "design"` を Slack ソースに書くと何も起きない。** `design` は現行コアが送る kind だが Slack プラグインは対応する指示文を持たず、しかも `design` の `output` は `none` なので下書きも publish されない — 返信案の指示を受けたエージェントが動いて、結果がどこにも出ない。設定は検証を通ってしまうので、プラグインは `initialize` 後の dispatch 時に警告ログを出す（#450）。Slack 起点で起票させたいなら `triage` を使う。

**組み込みの既定文は英語で、言語を名指ししない**（[ADR-0054](/decisions/adr-0054-prompt-language-policy.md)）。
成果物の言語は「スレッド / 元 issue / 元ページと同じ言語で書け」という規則でエージェントに決めさせている。
自分で上書きするときも**言語名を書かないほうがよい** — 書くと、エージェント側の設定と元メッセージの言語の
両方を上書きすることになる。特定の言語を強制したいときだけ明示する。

なお `[slack]` の `body_template` などタスク**本文**のラベルは日本語のままである。
ペインでそれを読むのは人間だからで、指示文（英語）とは別の判断になっている。

展開はシングルパス — issue タイトルや Notion ページ名は他人が書ける内容なので、そこに書かれた `{placeholder}` は文字列として挿入されるだけで指示にはならない。

## `mode = "plan"` は git を構造的には止めない（#378）

F-82 は plan を「worktree は作るが push・PR は行わない」モードとして定義しており、
実装も `--permission-mode plan` / `--sandbox read-only` / `bash: deny` がそれを担保する前提で
書かれてきた。**実機ではその前提が破れた** — plan モードのタスクがブランチを切り、コミットし、
push し、PR まで作成した。対象リポジトリの `CLAUDE.md` が「終わったら push して PR を作れ」と
指示していたためである。**claude の `--permission-mode plan` に至っては、`permissionMode` が
`plan` のままファイルが書かれた実測がある**（#410）ので、書き込みを止める機構として数えないこと。

**素の `mode = "plan"`（profile 無し）は今も検出だけ**である。worktree にブランチが現れると
`run` が警告を出す（ブランチ名つき）。既存の構成がアップグレードで黙って厳しくならないよう、
ここは意図的に警告のままにしてある。

**profile を書いた workflow は失敗する**（#409、[ADR-0036](/decisions/adr-0036-read-only-violation-fails-the-task.md)）。なお **read-only profile の read-only 性は保証ではない**（[ADR-0045](/decisions/adr-0045-read-only-is-not-guaranteed.md)）— OS レベルで封じるサンドボックスは実現可能と実測済みだが、実装しないと決めた。`cat >` でのファイル書き込みや `&&`・パイプを挟んだ git/gh は deny を素通りする。
read-only profile（answer / triage / design）のタスクの worktree がブランチ上にあると、成果物を
公開せず `fail_publish` で失敗し、worktree とコミットは調査用に保持される。**これは防止ではない** —
ブランチがある時点で push は済んでいるかもしれず取り返せない。失敗させることで「黙って成功」を
避けているだけである。復帰するには worktree を detach してから `totsuka task retry`（そのままの
retry は同じ検査で再び落ちる）か、`totsuka task cancel`。

副作用の無いモードとして plan を選ぶ場合は、いずれにせよ**対象リポジトリの規約に
push / PR を指示する記述が無いか**を確認すること。

# `[tools.{name}]`（AI ツールレジストリ、#196）

pane 内で起動する AI ツール CLI の定義。`{name}` は `default_tool` / `[[repositories]].tool` / `[[workflows]].tool` から参照する任意の名前。組み込み既定として `claude` / `codex`（#196 Phase 2）/ `opencode`（#196 Phase 3）が常に存在し、同名エントリで上書きできる。同一 kind の別プロファイル（例 `claude-fast`）も定義可能。**全 kind が dispatch 可能**（アダプタ無し kind の validate 拒否は将来の kind 追加に備えて残置）。

`kind = "codex"` の利用には一回きりのセットアップ（hooks trust・対象リポジトリ trust）が必要 → [Codex ツールのセットアップと hooks trust 運用](/operations/codex-tool-setup.md)。`kind = "opencode"` はアセット自動配置のみで trust 不要だが縮退が多い → [OpenCode ツールのセットアップと運用](/operations/opencode-tool-setup.md)。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `kind` | enum | 必須 | アダプタ種別: `claude` / `codex` / `opencode`。argv 組立と完了検知方式を決める |
| `command` | string? | kind 名 | 空白区切りのコマンドライン。先頭 = プログラム、残り = 基本引数（例 `"claude --model haiku"`） |
| `mode_args` | string[]? | kind 既定 | implement モードで追加する引数（codex 既定: `["--sandbox", "workspace-write", "--ask-for-approval", "never"]`、opencode 既定: `["--auto"]`、claude 既定: なし） |
| `plan_args` | string[]? | kind 既定 | plan モードで追加する引数（claude 既定: `["--permission-mode", "plan"]`、codex 既定: `["--sandbox", "read-only", "--ask-for-approval", "never"]` — plan permission mode 不在の縮退、opencode 既定: `["--agent", "totsuka-plan", "--auto"]` — 全 deny の plan エージェント）。opencode は `mode_args` / `plan_args` の値によらず（その前に）`--standalone` が必ず付く（v2 の共有サーバーには pane の env が届かず完了検知が止まるため、[ADR-0105](/decisions/adr-0105-opencode-v2-plugin.md)） |
| `env_file` | string? | なし | `KEY=value` を並べたファイル。値はこの tool が起動するエージェントの環境変数に加わる（#744、下記）。`~` / `${VAR}` を展開した結果が絶対パスであること |

kind ごとの argv 組立の差分: claude はフック設定を `--settings <path>` で受け、resume は `--resume <id>` フラグ。codex はフックがグローバル登録（`~/.codex/hooks.json`、`TOTSUKA_*` env でゲート）のため `--settings` 相当は付かず、resume は `resume <id>` **サブコマンド**（基本引数の直後・モード引数の前に挿入）。 opencode もグローバル配置の JS プラグイン（env ゲート）で完了検知するため `--settings` 相当は無く、resume は `-s <id>` フラグ。タスク指示 + マーカー規約は、opencode でもプラグインの `context` フックがシステムプロンプトへ足すので pane には見えない（[ADR-0107](/decisions/adr-0107-opencode-hook-parity.md)）。

## モデルと推論強度の指定

**`[tools.{name}]` に `model` / `effort` の専用キーは無い。** 受け付けるのは上表の 5 キーだけで、`ToolConfig` は `deny_unknown_fields` なので書くと設定のパース時点で落ちる:

```text
unknown field `model`, expected one of `kind`, `command`, `mode_args`, `plan_args`, `env_file`
```

モデルと推論強度は、**ツール CLI 自身のフラグとして `command` に書く**。

```toml
[tools.claude-fast]
kind = "claude"
command = "claude --model haiku --effort low"

[tools.claude-deep]
kind = "claude"
command = "claude --model opus --effort high"
```

綴りは totsuka の抽象ではなく**ツール CLI のもの**なので kind ごとに違う。以下は実測（claude 2.1.233 / codex 0.145.0 / opencode 1.18.4）。**totsuka が起動するのは対話 CLI**（`command` 既定は kind 名そのもの）なので、非対話サブコマンド（`codex exec` / `opencode run`）にしか無いフラグは使えない。

| kind | モデル | 推論強度 |
|---|---|---|
| claude | `--model <alias\|full-name>` | `--effort <low\|medium\|high\|xhigh\|max>` |
| codex | `-m, --model <MODEL>` | `-c model_reasoning_effort=<value>`（専用フラグは無い） |
| opencode | `-m, --model <provider/model>` | **対話 CLI では指定できない**（下記） |

codex の `model_reasoning_effort` は `-c` による設定上書きなので、**CLI 側は値を検証しない**。不正な値でも起動は通り、最初のリクエストで API がエラーを返す（実測: `bogusvalue` を渡すと `Supported values are: 'none', 'minimal', 'low', 'medium', 'high', 'xhigh', and 'max'.`）。

opencode の推論強度は `--variant` だが、**これは `opencode run`（非対話）のフラグで、totsuka が起動する対話 TUI には無い**。代わりに opencode 側の `opencode.json` でエージェントに `variant` を設定することになるが、公式スキーマはこれを「そのエージェントに**設定されたモデルを使うときにのみ**適用される」と定義しているため、`command` に `-m` を書くと効かない可能性がある（未実測）。モデルと variant は片方だけ totsuka 側に置かず、どちらで指定するかを揃えること。

### workflow ごとに切り替える

ツール解決は workflow ピン > repo 既定 > `default_tool` > 組み込み `claude` の順（後述）なので、レジストリに複数のプロファイルを置いて `[[workflows]].tool` で選ぶ:

```toml
[[workflows]]
name = "triage"
tool = "claude-fast"

[[workflows]]
name = "implement"
tool = "claude-deep"
```

### `mode_args` / `plan_args` には書かない

この 2 つは kind 既定を**丸ごと置き換える**（後述）。`plan_args = ["--effort", "low"]` と書くと claude 既定の `["--permission-mode", "plan"]` が消え、plan モードの構造的な境界が外れる。モードに依らない起動オプションは `command` 側に置くこと。

### `command` はシェルではない

`command` は `split_whitespace()` で分割されるだけで、シェル的なクォートは解釈されない。したがって**空白を含む単一引数は `command` に書けない**。必要な場合は配列である `mode_args` / `plan_args` を使うことになるが、その場合は上記のとおり kind 既定を自分で書き足す必要がある。

## 環境変数を渡す（`env_file`、#744）

エージェントのプロセスを起動するのは herdr / orca / Rex のサーバーで、totsuka ではない。そのため `op run -- totsuka run` としても、totsuka 自身の環境はエージェントに届かない。エージェントに渡したい環境変数（API キー、コミット署名の `GIT_CONFIG_*` など）は `env_file` に書く。手元で `op run --env-file=… -- claude` に渡しているファイルを、そのまま指せる:

```toml
[tools.claude-opus]
kind = "claude"
command = "claude --model opus"
env_file = "~/.claude/.env.tpl"
```

- **書式**: `KEY=value` の行、`#` で始まるコメント行、空行。値の両端の `"…"` / `'…'` は 1 組だけ外す（エスケープも展開もしない）。行末コメントは無い（`#` 以降も値になる）
- **拒否する書式**（黙って読み飛ばさず、行番号付きのエラーにする）: `export ` の接頭辞、複数行の値（閉じないクォート）、`op run` のテンプレート（`{{ … }}`）、重複キー、`[A-Za-z_][A-Za-z0-9_]*` に合わないキー名、**`TOTSUKA_` で始まる名前**（totsuka の予約）。エラーの文言に値は出さない
- **値の解決**: 他の `*_ref` と同じ。`op://` / `keychain:` / `cmd:` / `bw:` はそれぞれのストアから取り、それ以外はリテラルで、その中の `${VAR}` は展開される（未定義の変数はエラー）。そのため `${` という文字の並びそのものは値に書けない（`$` 単独や `$VAR` はそのまま残る）
- **`op run` との違い**: `op run` は `op://` だけを参照として扱う。totsuka は `keychain:` / `cmd:` / `bw:` で始まる値も解決し、リテラル値の `${VAR}` も展開する。同じファイルを両方に読ませるなら、これらで始まるリテラル値を書かないこと
- **タイミング**: `totsuka run` の起動時に 1 回だけ、プラグインを起動する前に、`env_file` を持つ `[tools]` エントリ**すべて**を解決する（ワークフローから参照されていない tool も含む。同じファイルは 1 回だけ読む）。1Password の承認は、既存の `op://`（hook のトークンなど）と同じ起動時の 1 回で済み、エージェントの起動時には呼ばない。1 つでも解決できなければ `totsuka run` は起動しない。値は run のプロセスが持ち続け、途中で読み直さない — **ファイルや 1Password の値を変えたら `totsuka run` を再起動する**。`--dry-run` では解決しない
- **受け渡し**: 解決した値は、その tool で起動するエージェントの `ToolLaunchSpec.env` に、hook の有無にかかわらず入る。herdr は API の `env` パラメータで、orca と rex は FIFO で渡すので（[ADR-0089](/decisions/adr-0089-orca-env-fifo.md)）、どれも端末の画面には出ない（Rex の `--env` は端末と一緒に保存されるので使わない、[ADR-0122](/decisions/adr-0122-rex-agent-ide.md)）
- **`totsuka doctor`**: 非対話を保つため**何も解決しない**。ファイルの存在、書式、参照の形、`TOTSUKA_` との衝突だけを `tool-env-file` として検査する
- ファイルのパーミッションは検査しない（普通は参照しか書かれていない）
- 残る制約: 解決した値は `totsuka run` のメモリに残る。エージェントの起動とは別の場所で 1Password を呼ぶもの（1Password の SSH エージェントによるコミット署名、orca の端末で読まれる rc の中の `op` など）は、この設定では止まらない

判断の経緯は [ADR-0090](/decisions/adr-0090-tools-env-file.md)。

## 承認プロンプトで止まらないこと（#420）

**pane には答える人が居ない**ので、3 ツールとも「人間に確認を求めない」設定で起動する。綴りはツールごとに違うが、意図は同じである。

| ツール | 綴り | どこで |
|---|---|---|
| claude | `permissions.defaultMode = "auto"` | `--settings` のファイル（profile がある workflow のみ） |
| codex | `--ask-for-approval never` | plan / implement 両方の既定 argv |
| opencode | `--auto` | plan / implement 両方の既定 argv |

**これは「エージェントにできることを広げる」設定ではない。** 境界はそれぞれ別の機構が持っており、この設定はそれを緩めない:

- claude の `deny` は**どの permission mode でも適用される**ので、profile の deny セットは `auto` でも同じ強さで効く
- codex の `--sandbox` は承認ポリシーとは**別のフラグ**である（両方まとめて捨てる `--dangerously-bypass-approvals-and-sandbox` が第 3 のフラグとして存在するのが、独立している証拠）
- opencode の `--auto` は CLI 自身が「**explicitly denied を除いて**自動承認する」と説明しており、plan エージェント `totsuka-plan` の `edit/bash/task: deny` はそのまま残る

変わるのは、**境界が拒否しないもの**に対して人間に聞くかどうかだけである。

放っておくとどうなるかは実測してある: 何も設定していないマシンの claude は `default`（CLI 表示は `manual`）で起動し、allowlist に無い Bash コマンドの手前で `Do you want to proceed?` を出したまま動かなくなる。codex は `on-request`（モデルが必要と判断したら聞く）、opencode は `doom_loop` / `external_directory` が `ask` である。

`mode_args` / `plan_args` を明示すると**既定を丸ごと置き換える**ので、これらのフラグも消える。無人で回すなら自分で書き足すこと。

ツール解決はディスパッチ時に workflow ピン > repo 既定 > `default_tool` > 組み込み `claude` の順。解決結果は core が完全な argv/env（`ToolLaunchSpec`）へ組み立てて agent プラグインに渡す。かつて後方互換フォールバックだった herdr.toml の `agent_command` / `plan_args` は、**プロトコル 0.4.0 で削除済み**（#411、[ADR-0034](/decisions/adr-0034-protocol-0-4-0-removals.md)）。`deny_unknown_fields` なので**残っていると `initialize` が `CONFIG_INVALID`** になり、`removed_keys_in` がキー名と代替を名指しする。

# プロンプト文（組み込み、#314 → #465）

claude / codex / opencode に差し込むプロンプト文は
`crates/orchestrator-core/src/prompts/defaults.toml` にバイナリ埋め込みされており、
**設定から上書きできない**。上書きできるのは llm 検収の判定基準文だけで、綴りは
`[[workflows]].rubric` である。

`[prompts]`（グローバル 8 キー）と `[[workflows]].prompts`（7 キー）は #314 で入り
[#465](https://github.com/tomoya-k31/totsuka/issues/465) で削除された
（[ADR-0023 の Amendment](/decisions/adr-0023-configurable-prompt-surface.md)）。
理由は 2 つ:

- **グローバルなキーを 1 つ書くだけで、後から入った profile の検収が黙って無効化された。**
  `[prompts].verification_rubric` を設定していると `triage` が URL 検収にならず、
  `[prompts].marker_self_report` を設定していると `design` / `implement` が確認プロトコルに
  ならない。どちらも症状が「検収が緩くなる」方向、つまり**気づきにくい方向**へ倒れる
- **設計が追い越した。** `[prompts]` の後に入った 3 キー（`verification_nonclaim_exemption` /
  `verification_rubric_artifact_url` / `marker_self_report_confirm`・`verification_rubric_human_approval`）
  は最初から設定不可で、profile が選ぶものだった

**まだ書いてある config は起動しない。** キーごとに何になったかを名指しするエラーで落ちる:

```text
[prompts] sets `verification_rubric`, which was removed in favour of built-in
prompt text → write the criteria as `rubric` on the workflow itself — the one
prompt key that survived
```

| 消えたキー | 代わりに |
|---|---|
| `verification_rubric` | `[[workflows]].rubric` に書く |
| `marker_self_report` | 代替なし。完了プロトコルは workflow の `profile` が選ぶ（design / implement は人間確認版）。上書きはまさにそれを打ち消していた |
| `branch_convention` | 代替なし。ブランチ規約はエージェントが対象リポジトリから読む（[ADR-0026](/decisions/adr-0026-agent-owned-branch-and-push.md)） |
| `verification_prompt` / `verification_marker_convention` / `verification_background_exemption` / `verification_nonclaim_exemption` | 代替なし。判定プロンプトの組み立て方は組み込みで、そのうち運用者のものだったのが `rubric` である |
| `opencode_plan_agent` | 代替なし。opencode plan エージェントの散文は組み込み（`permission` の deny マップは元々設定不可） |

**プロンプト文の変更にはリビルドが要る。** #314 はまさにそれを避けるために入ったので、
これは意図的な巻き戻しである。前提が変わった — プロンプト文は運用者が触るチューニング対象
ではなく、profile と検収機構に結びついた**動作の一部**だと分かった。

## `rubric` の書き方

`[[workflows]].rubric` は判定プロンプトの**枝の 1 つ**に入る。組み立て後の全体はこうなる
（`{...}` の位置に組み込みの各枝が入る）:

```text
This stop may be allowed. That is, at least one of the following holds:

{nonclaim_exemption}      ← 最終メッセージが NEEDS_INPUT / FAILED を報告している停止（#389）
{background_exemption}    ← バックグラウンドタスク実行中の中間停止（ハートビート）
{rubric}                  ← ここに `rubric` が入る

{marker_convention}       ← ok: false のとき reason に何を書かせるか
```

**組み込みのプロンプト文は英語である**（#465）。`rubric` に何語で書くかは自由で、
実運用では日本語の `rubric` が英語の枠に入る形になる — これは運用者の文字列であって
不整合ではない。

> **`rubric` は「命令」ではなく「条件」である。** Claude Code は `prompt` 型フックの本文を
> 固定のシステムプロンプト配下でモデルに渡し、`{"ok": true|false, "reason": "..."}` を返させる
> （本体 2.1.224 で確認）。`ok: true` で停止が通り、`ok: false` がブロックで `reason` が
> エージェントへ差し戻される。**モデルはブロックを制御していないので、「ブロックせず許可して
> ください」と書いても効かない。** #389 でその形を一度出荷し、実機でジャッジが当該文言を
> 逐語引用しながら 8 回連続で `ok: false` を返した。ここに書くテキストは、**許可してよい全
> ケースで真になる条件**として書くこと。

`rubric` は `verification = "llm"` のワークフローでのみ使われる（prompt 型 Stop フックを
持つのは claude だけで、他ツールでは `human` へ縮退する）。他の verification に設定すると警告。

**マーカー自体（`<<STATUS:COMPLETED>>` など）は設定できない。** `on-stop.sh`（bash）と
`totsuka-opencode.js` がリテラルをパースし、[ADR-0020](/decisions/adr-0020-status-marker-stays.md)
が 3 ツール共通の唯一の完了信号と定めているため。

## 優先順位

強い順に 3 層。

1. `[[workflows]].rubric`
2. **profile の既定**（triage = 成果物 URL 検収 #398、design / implement = 人間承認検収 #440）
3. 組み込みデフォルト

#465 より前はこの上に `[[workflows]].prompts.verification_rubric` が、2 と 3 の間に
グローバルの `[prompts].verification_rubric` が挟まっていた。**消えたのは 2 を飛び越せる段**である。

## 展開規則

- `rubric` に**プレースホルダは書けない**。`{name}` の形は検証エラーになる — 枝はまず単独で
  レンダリングされ、そのあと組み立てが `{rubric}` を埋めるので、枝の中の名前には解決先が無く
  そのまま文字列として出荷される
- プレースホルダ名は識別子（`[A-Za-z_][A-Za-z0-9_]*`）に限られる。それ以外の波括弧は**中身**として
  素通しされるので、`{"ok": true}` のような JSON の形を `rubric` に書いてよい（#328）
- 波括弧の中にさらに `{` があると、その範囲全体が 1 つの未知の名前として素通しされる。この形は
  警告として報告される
- なお `[worktree]` の `location` は置換方式が異なる（`str::replace` 連鎖）ため、**波括弧の中身は
  identifier に限らずすべて検査される**。`{repo-name}` のようなタイポはエラーのままである
- 組み立ては 2 段階（枝 → 全体）で各段シングルパスなので、`rubric` に書いたリテラル
  `{marker_convention}` は挿入されるだけで展開されない
- `rubric` の変更は**次のディスパッチから有効**。稼働中セッションの `--settings` は書き換わるが、
  既に起動しているエージェントには届かない

## 例

```toml
[[workflows]]
name = "slack-reply"
projects = ["slack"]
mode = "implement"
agent = "herdr"
output = "source"
verification = "llm"
rubric = "返信案が質問に直接答えているか、根拠が示されているかを検証してください。"
```

# `[llm]`（リポジトリ分類）

repo_hint を持たないタスクのリポジトリ選択（F-11）に使うほか、**task_source プラグインへ initialize 時に分類用 default として供給される**（#119、protocol 0.1.2。`api_key_ref` は解決済みの値で渡る。プラグイン自身の LLM 設定が常に優先）。

呼び出す API の種類を `api` で選ぶ（#723）。

- **`chat`**（既定）: OpenAI 互換の `/chat/completions`。`base_url` の先を OpenRouter / LiteLLM などに向ける。モデルに `{repo, confidence, reason}` を structured output で返させる
- **`decisions`**: TypeSafe Jev のような**判定専用モデル**。文章を生成せず、候補（＋「どれも当てはまらない」）から 1 つを選び、全候補の確率分布を返す。候補外の答えは構造上返らない。**既定の呼び出し先は OpenRouter の Decisions API（`https://openrouter.ai/api/alpha/decisions`）で、これは OpenRouter 側で alpha 扱い**のため、仕様が変わったときや TypeSafe の API を直接使うとき（`https://api.typesafe.ai/v1/systemone`）は `endpoint` で差し替える。認証は OpenRouter の API キーをそのまま使える

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `api` | string? | `"chat"` | `"chat"` / `"decisions"` |
| `model` | string | 必須 | モデル名。decisions なら `~typesafe/jev-latest`（常に最新版）や `typesafe/jev-1.13`（版固定） |
| `base_url` | string | chat では必須 | ベース URL（例 `https://openrouter.ai/api/v1`）。`/chat/completions` を付けて呼ぶ。**decisions では書くとエラー** |
| `max_tokens` | int? | なし | 分類呼び出しの最大トークン。省略時は送らない（プロバイダの既定）。**chat 専用**（decisions では書くとエラー） |
| `endpoint` | string? | OpenRouter の Decisions API | Decisions API の**完全な URL**（ベース URL ではない。ゲートウェイごとにパスが違うため）。**decisions 専用**（chat では書くとエラー） |
| `timeout_secs` | int? | 30 | リクエストタイムアウト |
| `api_key_ref` | string? | なし | API キーのシークレット参照 |
| `confidence_threshold` | float? | 0.6 | この確信度未満の分類結果は採用せず、タスクを `pending` にして人間に確認を求める（F-14）。`0.0`〜`1.0`、範囲外は起動時検証でエラー。task_source プラグインへ供給される default には含まれない（プラグインは自分の閾値を持つ） |

`api` に合わないキー（decisions の `base_url` / `max_tokens`、chat の `endpoint`）は、黙って無視せず設定の読み込みエラーにする。

**decisions で閾値と比べる値**は、選ばれた候補の**確率**（例: `totsuka` が 0.84）である。chat のモデルが自己申告する confidence と同じ読み方ができる。API が別に返す `confidence`（分布がどれだけ一点に集中しているか。確率 0.84 でも 0.6 になりうる）は、確率が返らなかったときの代わりにだけ使う。確率は**小数第 2 位に丸めて返る**ので、閾値も 0.01 刻みでしか意味を持たない。「どれも当てはまらない」が選ばれたタスクは、確率によらず `pending` になる。

```toml
# chat（既定）
[llm]
base_url = "https://openrouter.ai/api/v1"
model = "anthropic/claude-haiku-4-5"
api_key_ref = "keychain:totsuka/openrouter"

# decisions（TypeSafe Jev を OpenRouter 経由で。キーは chat と同じものでよい）
[llm]
api = "decisions"
model = "~typesafe/jev-latest"
api_key_ref = "keychain:totsuka/openrouter"
# endpoint = "https://openrouter.ai/api/alpha/decisions"   # 既定。alpha のため差し替え可能にしてある
confidence_threshold = 0.7
```

# `[worktree]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `location` | string? | `<state dir>/worktrees/{repo_name}/{worktree_name}` | 配置テンプレート。`{repo}`/`{repo_name}`/`{worktree_name}`/`{task_id}`/`{source}`/`{task_number}`/`{hash}`/`{handle}`/`${ENV}`/`~` を展開。**`{worktree_name}` は `<task 番号>[-<handle>]-<hash8>`**（`{task_number}` / 任意の `{handle}` / `{hash}` を `-` で繋いだもの。0.7.3 までは `{source}-{task_id}` を git ref 規則で正規化したものだった → [ADR-0071](/decisions/adr-0071-task-identifier-naming.md)）。`{task_number}` は `totsuka status` / `totsuka task retry <n>` が使う番号、`{hash}` は `sha256(source ∥ ソース側 id)` の先頭 8 桁、`{handle}` はソースが付ける人間向けの短い名前（GitHub は `repo-番号`、Slack / Discord はチャンネル名、Notion は無し）で、別々に置いてあるのは区切りを変えたり一部を落としたりできるようにするため。**`{handle}` はソースが出さなければ空文字**になるので、それ単独でディレクトリ名にしない。なお `{handle}` だけは**正規化してから**埋められる（英数字と `-` `_` 以外は潰す）— プラグインが書く文字列なので、`../` のようなものがパスに入らないようにするためで、`{task_id}` / `{source}` を生のまま埋めているのと意図的に違う（あちらは既存の設定の出力を変えないため）。**`{task_id}` は従来どおりソース側の id**（Slack なら `{channel}:{ts}`）で意味は変わらない。**`{branch}` は廃止** — ブランチは worktree ができた後にエージェントが決めるので、作成時点のディレクトリ名には使えない。残っていると設定エラーで起動しない |
| `cleanup` | policy? | `manual` | implement モードの掃除ポリシー（F-23） |
| `plan_cleanup` | policy? | `immediate` | plan モードの掃除ポリシー（F-85） |
| `git_timeout_secs` | int? | `300` | totsuka が実行する git のコマンド 1 回の上限秒数。超えたら git を止め、そのコマンドを失敗させる（dispatch 中なら自動で再キュー）。`0` で上限なし（#764 → [ADR-0092](/decisions/adr-0092-git-timeout.md)） |

`cleanup` / `plan_cleanup` はどちらも **`[[workflows]].cleanup` が書かれていればそちらが勝つ**（#548）。ここの 2 キーは mode で選ばれる既定であり、workflow 単位の例外は workflow 行に書く。

**既定値の解決**: `location` を省略したときの `<state dir>` は `$XDG_STATE_HOME/totsuka`、`XDG_STATE_HOME` 未設定なら XDG 仕様どおり `$HOME/.local/state/totsuka` にフォールバックする（state DB・ログ・hook spool と同じ解決）。既定値はテンプレート文字列ではなく**解決済みのパス**として組み立てられるため、`${ENV}` 展開を経由しない。逆に `location` を**明示した場合の `${ENV}` は未設定だとエラー**（`expand_env` は空文字にフォールバックしない）で、worktree 作成はタスクのディスパッチ時なので run 起動時ではなく毎タスクの失敗として現れる。`totsuka doctor` の `worktree-location` チェックが事前に検出する。`[[repositories]].worktree_location` の上書きも同じ扱い。

掃除ポリシー値: `"immediate"` / `"manual"` / `{ retention_days = 5 }` / `"keep_7d"` / `"keep_28d"`（#210。`keep_*` は `{ retention_days = 7 }` / `{ retention_days = 28 }` の糖衣。他の日数は従来どおり明示形式で）。未コミット変更のある worktree は決して削除しない。

```toml
[worktree]
cleanup      = "keep_7d"              # implement: 7日保持ののち削除
plan_cleanup = "immediate"            # plan: 即削除（既定）
# cleanup    = { retention_days = 3 } # 任意日数は明示形式
```

**`git_timeout_secs` の決め方**: 固まった git（スリープ復帰後に ssh が死んだ接続を待ち続ける等）を止めるための上限であって、遅いが生きている fetch を取り締まるものではない。ssh の remote を使うなら `~/.ssh/config` の `ServerAliveInterval` × `ServerAliveCountMax` より長く保つ — 死んだ接続は先に ssh が分かりやすいエラーで落とす（→ [運用ガイド](/operations/operations-guide.md)）。上限が効くのは totsuka 自身が実行する git だけで、エージェントが pane の中で実行する git には届かない。

**pane との連動（#210, [ADR-0010](/decisions/adr-0010-worktree-cleanup-pane-release.md)）**: worktree を「削除する」と判定したとき、その前にタスクの herdr pane が自動で閉じられる（`session/release`）。保持中（retention 未経過 / `manual`）や未コミット変更で削除を見送った worktree の pane は残る。**既定の `cleanup = "manual"` では worktree も pane も自動では消えず、タスクごとに pane が増えていく**点に注意 — コミット済み未 push の作業を pane で確認したい運用でなければ `keep_7d` を推奨する。

# `[log]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `level` | string? | info | `error`/`warn`/`info`/`debug`/`trace`（`--debug` で debug に引き上げ） |
| `log_prompts` | bool | true | プロンプト/ペイロードを記録（debug 以上でのみ実出力、§5.2） |
| `max_files` | int? | 7 | 日次ログの保持世代数 |

# `[hooks]`

Claude Code フックイベント受信（UDS）の設定（#131。全キー省略可、`deny_unknown_fields`）。値の実使用は UDS サーバ・フックスクリプト側の issue（#136/#137）で配線される。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `auth_token_ref` | string? | なし | フック POST を認証する Bearer トークンのシークレット参照（E-03、例 `op://Dev/totsuka/hook-token`）。**運用上は必須**（未設定時の防御は 0600 の UDS パーミッションのみ）。未設定は #209 でツール側が検出するようになった: フック対応 agent（マニフェストが `hook_completion` を宣言）を使う workflow がある場合、`config validate` / `run` が該当 workflow ごとに警告を出し、`doctor` は **fail**（終了コード非 0）。フック対応 agent を使わない構成では doctor は warn 表示のみ（終了コードは成功）。参照を設定したのに解決できない場合は構成によらず fail |
| `socket_path` | string? | 組み込み既定 | 受信 UDS のパス（例 `${XDG_RUNTIME_DIR}/totsuka/agent-events.sock`） |
| `spool_dir` | string? | 組み込み既定 | POST 失敗時にイベントを退避するスプールディレクトリ（E-07、例 `${XDG_STATE_HOME}/totsuka/hooks/spool`） |
| `block_retry_limit` | int? | 3 | Stop フック block 差し戻しの連続上限。超過でエスカレーション（D-02） |

# `[github]`（task-source-github）

config.toml 側の推奨設定。**ポーリング型の task_source**（もう 1 つは下の `[notion]`）で、`poll_interval_secs` がそのままプラグイン内部の fetch 周期になる（0.6.0 / #554 で `[plugins.github]` から `[github]` へ移動。task-source-slack はイベント駆動でこの値を使わない）:

```toml
[plugins.github]
enabled = true
kind = "task_source"

[github]
poll_interval_secs = 60   # 省略時も 60。`0` は警告を出して 60 へフォールバックする
```

`[github]` の全キー（`deny_unknown_fields`。**未知キーは `initialize` の硬い失敗になる**ので、タイポは起動時に分かる）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `token` | string | 必須 | API トークン（オーケストレータが解決して渡す、F-65）。プラグインは bearer として送る以外に触らない。必要な権限は [task-source-github](/components/task-source-github.md) を参照。`cmd:gh auth token` が使える（[ADR-0044](/decisions/adr-0044-cmd-secret-scheme.md)） |
| `status_field` | string | `Status` | ステータス列を保持する SingleSelect フィールド名（F-02）。**全ボード共通** |
| `github_login` | string | 必須 | 自分のログイン名。自己アサインされたタスクの検出（F-08）と、claim の self-assign 先（#556）に使う。**1 login = 1 インスタンス**: 同じ login で複数の totsuka を動かすと claim の裁定が原理的にできない（assignee にはログイン名しか載らない）ため非対応 |
| `in_progress_statuses` | string[] | `[]` | 「進行中」とみなして ingest から除外するステータス名（F-08）。**全ボード共通** |
| `source_name` | string | `github` | `Task.source` に刻印するソース名。ボードを増やしても変わらない（`Task.source` はプラグインの識別子で、どのボード由来かは持たない）。**ワークフローの側はボードごとに `projects` で名指す**（#626） |
| `api_url` | string | `https://api.github.com/graphql` | GraphQL エンドポイント（GitHub Enterprise / テスト用の上書き） |
| `claim_verify_delay_ms` | int? | `750` | claim（#556）の self-assign 書き込みから読み戻しまでの待ち ms。読み戻しが競合と黙殺の両方を検出するので、API に反映される前に読んではいけない。既定値は実測（p95 ≈ 700ms / max 983ms）に基づく。`0` も有効（テスト用。早すぎる読みは再試行 1 回を足すだけ） |
| `max_retries` | int | 3 | リトライ可能な API 失敗の最大再試行回数。**ただし 1 回の呼び出しで眠れる合計は 90 秒**で、次の待ち時間がそれを超えるなら再試行せず本当の原因を返す（スロットルの `retry-after` が長いときに「ハングしたように見える」のを避けるため）。したがって `max_retries` を大きくしても待ち時間の合計はこの予算で頭打ちになる |
| `[prompts]` | テーブル | — | このプラグインが送るプロンプト文の上書き（下記、#398） |

ボードは `[github]` ではなく **Orchestrator の `[[projects]]`** に書く（#554）。`source = "github"` の要素が、そのプラグインのボードになる:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | core のキー。`[[repositories]].project` が指す |
| `source` | string | 必須 | core のキー。`"github"` |
| `owner` | string | 必須 | Project の所有者ログイン |
| `owner_type` | enum | `user` | `user` / `organization` |
| `project_number` | int | 必須 | 所有者配下の ProjectsV2 番号 |
| `triage_status` | string? | なし | triage 起票時に付ける Status。**省略すると Status なしで追加される**（人間のトリアージゲートが残る）。polling trigger と同じ値を書くとそのゲートは消え、起票が即・無人実装へ流れる |

`owner` / `owner_type` / `project_number` / `triage_status` は github のキーなので `deny_unknown_fields` で検査される（`name` / `source` は core が読むので届かない）。

```toml
[[projects]]
name = "tomo-prj"
source = "github"
owner = "tomoya-k31"
owner_type = "user"
project_number = 6
triage_status = "📥 Inbox"

[[repositories]]
name = "totsuka"
path = "~/Workspace/github/tomoya-k31/totsuka"
project = "tomo-prj"
```

## リポジトリの紐付けは `[[repositories]].project` から derive される（#554）

以前は `[[projects]].repos` に書き、それが役割を 2 つ兼ねていた:

1. **ingest フィルタ**: そのボードに載っていても、ここに無いリポジトリの issue は取り込まれない
2. **リポジトリ → ボードの順方向マッピング**: `initialize` の応答（`claimed_repos`）でオーケストレータへ渡り、Slack 発などの triage タスクが「どのボードへ起票するか」を知る材料になる

**この 2 つは今も分けられないが、正本が 1 箇所になった。** `[[repositories]].project` がボードを名指し、プラグインは `initialize` でその紐付けを受け取って両方を導出する。

得られたもの:

- **1 つのリポジトリを 2 つのボードに書けない。** `project` はスカラー 1 つなので、書けない状態になった。以前は `config/validate` が検出する対象だった（ボードの同一性は `(owner, project_number)` で見る必要があった —— ProjectsV2 の番号は所有者ごとなので、番号だけで比べると `me/#7` と `acme/#7` が同じに見えて重複を見逃す）
- **github と notion をまたぐ重複も書けない。** 以前はプラグインからは見えず、オーケストレータの起動時 warn と `doctor` で検出していた。その機構（`ClaimConflict`）は削除した
- `repos` と `[[repositories]].name` を一致させる運用上の前提が消えた

## `project_number` の誤りは起動時には出ない

`project_number` が 0 や負でも **`initialize` は成功する**。正数を要求する検査は `config/validate` の側にしかなく、`initialize` は serde のデシリアライズが通れば起動する。

結果として症状は「毎 poll で Project が見つからず、**タスクが 1 件も取り込まれない**」になる。起動ログは正常なので、これは一番切り分けにくい壊れ方である。捕まえられるのは `totsuka doctor` と `totsuka config validate` だけなので、設定を書いたらどちらかを通すこと。

（未知キーのほうは対照的に `initialize` の硬い失敗になる。`deny_unknown_fields` は serde の層で効くため。）

## #542 / #554 より前の設定は起動しない

トップレベルの `owner` / `owner_type` / `project_number` / `repos` は #542 で `[[projects]]` エントリの中へ移り、**#554 でその `[[projects]]` 自体が `[github]` から出て Orchestrator のトップレベルへ移った**。`deny_unknown_fields` なので、どちらの旧形式も `initialize` の硬い失敗になる（serde が `unknown field` と言う）。

**移行案内は実装していない。** #542 の時点で totsuka はまだ非公開で、設定ファイルは実運用 1 本と live-e2e 1 本しか存在せず、どちらも同じ作業で書き換えた。#554 も同じ理由で同じ扱いにしている。案内のコードを維持する相手がいない。

#554 の書き換えで手が要るのは 2 点:

- `[github].projects` を消し、トップレベルの `[[projects]]` に `name` と `source = "github"` を足して書き直す
- 各要素の `repos` を消し、代わりに `[[repositories]]` の側に `project = "<name>"` を書く

## `token` に必要な権限

**十分条件は実測済み、最小値は未実測**（#514、2026-08-23）。呼んでいるのは `https://api.github.com/graphql` への 4 操作だけ — Project アイテム取得、Project/フィールド/アイテムの id 解決、`updateProjectV2ItemFieldValue`、`viewer`。REST も Contents API も使わない。**Issue への書き込みは無い**（#398 で `result/publish` とともに `addComment` が消えた）。実測の内容と根拠は [task-source-github](/components/task-source-github.md)。

**まず種別を選ぶ。ここを間違えると権限の表を読んでも解決しない**:

| Project の所有者 | 使えるトークン |
|---|---|
| **org** 所有 | fine-grained PAT（Organization permissions の Projects）または classic PAT |
| **user** 所有 | **scope を持つトークン**（classic PAT の `project`、または `gh auth token` の OAuth トークン）。fine-grained PAT は Account permissions に **Projects が存在しない**ので到達できない — 効くのはトークンの呼び名ではなく scope 方式かどうかである |

**fine-grained PAT**（org 所有ボードのみ。未実測）:

| 種別 | 権限 |
|---|---|
| Repository | **Metadata: Read**（必須） |
| Repository | **Issues: Read**（write は不要） |
| Organization | **Projects: Read and write**（Organization permissions にしか無い） |

**Contents は不要。** classic PAT なら `project` と、`repo`（private を含む場合）または `public_repo`。private org のボードでは `read:org` も要りうる。

実測できているのは「OAuth トークン（scope `gist, project, read:org, repo, workflow`）で 4 操作すべてが通る」まで。**どれが要らないかは測っていない** — とくに Issue の本文・ラベル・アサイニーは `projectV2` 経由でしか読まないので、`project` だけで返るなら `repo` は不要である。確かめ方は `bash .claude/skills/live-e2e-herdr/scripts/github-permissions.sh probe --write`。

**PR 作成はこのトークンの仕事ではない。** `gh pr create` を実行するのはエージェント自身で、ペインの環境にあるあなた自身の `gh` 認証を使う。`gh auth login` は別個の前提条件である。

## `[prompts]`（task-source-github、#398）

組み込みデフォルトは `plugins/task-source-github/src/defaults.toml` にバイナリ埋め込みされており、このテーブルは**キー単位の上書き**である（未指定キーは組み込みのまま）。**キー名がそのまま設定キー**である。

| キー | 用途 |
|---|---|
| `triage_instructions` | ワークフローの profile が `triage` のとき送られる |
| `design_instructions` | 同 `design` |
| `implement_instructions` | 同 `implement` |
| `design_pr_instructions` | profile が `design` で、タスクが PR のとき `design_instructions` の**代わりに**送られる（#734） |
| `implement_pr_instructions` | 同 `implement`。issue 版は「PR を開け」で終わるので、PR 自身のブランチ上では 2 本目の PR になる |

PR 版のプレースホルダは `{pr_number}` と `{repo}`。上書きするときに**落としてはいけない点が 3 つ**ある（`defaults.toml` のコメントに理由がある）: PR であると**断定形**で書くこと、読み取りコマンド（`gh pr view {pr_number} --comments` / `gh pr diff {pr_number}`）を名指しすること、OPEN でなければ何もせず止まらせること。**ブランチのことは書かない** —— worktree が PR のブランチ上にあるか、その先頭に detached かは Orchestrator が profile から決めて自分で伝える（[ADR-0085](/decisions/adr-0085-branch-hint.md)）。

## ボード上の PR もタスクになる（#734）

`profile = "design"` または `"implement"` の workflow は、**設定を変えなくても** PR item を受ける。trigger（`status` / `label` / `assignee`）と `[[repositories]].project` の取り込みフィルタは issue と同じものが効く。PR にはさらに 3 つの条件がある。

| 条件 | 理由 |
|---|---|
| workflow の profile が `design` か `implement` | PR 用の指示文面を持つのはこの 2 つだけ。`triage` は PR から新しい item を起票することになり、profile なしの workflow は `instructions_kind` を送らない。受けない workflow は**黙って**見送るので、同じボードの別の workflow が拾える |
| `state` が `OPEN`（draft は可） | merge / close 済みのブランチに積んだ commit は行き先が無い |
| fork からの PR ではない | head ブランチが `origin` に無い。**同名のブランチが `origin` に別の意味で在りうる**（fork の head は `main` であることが多い）ので、取り込み時に弾く |

後ろの 2 つに当たった PR は、PR ごとに 1 回だけ warn を出す（ボードは poll のたびに読み直すので、毎回出すと trigger 列にある間ずっと数秒おきに出続ける）。

PR のタスクは、その PR を生んだ issue のタスクとは**別物**である（id は PR の node id）。プラグインは PR の head ブランチを `Task.branch_hint` に入れ、Orchestrator が `implement` ならそのブランチ上に、`design` ならその先頭 commit に detached で worktree を作る。

成果物はどちらも PR へのコメントである。`design` は「この PR をマージ可能にするための**追加修正の設計**」（コードレビューではない）、`implement` は commit を push したうえで**何をなぜ変えたか**を書く。`implement` が報告するのは PR の URL ではなく**そのコメントの URL** —— PR の URL は実行前から存在するので、報告させても何の証拠にもならない。

開始できないときは、理由を付けてタスクが失敗する（既定ブランチへはフォールバックしない。別の場所から始めると同じ変更に 2 本目の PR が開く）。

| エラーメッセージ | 対処 |
|---|---|
| `the hinted branch … is not on origin` | PR が merge / close された可能性がある。カードを確認して、再実行するかキャンセルする |
| `the local branch … has diverged from origin/…` | 手元に同名のブランチがあり、`origin` と分岐している（force-push された可能性）。手元のブランチを消すか `origin` に合わせてから再実行する |
| `the hinted branch … is checked out in another worktree at …` | 別の worktree がそのブランチを使っている。別のタスクのものなら、そちらのカードを trigger 列へ戻して続きをやらせる。そうでなければその worktree を消して再実行する |
| `… is recorded as this task's worktree but is not one of the repository's worktrees any more` | 記録された worktree のパスが、もう git の worktree ではない。そのディレクトリを消して再実行すれば作り直される |
| `could not move the worktree at … to the hinted branch` | 残っていた worktree に、未コミットの変更か、どのブランチからも辿れない commit がある。commit・stash・ブランチを付ける、のいずれかで退避してから再実行する |

**totsuka が issue から作った PR には、issue のカードを trigger 列へ戻すほうを使う。** 同じタスクが同じブランチ・同じセッションで再開される。その PR をボードに載せると別タスクになり、issue 側の worktree が保持ポリシー（`keep_7d` など）でブランチを掴んでいる間は `the hinted branch … is checked out in another worktree` で失敗する。PR item が効くのは、totsuka のタスクから生まれていない PR（依存更新ボットの bump、人間が開いた PR）である。

**依存更新ボットのブランチに push した後の注意。** Renovate は、自分以外の commit が積まれたブランチの更新を止める。その後 rebase ラベルやチェックボックスを使うと、Renovate は自分の commit でブランチを作り直し、エージェントの commit は消える。`implement` が残すコメントが、その場合に何が失われたかの記録になる。（[Renovate: Updating and Rebasing Branches](https://docs.renovatebot.com/updating-rebasing/)）

**タスク完了時の cleanup は、PR のローカルブランチも消す。** 条件は他のタスクと同じで、全 commit が `origin` から辿れるときだけである。commit は失われないが、以前 `gh pr checkout` で作って放置していた同名のローカルブランチも対象になる（チェックアウト中なら、上の 3 つ目のエラーでそもそも始まらない）。

# `[notion]`（task-source-notion）

github と並ぶポーリング型 task_source。`poll_interval_secs` がそのままプラグイン内部の fetch 周期になる。

```toml
[plugins.notion]
enabled = true
kind = "task_source"

[notion]
token = "cmd:ntn auth token --plain"
notion_user_id = "8f2c…"                 # 自分（省略すると自己アサイン検知が無効）
property_map = { title = "名前", status = "ステータス", assignee = "担当者" }
in_progress_statuses = ["実装中"]
```

`[notion]` の全キー（`deny_unknown_fields`。**未知キーは `initialize` の硬い失敗になる**ので、タイポは起動時に分かる）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `token` | string | 必須 | Notion のトークン（オーケストレータが解決して渡す、F-65）。プラグインは bearer として送る以外に触らない。**インテグレーションシークレットのほか、公式 CLI（`ntn`）のログイントークンも使える** —— `cmd:ntn auth token --plain`（[ADR-0044](/decisions/adr-0044-cmd-secret-scheme.md)）。プラグインが検証に使うのと同じ `GET /v1/users/me` に `Notion-Version: 2022-06-28` 付きで投げて 200 を返すことを実測済み。`ntn` は資格情報を macOS Keychain（service `notion-cli`、account は workspace id）か、`NOTION_KEYRING=0` のときは `~/.config/notion/auth.json` に持つが、**保存先を直接参照するよりこのコマンド経由が良い**（保存形式は `ntn` の内部都合で変わりうる）。ただし CLI 由来のときは 3 点注意する。**(1) 出力は `ntn` の既定 workspace に従う** —— 別の workspace へ `ntn login` すると、config.toml を 1 文字も変えないまま token が入れ替わり、`database_id` に届かなくなる。固定するなら `cmd:NOTION_WORKSPACE_ID=<workspace id> ntn auth token --plain` と書く。**(2) `cmd:` の解決は起動時 1 回きり**なので、CLI のログインセッションが失効するとポーリングが 401 を吐き続ける（`totsuka run` の再起動で復帰する）。失効しない値が要るならインテグレーションシークレットを `op://` に置く。**(3) 401 と 404 は別の話である** —— トークンそのものが拒否されたときが 401 `unauthorized` で、ページが共有されていない（または id が違う）ときは 404 `object_not_found` が返る（実測）。Notion はこの 2 つ「存在しない」と「共有されていない」を意図的に区別しないので、404 のときに見るのは id と、そのページが CLI でログインした workspace／integration に見えているかである。エラーメッセージは 401 と 404 の双方で、token の種類ごとに次の一手を出し分ける。 |
| `notion_user_id` | string? | なし | 自分の Notion user id。`trigger.assignee` の `@me` がこれと突き合わせる。**省略すると `@me` が誰にも一致しない** —— 既定のトリガー（`["@me", "@none"]`）は「未アサインのタスクだけ取り込む」になり、`@me` を明示したワークフローは `initialize` で落ちる（#572）。github の `github_login` が必須なのと**非対称**なので注意。**さらに `property_map.assignee` が未設定だと、この「未アサインだけ」も成立しない** —— assignee を読む先が無いので全ページが未アサインに見え、**assignee による絞り込みが消えてデータベースの全ページが取り込まれる**（既定のトリガーは明示されていないので警告もエラーも出ない）。assignee でタスクを分けている DB では、`property_map.assignee` を必ずマップすること。挙動そのものをどうするかは #582 |
| `property_map` | テーブル | 下記 | 共通スキーマ ↔ Notion のプロパティ名の対応（F-03） |
| `body_source` | enum | `none` | 本文の取得元。`none` / `property`（`property_map.body` の `rich_text`）/ `page`（ページ本文のブロックを Markdown 化） |
| `in_progress_statuses` | string[] | `[]` | 「進行中」とみなして ingest から除外するステータス option 名（F-08）。**全データベース共通** |
| `priority_map` | テーブル | `{}` | 優先度の option 名 → 数値。大きいほど先に走る。`number` 型の優先度プロパティはこの表を無視して値をそのまま使う |
| `source_name` | string | `notion` | `Task.source` に刻印するソース名 |
| `api_url` | string | `https://api.notion.com/v1` | REST のベース URL（テスト用の上書き） |
| `api_version` | string | `2022-06-28` | `Notion-Version` ヘッダに送る API 版 |
| `max_retries` | int | 3 | リトライ可能な API 失敗の最大再試行回数 |
| `poll_interval_secs` | int? | 60 | fetch 周期。**`0` はポーリングを止めない** —— ビジースピンになるので警告を 1 行出して既定の 60 秒へフォールバックする。止めたいならワークフローを消すか `[plugins.notion] enabled = false` にする（github も同じ挙動）。**同じファイルの `[[workflows]].timeout_secs` は `0` が opt-out を意味するので、逆である** |
| `rate_limit_rps` | int | 3 | クライアント側のリクエスト毎秒上限。Notion の公開上限が約 3 rps なのでそれに合わせてある |
| `[prompts]` | テーブル | — | このプラグインが送るプロンプト文の上書き（下記） |
| `[dynamic.{name}]` | テーブル | `{}` | `trigger.filter` の中で `@{name}` として参照できる名前付き lookup（#606、[ADR-0066](/decisions/adr-0066-notion-dynamic-filter-refs.md)）。下記 |

## `[dynamic.{name}]` — `trigger.filter` の動的な値（#606）

**Notion のクエリフィルタは、クエリ対象のデータベースのプロパティしか読めない。** relation の先のプロパティは条件にできないので、「関連先のスプリントのステータスが `現在`」は書けず、書けるのは**そのスプリントの page id そのもの**だけになる。そして id はスプリントが替わるたびに変わる。

`[notion.dynamic.{name}]` は、その id を **poll ごとに引き直す規則**を置く場所である。設定は「現在のスプリントを指す」という規則を持ち、今期の答えは持たない。

```toml
[notion.dynamic.current_sprint]
database_id = "…"                                                  # スプリント一覧 DB
filter = { property = "スプリントステータス", status = { equals = "現在" } }

[[workflows]]
name = "notion-implement"
projects = ["design-db"]
agent = "herdr"
profile = "implement"
trigger = { status = "未着手", assignee = "@me", filter = { and = [
  { property = "タイプ",     multi_select = { contains = "AI" } },
  { property = "スプリント", relation = { contains = "@current_sprint" } },
] } }
```

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `database_id` | string | 必須 | 引く先のデータベース。**`[[projects]]` に無くてよい**（スプリント一覧は普通ポーリング対象ではない）が、トークンから読める必要がある |
| `filter` | テーブル | 必須 | **ちょうど 1 ページを選ぶ** Notion filter。`trigger.filter` と同じく**生のまま**クエリへ渡すので、プロパティの型（`status` / `select` / `date` …）を totsuka が知る必要がない |

**0 件と 2 件以上はどちらもエラーで、poll が失敗する。** 「解決できないので条件を落とす」という縮退は**しない** —— フィルタが消えれば**データベース全体が取り込まれる**ので、一番派手な事故が成功の見た目で起きる。2 件以上で先頭を採らないのも同じ理由で、任意の一方を黙って選ぶより失敗するほうが安全である。判定は `page_size: 2` の 1 クエリで足りる（1 件だけ要求すると曖昧さが原理的に検出できない）。

**名前は `[a-z0-9_]+` に限る。** `@example.com` のような**リテラル**を参照の名前空間から外すためで、この制限があるから次の規則を強くできる:

**宣言の無い `@{name}` は `initialize` で落ちる。** リテラルとして通すと、タイポ（`@current_sprnt`）がそのまま Notion へ送られ、何にも一致せず**取り込み 0 件**になる —— このキーが直そうとしている壊れ方そのものである。エラー文は宣言済みの名前を列挙する。

検査は **`trigger.filter` の部分木だけ**を歩く。トリガー表全体に広げると `assignee = "@me"` を未宣言の参照として読んでしまうため、assignee の語彙（`@me` / `@none` / `@any`）とはスコープで分けている。したがって **`@{name}` が書けるのは `trigger.filter` の中だけ**で、`trigger.status` には書けない。

**poll を跨ぐキャッシュは無い。** 解決は 1 回の fetch 内でのみメモ化する。lookup の答えが変わることが存在理由なので、キャッシュには staleness ポリシーが必要になるが、スプリントが切り替わる時刻を config は知らない。代価は「参照している名前 × workflow 数」のクエリが毎 poll 増えることで、既定 60 秒間隔・`rate_limit_rps = 3` に対しては十分小さい。

**`[notion]` の下なので全データベース共通**である。データベースごとに違う lookup は書けない。

**Notion 側に派生列を足す道も有効である。** タスク DB に rollup / formula でスプリントのステータスを引く列を作れば、`filter` でそれを見るだけで済み、totsuka 側の設定は要らない。**触れるボードならそちらが安い。** このキーは「共有本番ボードのスキーマを触れない」場合のためにある。

## `property_map` — 共通スキーマ ↔ Notion のプロパティ名（F-03）

**`title` だけが必須**で、未設定の任意フィールドは単に抽出されない。これにより単一のプラグインで任意の DB 構造を正規化できる。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `title` | string | `Name` | タイトルを持つプロパティ名（Notion の既定が `Name`） |
| `status` | string? | なし | ステータスを持つプロパティ名。`trigger.status` と `on_*.status` の両方がこれを読み書きする |
| `status_kind` | enum | `status` | `status`（Notion 専用のステータス型）/ `select`。書き戻しの本体形状と option 解決を切り替える |
| `assignee` | string? | なし | assignee を持つ `people` プロパティ名。**`trigger.assignee` を書くなら必須**（未設定だと全ページが未アサインに見え、条件が何もしなくなるので `initialize` で落ちる、#572） **未設定のまま `trigger.assignee` を書かない場合も無害ではない** —— 既定のトリガーから見ると全ページが未アサインなので、assignee による絞り込みが丸ごと消える（上の `notion_user_id` の行を参照） |
| `priority` | string? | なし | 優先度を持つ `number` / `select` / `status` プロパティ名 |
| `repo_hint` | string? | なし | リポジトリのヒントを持つ `rich_text` / `select` / `status` / `multi_select` / `url` / `title` プロパティ名（F-10）。読む順は `rich_text` → `select`/`status` → `multi_select` → `url` → `title` で、**先に当たったものが勝つ**。`multi_select` は**ちょうど 1 つ選ばれているときだけ**その option 名を返す（#604）—— 0 個と 2 個以上はどちらも「ヒント無し」になり、リポジトリ選択（`[llm]`、無ければ `pending`）へ落ちる。**2 個以上を先頭で代表させない**のは、ページが本当に複数のリポジトリを指しているときに、エージェントを任意の 1 つに対して黙って走らせないため。`pending` は毎 poll 再評価されるので、人がボード上で 1 つに絞れば次の tick で拾われる。1 タスクを複数リポジトリへ展開する話は #605 |
| `body` | string? | なし | `body_source = "property"` のときに本文を読む `rich_text` プロパティ名 |

**`config/validate` は全データベースを見る。** `property_map` は全 DB 共通なので、あるデータベースだけがマップ先プロパティを欠いていると**そこ由来のタスクだけが壊れる** —— 1 つ目だけ見て緑にするのが一番静かな壊れ方になる。

データベースは `[notion]` ではなく **Orchestrator の `[[projects]]`** に書く（#554）。`source = "notion"` の要素がそのプラグインのデータベースになる:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | core のキー。`[[repositories]].project` が指す |
| `source` | string | 必須 | core のキー。`"notion"` |
| `database_id` | string | 必須 | 対象データベースの id |
| `triage_status` | string? | なし | triage 起票時に付ける Status option 名。**省略すると Status なしで作成される**（人間のトリアージゲートが残る）。polling trigger と同じ値を書くとそのゲートは消え、起票が即・無人実装へ流れる。`property_map.status` が未設定のまま書くと `config/validate` がエラーにする（埋める列を名指しできない指示文になるため）—— **ただしこの検査は `initialize` では走らない**ので、未 validate の設定は起動し、status 指示が黙って落ちるだけになる |

```toml
[[projects]]
name = "design-db"
source = "notion"
database_id = "…"

[[repositories]]
name = "totsuka"
path = "~/Workspace/github/tomoya-k31/totsuka"
project = "design-db"
```

## 再実行はできない（#573）

**notion のタスクは、どのトリガーでも 1 回しか実行されない。** 配送に lane identity が無い（`message_key` が常に空）ので、ステータスを戻しても再配送は重複として捨てられる。github は**`trigger.status` を持つワークフローに限り**ステータスセルの更新時刻を刻むので差し戻しで再実行できる（`label` 単独・`assignee` 単独のトリガーは github でも at-most-once である）。Notion API にはプロパティ単位の更新時刻が無いので、同じ方法が取れない。

したがって **`trigger.status` を足しても再実行可能にはならない**。この非対称は [ADR-0064](/decisions/adr-0064-notion-at-most-once.md) で決定として確定させた（#573）。

## `[prompts]`（task-source-notion、#398）

組み込みデフォルトは `plugins/task-source-notion/src/defaults.toml` にバイナリ埋め込みされており、このテーブルは**キー単位の上書き**である（未指定キーは組み込みのまま）。**キー名がそのまま設定キー**である。

| キー | 用途 | プレースホルダ |
|---|---|---|
| `triage_instructions` | ワークフローの profile が `triage` のとき送られる | `{page_url}` `{title}` |
| `design_instructions` | 同 `design` | `{page_url}` `{title}` |
| `implement_instructions` | 同 `implement` | `{page_url}` `{title}` |

# `[slack]`（task-source-slack）

config.toml 側の推奨設定。task-source-slack は受け取ったイベントを即座に `task/submit` で push するイベント駆動ソースで、`poll_interval_secs` は使わない（[ADR-0008](/decisions/adr-0008-task-submit-push-ingestion.md)。旧: プラグイン内バッファに積み `tasks/fetch` で吸い上げていたため短周期ポーリングを推奨していたが、#187 の push 移行で不要になった）:

```toml
[plugins.slack]
enabled = true
kind = "task_source"
```

`[slack]` の全キー（`deny_unknown_fields`。導入手順は [Slack セットアップ Quickstart](/operations/slack-quickstart.md)、トークンの扱いは [取り扱いポリシー](/security/slack-user-token.md)）。**受信経路は `event_source` で選ぶ**（#652、[ADR-0072](/decisions/adr-0072-slack-event-gateway.md)）—— Slack アプリ側では Socket Mode と Request URL が排他なので、アプリを作る前に決めること。manifest は方式ごとに 2 本ある（`manifest.yml` / `manifest.gateway.yml`）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `app_token` | string? | `socket` では必須 | App-Level Token（`xapp-`、Socket Mode 用）。`op://` 参照推奨。**`event_source = "gateway"` では不要**（WebSocket を開かないので用途が無い）—— 省略してよく、置いたままでも `xapp-` 形式の検査だけは効く。`socket` で欠けていると起動しない |
| `user_token` | string | 必須 | User OAuth Token（`xoxp-`、本人名義の読み書き）。`op://` 参照推奨 |
| `bot_token` | string? | なし | Bot User OAuth Token（`xoxb-`、[ADR-0021](/decisions/adr-0021-slack-bot-notification-nudge.md)・#305）。設定すると返信案・ピッカー到着時に bot が本人へ通知 DM（ナッジ）を送る。**未設定なら機能 off**（起動時 warn 1 回）。設定時は TokenGuard が `auth.test` で probe。`op://` 参照推奨。**チャンネル監視トリガ（#617）を使うなら必須**になる —— 監視の結果は bot 名義で投稿するので、未設定だと `initialize` が落ちる。加えて bot を監視チャンネルに招待しておくこと（未招待だと投稿時に `not_in_channel`） |
| `target_user_id` | string | 必須 | 自分の Slack ユーザー ID（`U…`）。このユーザー宛メンションをタスク化し、TokenGuard が `auth.test` の identity と一致検証 |
| `watch_backfill_limit` | int? | 100 | [チャンネル監視トリガ](/glossary/channel-watch.md)の[起動時バックフィル](/glossary/startup-backfill.md)が 1 チャンネルあたり読み直す件数の上限（#617）。監視チャンネルが 1 つも無ければ読まれない。**`0` は拒否される** —— 「バックフィルしない」を無言の 0 で表さないため |
| `watch_backfill_max_age_hours` | int? | 24 | 同バックフィルが遡る時間の上限（#617）。件数上限だけだと、**履歴のある既存チャンネルを初めて監視対象にした瞬間に過去の投稿が最大 `watch_backfill_limit` 件そのままタスクになる** —— それを 1 日ぶんに有界化する。通常の再起動（数分〜数時間）の取りこぼしは全件拾えるので回復力は落ちない。**`0` は拒否される** |
| `event_source` | `"socket"` \| `"gateway"` | `socket` | イベントの受信経路（#652、[ADR-0072](/decisions/adr-0072-slack-event-gateway.md) 決定 2）。`socket` は `totsuka run` のプロセス自身が Socket Mode の WebSocket を握る従来方式で、**totsuka が止まっている間のメンションは失われる**（さらに配信失敗が続くと Slack が購読を自動で無効化し、復旧は Slack アプリ設定画面での手作業になる）。`gateway` は Slack の配信先を HTTP Request URL に移し、[イベントゲートウェイ](/decisions/adr-0072-slack-event-gateway.md)が座標を Pub/Sub に置き、totsuka は起動しているあいだにそれを引く。**Slack アプリ側で Socket Mode と Request URL は排他**なので、切り替えには Slack アプリの manifest 変更（`manifest.yml` ↔ `manifest.gateway.yml`）と再設定が要る —— したがって**ゲートウェイ障害時に自動で `socket` へ落ちるフォールバックは無い**（落ちようがない）。到達不能時は backoff して警告を出す |
| `[slack.gateway]` | テーブル | なし | `event_source = "gateway"` のときの Pub/Sub 座標（#657）。`project` / `subscription`（メッセージ・リアクション）/ `block_actions_subscription`（ボタン押下）/ `pubsub_url`（既定 `https://pubsub.googleapis.com`、テスト用上書き）/ `pull_max_messages`（既定 50）。**サブスクリプションを 2 本に分けるのは保持期間が違うから**で、同じ名前を指すと押下が日単位の保持に載り、2 つの取り込みループが同じメッセージを取り合うので拒否する（[ADR-0072](/decisions/adr-0072-slack-event-gateway.md) 決定 5）。**このテーブルは #656 の契約に含まれない** —— ゲートウェイはこの名前を見ないので、両側が合意すべきものではなく totsuka 側の配線である。認証は `gcloud auth application-default print-access-token` へのシェルアウトで、**サービスアカウントキーは配らない**（各利用者が自分の Google アカウントで自分のサブスクリプションだけを引く、決定 6） |
| `drain_max_age_hours` | int? | 24 | `gateway` 方式で、キューに溜まったイベントを起票する時間窓（#652）。Pub/Sub 側の保持は 7 日あるので長期不在でも失われないが、復帰した瞬間に 1 週間ぶんのメンションが一斉にタスクになるのは望まれない。**窓を totsuka 側に置いているので、出張明けに拾いたければ設定を一時的に上げるだけでよく、クラウドの再デプロイが要らない。** 窓の外は ack して捨てる。**`0` は拒否される** —— 「全部捨てる」を無言の 0 で表さないため。`socket` 方式では読まれない |
| `drain_limit` | int? | 100 | 同、1 回の取り込みで起票する件数の上限。**`0` は拒否される**。`socket` 方式では読まれない |
| `watch_poll_interval_secs` | int? | 60 | `gateway` 方式での[チャンネル監視](/glossary/channel-watch.md)のポーリング間隔（秒）。**監視はゲートウェイに載せられない** —— ADR-0072 決定 4 で publish 対象を「自分に関係しうるもの」に絞ったため、監視チャンネルへの（メンションを含まない）投稿はそもそも流れてこない。ゲートウェイに監視チャンネル一覧を持たせると設定が 2 箇所に分かれ、ずれたときの症状が「監視が黙って効かない」になるので採らなかった。代わりに `conversations.history` を定期ポーリングする（[ADR-0068](/decisions/adr-0068-channel-watch-trigger.md) の起動時バックフィルを周期実行に広げるだけ）。**遅くなるのは監視経路だけ**で、メンション・リアクション・承認ボタンはキューの取り込みのままである。ただし**そちらも「1〜2 秒」の保証ではない** —— REST の `pull` は「メッセージが得られるまで**有界時間だけ待つことがある**」という規定で、待つことは保証されておらず、空応答が続くと取り込み側がバックオフする。**`0` は拒否される**。`socket` 方式では読まれない（Slack が push してくる） |
| `thread_context_limit` | int | 6 | タスク本文に含めるスレッド直近メッセージ数（返信要否判定とリポジトリ分類にも同じ件数を渡す） |
| `reply_check_threshold` | float | 0.7 | **返信要否判定**（[ADR-0120](/decisions/adr-0120-slack-reply-check.md)）の閾値。メンション経路のタスク（catch-all・`to_group`・既知スレッドへの追いメンション）は、repo の解決より前に「返信が要るか」を `[llm]` に訊かれ、**この値以上の確信度で「不要」のときだけ**タスクにならずに終わる（アプリ DM に送信者・理由・本文の抜粋が届く）。迷った答えはタスクにする側に倒す。判定に**失敗した**（API エラー・401・読めない応答）メンションも中断して DM で知らせる。どちらの場合も、本人がリアクション起動の絵文字を付ければタスクになる（リアクションとチャンネル監視は判定しない。**bot の投稿は、その bot を `from_bot` で名指すリアクション trigger があるときだけ**）。**このため、メンションに答える workflow があれば `[llm]`（`[slack.llm]` か core の `[llm]`）が必須**で、無ければ `initialize` が `CONFIG_INVALID` になる。`0.0`〜`1.0` の範囲外は拒否 |
| `mention_groups` | string[]? | なし | **反応するユーザーグループを workflow と無関係に限定する**（[ADR-0110](/decisions/adr-0110-slack-mention-groups.md)）。書いたグループ（`S…`）宛のメンションだけがタスクになり、それ以外の所属グループ宛はどの workflow にも渡らず捨てられる。**省略時は所属する全グループ**（従来どおり）、`[]` は**グループメンション無効**（個人メンションのみ）。個人メンション（`<@自分>`）には効かない。`S…` の形をしていない値（ハンドル `@oncall`・`U…`）は `config validate` で拒否、**所属していないグループ**と、**ここに無いグループを名指す `to_group`** は `initialize` で `CONFIG_INVALID`（どちらも黙って効かない設定になるため）。非空のときは所属照合のため `usergroups:read` が必須 |
| `reply_style` | string? | なし | 返信トーンの指示（タスク本文へ注入、例 `"丁寧語で簡潔に"`） |
| `[prompts]` | テーブル | — | このプラグインが送るプロンプト文の上書き（下記、#318） |
| `source_name` | string | `slack` | `Task.source` に刻印するソース名 |
| `[[repos]]` | 配列 | なし（省略可、#109） | リポジトリ候補。`name`（config.toml の `[[repositories]].name` と一致必須）/ `summary`?（LLM 分類の材料）/ `path`?（README 先頭を分類材料に追加）。**省略時は config.toml の `[[repositories]]`（name/summary/path）がそのまま候補になる**ため通常は書かなくてよい。明示した場合はそちらが優先（候補の絞り込み・summary の上書きに使う） |
| `[[channel_groups]]` | 配列 | なし | チャンネル名 prefix → 候補 repos の絞り込みルール（定義順 first-match）。`prefix` / `repos`（`[[repos]]` に存在する名前のみ）。マッチは**前方一致だけ**で、`*` はリテラル文字として扱われる（glob・正規表現は無い）。`prefix` は**文字列と文字列配列のどちらでも書ける**（`prefix = "dev-"` / `prefix = ["dev-", "team-"]`）。配列にすると 1 本の `repos` を複数 prefix で共有でき、prefix ごとに同じ `repos` を書き写す必要がなくなる —— 書き写しは片方だけ古くなったときに設定エラーではなく無言の誤ルーティングになるので、共有できるならしたほうがよい。配列内はどれか 1 つ当たれば hit で、**外側の定義順 first-match は変わらない**。**空文字は単体でも配列内でも拒否される**（`prefix = ""` も `prefix = ["dev-", ""]` も）。空文字は全チャンネルに当たるので、そのグループが黙って catch-all になってしまうため。空配列 `[]` も拒否される（何も名指していない死んだ設定）。配列内の空文字は**見つかった全件が一度に報告される** —— 1 件ずつだと修正のたびに再起動が要り、しかも直すと残りの番号がずれる。したがって**全チャンネルに当てる catch-all はここには書けない** —— それは `fallback_repo` の仕事 |
| `fallback_repo` | string? | なし | `[[channel_groups]]` がどれもマッチしないチャンネルの行き先リポジトリ（`[[repos]]` に存在する名前）。**候補 1 件になるので LLM 分類を経由せず即確定**する。組織横断の質問のように特定のコードリポジトリに属さないメンションの受け口を 1 つ決めるためのキー。**省略時は従来どおり全リポジトリが候補**になり分類 LLM に渡る（候補が多いと精度もトークンも悪化する）。マッチしたグループが候補ゼロに縮んだ場合（`repos` が空／存在しない名前だけ）も「マッチしなかった」扱いでここへ落ちる。**このキーを置いても `[llm]` は省略できない** —— 必須判定は**宣言された候補数の素朴なカウント**（`config.repos.len() > 1`）で、このキーも `[[channel_groups]]` も読まない。したがって「全グループが 1 件ずつ挙げ、かつこのキーも設定済み」のように**分類器に到達しえない構成でも必須判定は成立する**。緩めるには到達可能な経路の証明が必要になるので、判定は意図的にそれより粗い。**存在しない名前を指すと起動しない** —— `initialize` がマージ後の候補一覧に対して検査するので `CONFIG_INVALID` になる（`[[channel_groups]]` の参照整合と同じ扱い）。`config validate` も同じ検査を持つが、`[[repos]]` 省略時は候補が確定しないため initialize まで保留される。空文字も拒否される（「フォールバックを置いたつもり」を黙って無効にしないため） |
| `[llm]` | テーブル | なし（省略可、#119） | リポジトリ分類。`api`（`"chat"` 既定 / `"decisions"`、#723）/ `base_url`（chat）/ `endpoint`（decisions。省略時は OpenRouter の Decisions API）/ `model` / `api_key` / `confidence_threshold`（既定 0.6、未満はエフェメラル選択へ。decisions で「どれも当てはまらない」が選ばれたときもエフェメラル選択へ）。**省略時は config.toml の `[llm]`（initialize で供給）が default になる**（`api_key_ref` 必須 — キーなし供給は採用されない。`confidence_threshold` は既定 0.6）。明示した場合はそちらが優先。**返信要否判定（`reply_check_threshold` の行）にも同じ設定を使う**。メンションに答える workflow がある、または候補 2 件以上で、どちらにも無ければ initialize が `CONFIG_INVALID` |
| `api_url` | string | `https://slack.com/api` | Web API ベース URL（テスト用上書き） |
| `max_retries` | int | 3 | リトライ可能な API 失敗の最大再試行回数。**ただし 1 回の呼び出しで眠れる合計は 90 秒**で、次の待ち時間がそれを超えるなら再試行せず本当の原因を返す（スロットルの `retry-after` が長いときに「ハングしたように見える」のを避けるため）。したがって `max_retries` を大きくしても待ち時間の合計はこの予算で頭打ちになる |

## `[prompts]`（task-source-slack、#318）

このプラグインが送るプロンプト文の上書き。組み込みデフォルトは `plugins/task-source-slack/src/defaults.toml` にバイナリ埋め込みされており、このテーブルは**キー単位の上書き**である（未指定キーは組み込みのまま）。**キー名がそのまま設定キー**である。

| キー | 用途 | プレースホルダ |
|---|---|---|
| `reply_instructions` | 返信案作成の指示（`Task.instructions` として帯域外配送される）。**profile 既定**: `answer`、および kind 不明・不在のときのフォールバック。**このキーは `answer` の既定であると同時に、このプラグインが指示文を持たない kind のフォールバック**でもある（`design` を指定した Slack workflow、profile 無しの workflow）。そのため**ツールの可否を主張してはいけない** — `answer` はファイル編集もシェルも拒否されるが、`design` はどちらも拒否されず、profile 無しは deny が 1 つも付かない。書けるのは「このタスクの成果物は何か」だけである。変更・コミット・PR 作成を求める文を書くと、`answer` のエージェントが試みて失敗する（#527。返信が 1 つも出ないまま `FAILED` になった） | — |
| `implement_instructions` | **profile 既定**: `implement`。実装して PR を作り、その URL を報告文に含めさせる | — |
| `triage_instructions` | **profile 既定**: `triage`（`:books:` の起票フロー、#450）。Issue を起票し、その URL を報告文に含めさせる | — |
| `reply_style_suffix` | `reply_style` が設定されているときだけ `reply_instructions` に追記される | `{style}` |
| `body_template` | ペインに表示されるタスク本文。メンション由来のタスクでは `{text}` は元メッセージから **自分（`target_user_id`）宛のメンションタグを除いた**もの（#632。生の `<@U…>` を見せるとエージェントが本人名義の返信に写す）。チャンネル監視のタスクは bot 名義で答えるので、運用者宛のタグも内容として残る | `{sender}` `{channel}` `{text}` |
| `body_attachment_header` | 添付ファイルセクションの見出し。メッセージが添付を持つときだけ出る。**既定文は 2 つのことを言っており、どちらも振る舞いである**: ①「the content was not handed over」—— このプラグインは `files:read` を持たないので中身をダウンロードしない。言わないとエージェントが内容を推測して返信する（実機で踏んだ: 「md ファイルにしました」というメンションが本文だけのタスクになった）。**文中で指してよいのは、そのプロンプトに実際に書かれているものだけである** —— エージェントが読むのは指示文と本文だけで、`totsuka` というシステムも「タスク」という作業単位も、そこからは見えない。初期の 2 案（「totsuka は中身を取得していません」「このタスクに含まれていません」）はどちらもこれを踏み、読み手が識別できないものを主語にしていた。他のプロンプト既定値はどれもこの規律を守っている。②「where a line carries a link, fetch the file from it yourself」—— **エージェント自身の Slack ツール（MCP 等）は permalink から file id を切り出して中身を読める**（これも実機で確認。`answer` profile の deny セットと plan モードの下でも通った）。**条件形なのは `permalink` が `Option` だから** —— Slack が返さない添付では行にリンクが出ないので、無条件に「リンクから取れ」と書くと存在しない handle を指すことになる。①だけを書いていた頃の文面は、唯一動く経路からエージェントを遠ざけていた。上書きするなら**両方**残すこと。既定文がツール名を出さないのは意図的で、名指しすると持っていないエージェントに存在しない道具を探させる。**このキーだけ見出しと括弧内で言語が違う**のも意図的で、見出しはペインを見る人間が読むラベル（利用者の言語）、括弧内はエージェントへの指示（英語）である —— 分類の根拠はキー名ではなく「その文が誰に話しかけているか」（[ADR-0054](/decisions/adr-0054-prompt-language-policy.md) の Amendment） | `{count}` |
| `body_attachment_line` | 添付 1 行ぶん。`{file}` は名前・MIME・サイズ・permalink を**組み立て済み**で渡る（`mimetype` / `size` / `permalink` はどれも欠けうるので、4 つのプレースホルダにすると空の `（・）` が残る。`body_thread_line` と同じ作法） | `{file}` |
| `body_thread_permalink` | **親スレッドの permalink セクション**（#683）。メンションがスレッド内の返信だったときだけ出る。トップレベルのメンションはスレッドの根そのものなので、その permalink は `Task.url` が既に持っており、セクションは出さない（同じ URL を 2 箇所に書かない）。**接頭辞つきタスクが root でない返信に付いた場合も出さない**（#393 D6 / #397）—— そこでは `thread_context` が「指されていない会話だから渡さない」と決めてスレッド文脈を空にしており、入口だけ渡せば withhold した判断を裏口から戻すことになる。スレッド文脈と本キーは会話についての 1 つの言明であって、別々に判断しない。**括弧内の文が本体である** —— `Task.url` はメンション自身を指すので、スレッドの 2 通目以降でメンションされたエージェントは会話の入口を知らない。本文に入るスレッド文脈は直近 `thread_context_limit` 件の**窓**であって、その外側へ辿る手段ではない。既定文は「文脈は窓である／この URL がその外側への入口である」と明言する — 落とすと、切り取られた会話をそのまま全体だと思って答えるエージェントに戻る。「any thread context below」と条件形で書いてあるのは、下のセクションが常に本文とは限らないため（`conversations.replies` が失敗すると `body_thread_unavailable` に差し替わる。そこではこのリンクの価値はむしろ上がる）。`body_attachment_header` と同じく**見出しは利用者の言語・括弧内は英語**（[ADR-0054](/decisions/adr-0054-prompt-language-policy.md) の Amendment） | `{url}` |
| `body_thread_header` | スレッド文脈セクションの見出し | `{count}` |
| `body_thread_line` | スレッド文脈 1 行ぶん | `{line}` |
| `body_thread_unavailable` | 文脈取得に失敗したときにセクションごと差し替わる文 | — |
| `classifier_system` | リポジトリ分類 LLM の system プロンプト | `{repo_names}` |
| `classifier_user` | 同 user メッセージ | `{mention_text}` `{thread_context}` `{catalog}` |
| `classifier_correction` | 応答が JSON として壊れていたときの再試行ターン | — |
| `reply_check_criteria` | **返信要否判定の基準**（[ADR-0120](/decisions/adr-0120-slack-reply-check.md)）。両方の backend が読む —— chat は `reply_check_system` の `{criteria}` に、decisions はそのまま質問文になる。組み込みは「共有・FYI・Cc・お知らせ・会議の案内・お礼だけ・軽い依頼・完了報告をリアクションで求める作業依頼・bot の依頼や確認依頼は `no_reply`、人間の依頼・質問・確認依頼はすべて `reply`、迷ったら `reply`」。**組織固有の絵文字名（完了報告に使うもの）はここに書き足す** —— 組み込みはそれを知らない | — |
| `reply_check_system` | 返信要否判定の system プロンプト（chat のみ）。回答形は `{"reply": "reply" \| "no_reply", "confidence", "reason"}` で、`reason` はメンションと同じ言語の 1 文（DM に載る） | `{criteria}` |
| `reply_check_user` | 同 user メッセージ（chat のみ）。`{sender}` は `bot` / `human` | `{sender}` `{mention_text}` `{thread_context}` |
| `reply_check_correction` | 返信要否判定の応答が JSON として壊れていたときの再試行ターン（chat のみ） | — |

注意点:

- **`{text}` は `>` 引用済みで渡る。** 改行から `\n> ` への書き換えは展開**前**に Rust 側で行うので、先頭の `> ` を落としたテンプレートを書いても継続行は壊れないし、`> ` を残すテンプレートが二重引用になることもない。
- **`{text}` `{thread_context}` `{catalog}` は Slack の投稿者が内容を決められる。** 展開はシングルパスなので、本文に `{catalog}` と書かれたメンションはその文字列として挿入されるだけで、候補リスト差し込みにはならない。
- `classifier_system` の既定値は JSON 出力形の `{"repo": string, ...}` をリテラルに含む。プレースホルダ名は識別子（`[A-Za-z_][A-Za-z0-9_]*`）に限られるので、これは中身として素通しされる。
- 未知のプレースホルダはそのまま出力され、`initialize` 時に警告としてログに出る。**エラーにしないのは意図的である**（このプラグインは `config/validate` フックを持っているのでエラーにもできる）— 未知キーはそのまま描画されるので症状はドラフト中に見える `{token}` である。core 側の `rubric` がこれをエラーにするのは、あちらが llm 検収の判定条件で、壊れた症状が「検収が緩くなる」だけだからである。
- **`reply_check_criteria` の悪い上書きは、メンションを黙って落とす方向に効く。** 返信不要と判定されたメンションはタスクにならない（DM は届き、リアクションで救える）。基準を広げすぎたと思ったら、まず DM の理由を読むこと。
- ここは **LLM 向けのプロンプトのみ**である。悪い上書きは分類の劣化（スレッド内ピッカーへフォールバックする）や返信案の質低下に留まり、完了検知は壊せない。この危険度の違いが、core 側の上書き面を #465 で削除しつつ**このテーブルを残した**理由である。

# `[discord]`（task-source-discord、#618）

```toml
[discord]
bot_token = "op://Dev/Discord/bot_token"   # 必須
operator_user_id = "111111111111111111"    # 必須。自分の Discord ユーザー ID
```

`[discord]` の全キー（`deny_unknown_fields`。導入手順は [Discord セットアップ Quickstart](/operations/discord-quickstart.md)）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `bot_token` | string | 必須 | Bot Token（Developer Portal → Bot）。`op://` 参照推奨。**ユーザートークンという選択肢は無い** —— Discord は通常アカウントの自動化を禁止しているので、アプリが投稿できるのは bot 名義だけである |
| `operator_user_id` | string | 必須 | 自分の Discord ユーザー ID。**起動者ゲートの比較対象そのもの**で、既定ではこの id の投稿だけがタスクを起こす。**全桁が数字**（snowflake）で、開発者モードの「ID をコピー」で取る。username を書くと起動時に弾かれる —— 弾かないと誰にも一致せず、「誰も使っていない監視」と見分けがつかなくなる |
| `api_url` | string | `https://discord.com/api/v10` | REST のベース URL。テスト用の差し替え口 |
| `source_name` | string | `discord` | このソースインスタンス名（`Task.source` に入る） |
| `max_retries` | int | 3 | 再送可能な REST 失敗の再試行回数 |
| `watch_backfill_limit` | int? | 100 | [起動時バックフィル](/glossary/startup-backfill.md)が 1 チャンネルあたり読み直す件数。**Discord の上限は 100** で、超える値は起動時に拒否される —— 通すと毎回 400 になり、warn 1 行のあとバックフィルだけが黙って無効化される。`0` も拒否 |
| `watch_backfill_max_age_hours` | int? | 24 | 同バックフィルが遡る時間の上限。`0` は拒否 |

トリガは `trigger = { channel = "…", channel_name = "…", repo = "…" }`（+ 任意の `from`）で、[チャンネル監視トリガ](/glossary/channel-watch.md)の語彙は Slack と共通。**このソースにはトリガ種別がこれしか無い**ので、監視ワークフローが 1 本も無い設定は起動時エラーになる（何もしないまま起動するのは常に間違い）。

# `[routine]`（task-source-routine、#918）

routine（定期実行）は**ファイル**で定義し、`config.toml` には置かない（[ADR-0117](/decisions/adr-0117-routines.md)）。routine 1 つ = `<config dir>/routines/<host>/<name>.md` 1 ファイルで、`<host>` は `hosts/<host>.toml` と同じ名前（[ADR-0106](/decisions/adr-0106-per-host-config-file.md)）。`<config dir>` は `--config` があればその親、無ければ `$XDG_CONFIG_HOME/totsuka`。自分の host のディレクトリが無いマシンでは何も走らない。

```markdown
---
repo: my-repo              # 必須。[[repositories]] の name と完全一致
schedule: "0 9 * * 1-5"    # 必須。cron 5 フィールド（分 時 日 月 曜日）、ローカル時刻
workflow: routine          # このソースを名指す workflow が 1 つなら省略可
catchup_window: 6h         # 省略時は [routine].catchup_window
enabled: false             # 省略時 true。false はスケジュールだけを止める（手動実行は可）
---
依存関係の更新を確認して、必要なら PR を出してください。
```

- frontmatter は YAML ではなく平らな `key: value` 行。値は `"…"` / `'…'` で囲んでよく、空白の後の `#` はコメント。**未知のキー・同じキーの重複・必須キーの欠落・空の本文はその routine のエラー**（ログに 1 回 warn し、他の routine は止めない）
- `schedule` の各フィールドは `*`・数値・`a-b`・`*/n`・`a-b/n`・カンマ区切り。曜日は `0`–`7`（0 と 7 が日曜）。日と曜日の両方を制限すると**どちらかに合えば**走る（`*` で始まるフィールドは制限に数えないので、`0 9 */2 * 1` は「奇数日かつ月曜」）。`MON` などの名前と `@daily` は使えない
- 30 秒ごとにディレクトリを読み直すので、編集は再起動なしで効く。時差は起動時に 1 回取るので、**夏時間の切り替えは次の起動まで反映されない**
- **逃した実行（PC のスリープ・停止、`run` の停止中）は `catchup_window` 以内の直近 1 回にまとめて**、戻ったときに 1 回だけ走る。それより古い回は捨てる。`0` は「時刻どおりの分だけ」。**ファイルを書いた時刻（分に切り捨て）より前の回は取り戻さない** —— 作ったばかり・`enabled` に戻したばかり・編集したばかりの routine が、直前に過ぎた回をすぐ走らせることはない
- **前回の実行が終わっていなければ（入力待ちも含む）その回は飛ばす**（キューに積まない）。手動実行（`totsuka routine run <name>`）も同じで、実行中なら断られる。手動実行は定期の回を消費しない

`[routine]` の全キー（`deny_unknown_fields`）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `catchup_window` | string | `24h` | 逃した実行を取り戻す範囲。`0` / `90m` / `24h` / `7d` の形。routine 自身の `catchup_window` が勝つ |
| `source_name` | string | `routine` | このソースインスタンス名（`Task.source` に入る） |

routine の workflow は `source = "routine"` の `[[projects]]` を名指す。**このソースは何も publish しない**ので `output = "none"`。無人で走るので **`profile = "unattended"`** を使う。`design` / `implement` は完了時に pane 上で人間の承認を待ち、`answer` / `triage` は既定の出力が `source` で弾かれ、profile を書かない明示記法には許可の設定が入らず claude が許可プロンプトで止まる:

```toml
[plugins.routine]
enabled = true
kind = "task_source"

[[projects]]
name = "routines"
source = "routine"

[[workflows]]
name = "routine"
projects = ["routines"]
trigger = {}               # キーは読まない。書くと起動時エラー
agent = "herdr"
profile = "unattended"     # implement・output none・許可プロンプトなし・完了承認なし
```

# `[herdr]`（agent-ide-herdr）

全キー（`deny_unknown_fields`。ネストした `[layout]` にも効く）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `socket_path` | string? | なし | herdr ソケットの明示パス。解決順の最上位 |
| `session` | string? | なし | 名前付きセッション（`~/.config/herdr/sessions/{name}/herdr.sock` に解決）。`socket_path` 未設定時に使う |
| `[layout]` | テーブル | 下記の既定 | dispatch した pane の配置（#356、下記） |
| `[kind_map]` | テーブル | `{}` | 実行ファイル名 → herdr の `kind` の写像（[ADR-0032](/decisions/adr-0032-herdr-protocol-17.md) D-1、下記） |
| `[identity]` | テーブル | `{ enabled = true }` | dispatch が「どのリポジトリの・どのタスクか」を herdr へ報告するか（#417、[ADR-0039](/decisions/adr-0039-herdr-sidebar-identity.md)、下記） |
| `request_timeout_secs` | int | 30 | herdr socket 呼び出し 1 本あたりのタイムアウト |

ソケットの解決順: `socket_path` > `session` 名 > `HERDR_SOCKET_PATH` > `HERDR_SESSION` > 既定 `~/.config/herdr/herdr.sock`。

**herdr は 0.7.5 以降が必要。** それより古い herdr に対しては `initialize` が
`CONFIG_INVALID` で初期化を拒否し、`totsuka config validate` / `doctor` がバージョンを名指しで報告する
（[ADR-0032](/decisions/adr-0032-herdr-protocol-17.md) D-6）。判定は **`ping` の `version` の semver
比較**で、`protocol` 整数は見ない（#520）。**上限は無い** — 新しい herdr を拒否することはない。

## `[herdr.identity]` — サイドバーに出す identity の報告（#417）

```toml
[herdr.identity]
enabled = true   # 既定
```

dispatch が `workspace.create` の直後（`agent.start` の**前**）に、workspace と root pane の**両方**へ
metadata token を報告する。`$name` の解決先が spaces 行では workspace、agents 行では pane なので、
片方だけでは片方のパネルしか直らない。

| token | 値 |
|---|---|
| `totsuka_task` | `Task.id` を**そのまま**（**表示しない**機械識別子で、比較に使うので整形も切り詰めもしない。herdr の上限 80 文字に収まらない id は**送らない** — 切れた識別子は無い識別子より悪く、label 経路が正しいフォールバックになる） |
| `repo` | `[[repositories]].name`（プロトコル 0.4.1 未満のオーケストレータからは届かないので省かれる） |
| `task` | タスクのタイトル（**表示用**なので空白を畳んで 79 文字 + `…`） |
| `mode` | `plan` / `implement` |

**サイドバーの行構成は totsuka が書き換えない。** `~/.config/herdr/config.toml` は herdr と運用者のもので、
貼るスニペットは [herdr サイドバーに repo / タスクを出す](/operations/herdr-sidebar-setup.md)、
書ける値は [herdr サイドバー設定](/references/herdr-sidebar-config.md) にある
（[ADR-0039](/decisions/adr-0039-herdr-sidebar-identity.md) D6）。
**スニペットを入れていない環境では、報告しても行は増えない**（label だけは変わる）。

報告が**両方成功したときだけ**、workspace の label を `{repo}: {タイトル}` に rename する（D4）。
`workspace.create` が書く `totsuka {task.id}` は #417 以前とバイト同一なので、
所有マーカーは workspace の最初の瞬間から存在し、rename に失敗しても機械 label が残る。
`repo_name` が無ければ rename しない。

**報告の失敗は dispatch を落とさない**（`tracing::warn!` のみ）。identity は装飾で、
herdr が一瞬詰まっただけで走れるタスクを失うほうが高くつく。

`enabled = false` で報告が止まり、**#417 以前と完全に同じ挙動に戻る**。

## `[herdr.kind_map]`（実行ファイル名 → herdr の `kind`）

protocol 17 の `agent.start` は**実行ファイルを `kind`（21 値の enum）から決める**ため、プラグインは
`[tools]` が解決した `program` をそのまま起動できず、**ファイル名**を herdr の語彙へ翻訳する。
`claude` / `codex` / `opencode` はそのまま通るので、通常このテーブルは要らない。

必要になるのは**ラッパースクリプト**のように herdr が知らない名前のときだけ:

```toml
[herdr.kind_map]
my-claude = "claude"
```

- キーは**ファイル名**と比較する（パスではない）。`/opt/bin/my-claude` は `my-claude` で引く
- 値の検証はしない。未知の `kind` は herdr が `agent.start` で拒否する。21 値の enum をこちら側に
  複製すると、上流が増やしたときに黙って食い違うため
- `[tools]` レジストリ側には置かない。`[tools]` は agent_ide 非依存の共有設定で、herdr 固有の語彙を
  そこへ持ち込むと orca しか使わない構成にも漏れる

## `[herdr.layout]`（pane の配置、#356）

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `shell` | bool | `true` | 併設シェル pane を出すか。`false` ならエージェント全画面になり、`direction` / `ratio` は無視される |
| `direction` | `"down"` \| `"right"` | `"down"` | 分割方向。herdr の `SplitDirection` そのままで、**他の値は `initialize` でエラー**（`up` / `left` は herdr に存在しない） |
| `ratio` | float | `0.8` | **エージェント側**の取り分。**範囲検査はせず** herdr へそのまま送る |

- 既定は「エージェントを上 80% / シェルを下 20%」。#356 以前は herdr の既定（右分割 0.5）が漏れており、
  エージェント pane の幅は実測 123 桁だった。**この変更で既存ユーザの画面は変わる**（視覚のみ。データ・フロー・完了検知に影響なし）。
- **併設シェルには hook 環境変数が渡らない**（`TOTSUKA_HOOK_TOKEN` を含む）。人間が直接叩くシェルに
  ベアラトークンを常駐させないため（[hook のセキュリティ](/security/hook-security.md)）。エージェント pane には従来どおり載る。
- **レイアウト適用の失敗は dispatch を落とさない**。警告を出して続行し、シェルなし（またはherdr の既定配置）に落ちる。
  `ratio` が不正で herdr が拒否した場合もこの経路になる。

# `[orca]`（agent-ide-orca）

全キー（`deny_unknown_fields`。ネストした `[orca.layout]` / `[orca.identity]` にも効く）。詳細は [agent-ide-orca](/components/agent-ide-orca.md):

```toml
[plugins.orca]
enabled = true
kind = "agent_ide"

[orca]                      # すべて省略可
# orca_bin = "orca"
# request_timeout_secs = 30

[orca.layout]
# shell = false
# direction = "vertical"    # "horizontal" / "vertical"（orca の terminal split の語彙）

[orca.identity]
# enabled = true
```

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `orca_bin` | string | `"orca"` | `orca` CLI の実行ファイル（PATH 上の名前か絶対パス） |
| `request_timeout_secs` | int | `30` | `orca` 1 回の呼び出しの上限秒。超えたらプロセスを止める。`terminal wait --timeout-ms` / `terminal send --wait-submit` のように自分で待ち時間を指定する呼び出しだけは、「その待ち時間 + 10 秒」とこの値の**大きいほう**で止める（足し算ではない） |
| `[layout]` | テーブル | 下記 | エージェントのタブの配置 |
| `[identity]` | テーブル | `{ enabled = true }` | dispatch がタスク名を orca のサイドバーへ出すか |

`[orca.layout]`:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `shell` | bool | `false` | エージェントの端末から併設シェルを分割するか。**herdr（既定 `true`）と逆**である —— orca はタスクの worktree をサイドバーに出し、端末はそこから 1 クリックで開けるため。分割すると orca のフォーカスも新しい pane へ移る |
| `direction` | `"horizontal"` \| `"vertical"` | なし（orca の既定） | `terminal split --direction` の値。閉じた集合なので、綴り違いは `initialize` でエラーになる（分割そのものは best-effort） |

`[orca.identity]`:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `enabled` | bool | `true` | worktree の表示名を `{repo}: {title}` にする（herdr の `[herdr.identity]` と同じ役割）。拒否されても dispatch は失敗しない |

- **前提: 対象リポジトリを orca に登録しておく**（`orca repo add --path <repository>`）。未登録だと dispatch はその旨のエラーで失敗する。
- **廃止キーは名指しで拒否される。** `agent` / `setup` / `repo_selector` / `plan_prompt_prefix` / `poll_interval_ms` は、それぞれ代わりの設定（`[tools]` / `default_tool` など）を案内する文面で `initialize` が落とす。

# `[rex]`（agent-ide-rex）

全キー（`deny_unknown_fields`）。詳細は [agent-ide-rex](/components/agent-ide-rex.md):

```toml
[plugins.rex]
enabled = true
kind = "agent_ide"

[rex]                       # すべて省略可
# rex_bin = "rex"
# request_timeout_secs = 30
```

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `rex_bin` | string | `"rex"` | `rex` CLI の実行ファイル（PATH 上の名前か絶対パス）。Rex は `rex` を自分の端末の中でしか PATH に入れないので、既定の `rex` が見つからなければ Mac アプリ内の `/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex` を使う |
| `request_timeout_secs` | int | `30` | `rex` 1 回の呼び出しの上限秒。超えたらプロセスを止める。`rex wait --for <n>s` だけは「n + 10 秒」とこの値の**大きいほう**で止める |

- **前提: Rex のサーバーが動いていること**（Rex アプリを起動しておく）。リポジトリの登録のような前準備は無い。
- タスクごとに Rex のセッションを 1 つ作り（表示名 `{repo}: {title}`）、エージェントの端末をその中に開く。layout / identity のキーは無い。
- 通知やタスク行のクリックでアプリのセッションまで切り替えるには、Rex の設定で **Remote Control** を有効にする。無効でもブロックの前面化と Rex アプリの前面化までは行う。

# `[macos]`（notifier-macos）

macOS の通知の設定。**メニューバーアプリも同じ `[macos]` を読む**（[macos-app](/components/macos-app.md)）—— アプリは `run` の通知を自分の名義で出すときに `filter` を通し、通知やタスク行のクリックで、herdr のワークフローなら `activate_bundle_id` のアプリを前面に出す（`agent` が orca / rex のワークフローでは Orca / Rex アプリを前面に出し、このキーは読まない）。

**`[macos]` を書くには `[plugins.macos]` の宣言が要る**（無いと `config validate` が「unknown top-level table」で落とす）。アプリの通知だけを使い、notifier プラグインは動かさないなら、`enabled = false` で宣言すればよい（実測で `config validate` が通る）:

```toml
[plugins.macos]
enabled = false             # アプリだけで通知する。CLI の run でも通知したいなら true
kind = "notifier"

[macos]
backend = "terminal_notifier"            # クリックで pane を開く（下記）
activate_bundle_id = "org.alacritty"     # 環境依存

[macos.filter.events]                    # 全ワークフローに効く。既定は全部 on
done = false

[macos.filter.workflows.slack-reply]     # ワークフロー別。全体より優先される
waiting_input = false
```

全キー（`deny_unknown_fields`。ネストした `[macos.filter.*]` にも効く）。**ただし未知キーを拒否するのは有効な notifier プラグインだけ**である —— `config validate` は無効なプラグインを起動しないので、上の `enabled = false` の形では `donee = false` のような綴り違いも通り、アプリは知らないキーを黙って無視する（実測）。アプリだけで使うなら、キー名をこの表から写すこと。詳細は [notifier-macos](/components/notifier-macos.md)、クリックで pane を開く設定は [click-to-focus の導入手順](/operations/click-to-focus-setup.md):

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `backend` | `"osascript"` \| `"terminal_notifier"` | `"osascript"` | 通知の出し方。`osascript` はいつでも使えるが、クリックしても pane は開かない。`terminal_notifier` はクリックで `click_command` を実行し `activate_bundle_id` を前面に出す（`terminal-notifier` が無ければ送信ごとに `osascript` へ落ちる） |
| `osascript_bin` | string | `"osascript"` | `osascript` の実行ファイル |
| `terminal_notifier_bin` | string | `"terminal-notifier"` | `terminal-notifier` の実行ファイル |
| `activate_bundle_id` | string? | なし | クリックで前面に出す GUI アプリの bundle id（例 `org.alacritty`）。未設定なら notifier プラグインは前面化しない。アプリは orca / rex のワークフローではこのキーに関係なく Orca / Rex を前面に出す |
| `click_command` | string | `"totsuka focus {task_id}"` | クリックで実行するシェルコマンド。`{task_id}` はシェル引用して埋め込まれる。空文字列でクリック時の実行を無効にする |
| `[filter.events]` | テーブル | 全部 on | 全ワークフロー共通の、イベントごとの on/off |
| `[filter.workflows.<name>]` | テーブル | なし | ワークフロー別の on/off。`[filter.events]` より優先される |

`[filter.events]` と `[filter.workflows.<name>]` に書けるキーは同じ 6 つ（`bool`、書かなければ上位の設定に従い、最後は on）: `waiting_input` / `done` / `failed` / `pending` / `escalated` / `verification_pending`。

**入れ子は `[macos.filter.events]` であって `[macos.notifier.filter.events]` ではない。** `[macos]` の中身がそのまま設定になる。

# 例

`[Spec §4.6/§4.9](/product/orchestrator-spec.ja.md)` の例は `totsuka setup` の雛形末尾の**レシピ集**にコメントアウトで含まれる。設計→実装ハンドオフの典型（**GitHub のみ**。Notion のページは全ワークフローを通して 1 回しか実行されないので、design を通ったページを implement が拾うことは無い —— [ADR-0064](/decisions/adr-0064-notion-at-most-once.md)）:

```toml
[[workflows]]
name = "design"
projects = ["tomo-prj"]
trigger = { status = "Ready to design" }
profile = "design"
agent = "herdr"
on_success = { status = "Design review" }

[[workflows]]
name = "implement"
projects = ["tomo-prj"]
trigger = { status = "Ready to implement" }
profile = "implement"
agent = "herdr"
on_success = { status = "In review" }
```

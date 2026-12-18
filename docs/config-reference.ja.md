> 🌐 [English](config-reference.md) · **日本語**
> _英語版が正(canonical)です。差分がある場合は英語版を参照してください。_

<!-- generated-from: ai-docs/development/config-reference.md sha256:bbcc428bd5feaa4c15542f9b87c07b65aa973bba96ad87224d228cc3e1cbe056 -->

# 設定リファレンス

`config.toml` の全キー —— totsuka 自身のものと各プラグインのもの —— を、型・既定値・意味とともに示す。

## ファイルの場所

**1 回の起動で読む設定ファイルは 1 本だけ**である。既定は `$XDG_CONFIG_HOME/totsuka/config.toml`（`~/.config/totsuka/config.toml`）で、`--config` や `hosts/<host>.toml` があればそちらが代わりに読まれる。

- `--config <path>` で場所を上書きできる
- マシンごとに別ファイルを置ける（下の「どのファイルが読まれるか」）
- プラグイン個別設定は同じファイルのトップレベル `[<name>]` テーブル。totsuka は中身を解釈せずに保持し、シークレットを解決してからプラグインへ渡す

`plugins/{name}.toml` への分離は無くなった。残っていても読まれず、エラーにもならないので、設定を移したら消すこと。

### どのファイルが読まれるか

**1 回の起動で読むのは、次のうち最初に当てはまった 1 本だけ**である。マージや include はしない。

1. `--config <path>` の指定
2. `$XDG_CONFIG_HOME/totsuka/hosts/<host>.toml` が存在すれば、それ
3. `$XDG_CONFIG_HOME/totsuka/config.toml`

`<host>` はホスト名の最初の `.` より前を小文字にしたもの。例: `M2.local` → `hosts/m2.toml`。ホスト名が取れない・空・`/` を含むときは 2 を飛ばす。

```text
~/.config/totsuka/          # dotfiles で全マシン共有してよい
├── hosts/
│   ├── macbook.toml
│   └── mac-mini.toml
└── config.toml             # 一致する hosts/ ファイルが無いマシンの既定
```

- **どれが選ばれたかは `totsuka doctor` の `config-file` 行**に host キーとともに出る。`hosts/` があるのに一致するファイルが無く `config.toml` に落ちたときは warn になり、`hosts/` の中身を列挙する。macOS のホスト名はネットワークで変わりうるので、気付かないまま別の設定で動くのを防ぐため
- `totsuka run` も起動時に `config: <path> (host=<key>)` をログに出す
- `setup` / `plugin install|uninstall|enable|disable` は選ばれたファイルへ書く。`hosts/` のファイルを新規作成することはない（どれも無ければ従来どおり `config.toml` を作る）
- このディレクトリには設定以外のファイルを置かないので、`~/.config/totsuka/` をディレクトリごと symlink（GNU Stow 等）してよい。`setup` の書き込みは実体ディレクトリ内の一時ファイルの rename で完結し、symlink を壊さない

`totsuka setup` が雛形を書き出す。**このページが記述するキーはすべてその雛形にコメント付きで入っている**（1 キー 1 行の要約つき）ので、設定を探すときはこのページより先にファイルを開くほうが早いことが多い。`totsuka config validate` で検証し、`totsuka config show [--redacted]` で表示する。

## シークレット参照

**平文のシークレットを設定に書かない。** 文字列値は次のいずれかにできる。

| 形式 | 解決元 | 使いどころ |
|---|---|---|
| `op://<vault>/<item>/<field>` | 1Password | **通常はこれ。** macOS 以外でも動く |
| `bw:<item>/<field>` | Bitwarden | `op://` と同じ役回りの、Bitwarden 版。`BW_SESSION` の export が要る |
| `cmd:<command>` | コマンドの標準出力 | 別ツールが管理・ローテートする credential（例 `cmd:gh auth token`） |
| `${ENV_VAR}` を含む文字列 | 環境変数 | すでに export してある値を使うとき。`totsuka setup --secret-backend env` が書く名前は `TOTSUKA_SECRET_<ACCOUNT>` で、この接頭辞は他の未知の `TOTSUKA_*` が受ける「unknown environment override」警告から除外されている |
| `keychain:<service>/<account>` | macOS Keychain | macOS 専用 |
| `secret:<name>` | ランチャーが `totsuka run --secrets-stdin` に渡す値 | 機密を自分で持つアプリが `totsuka` を起動するとき |

`~` と `${ENV}` はパスでも展開される。

**`op://`** は 1Password CLI を呼び出す形式で、事前に `op signin` 済みであることを前提とする。どちらの設定ファイルの**任意の文字列値**でも使え、CLI がクロスプラットフォームなので macOS 以外でも動く（`keychain:` が macOS 専用のほう。`${ENV_VAR}` と `cmd:` はどこでも動くが、値を持つのは環境や別ツールである）。CLI 未導入・item 不在・未サインインは、それぞれ具体的で行動につながるエラーになる。`totsuka doctor` が 1Password を検査するのは、設定に `op://` 参照が実際にあるときだけである。

**`bw:`** は Bitwarden CLI を呼び出す形式で、`bw:totsuka-slack/password` は `bw get password totsuka-slack` になる。`<field>` は `bw get` の object 名（`password` / `username` / `totp` / `uri` …）なので、**指定の仕方が CLI をそのまま叩くときと一致する**。語彙はこちらで検査しないので、`bw` が対応した object はそのまま使える。**分割は最後の `/`** で、アイテム名に `/` を含めてよい —— `bw:github.com/myorg/password` はアイテム `github.com/myorg`、フィールド `password` である。`keychain:` とは逆（あちらは**最初の** `/` 以降がすべて account）なので注意する。

Bitwarden には常駐セッションが無いため、**`BW_SESSION` の export が要る**。`bw unlock` を実行し、表示されたセッションキーを export したシェルから `totsuka run` を起動する。未設定のときは `bw` を起動せずにその場でエラーになる —— `bw` はマスターパスワードを標準入力から訊くので、常駐している `totsuka run` がそのプロンプトに当たると画面に何も出ないまま止まってしまう。アイテム名が複数のエントリに一致した場合は、アイテムの id で指定するよう案内するエラーになる。`totsuka doctor` が Bitwarden を検査するのは設定に `bw:` 参照が実際にあるときだけで、`bw status` が `unlocked` を返したときにのみ使用可能とみなす。

**この形式ではカスタムフィールドを扱えない**（Bitwarden CLI に 1 コマンドで取得する手段が無いため）。その場合は `cmd:` を使う:

```bash
cmd:bw get item totsuka-slack | jq -r '.fields[]|select(.name=="api_token").value'
```

**`cmd:`** はコマンドを `/bin/sh -c` で実行し、その標準出力を秘密値として使う（末尾の改行は除去される）。`token = "cmd:gh auth token"` のように、**別のツールが管理・ローテートしている credential** 向けである — 毎回その時点の値を取るので、コピーが黙って古くなることがない。非ゼロ終了や空出力は起動時エラーで、stderr の先頭行を引用する（標準出力はどこにも引用しない）。コマンドが走るのは `totsuka run` がシークレットを解決するときだけで、パースや `config show` では実行されない。

**コマンド文字列に秘密を直書きしないこと。** 参照文字列は設定の一部としてエラーメッセージに引用されうる。「設定に平文の秘密を書かない」規則はコマンド文字列にも及ぶ — 秘密はコマンドに**取得させる**のがこの形式の目的である。

**`secret:<name>`** はストアではなく値の名前を指す。機密を自分で持つランチャー（メニューバーアプリなど）が `totsuka run --secrets-stdin` を起動し、標準入力に 1 行で JSON オブジェクト `{"<name>": "<value>", …}` を書いて改行する。`totsuka` はその 1 行目だけを読み、入力の終わりは待たないので、ランチャーはパイプを開けたままでよい。`<name>` に使えるのは `A–Z`・`a–z`・`0–9`・`_`・`.`・`-`。

- **`--secrets-stdin` を付けた run はシークレットストアを一切開かない。** `keychain:`・`op://`・`cmd:`・`bw:` の参照はエラーになる（コマンドは実行されず、CLI も起動されない）。そのようなランチャー向けの設定は全部 `secret:` で書く。`${ENV}` は使える
- 1 行に含まれない名前はエラー。設定が使わない名前は無視される
- `--secrets-stdin` を付けずに `secret:` を解決しようとすると、「その方法で値を渡すか、別の形式を使う」エラーになり、`totsuka run` は終了コード 4 で止まる
- 1 行が不正なとき（標準入力が端末、改行の前に入力が終わった、JSON オブジェクトでない、値が文字列でない）も終了コード 4。エラーは 1 行の中身を引用しない
- `--dry-run` でも 1 行を読む。プラグインは起動されるので、その設定が使う名前は渡す必要がある
- `totsuka doctor` と `totsuka config validate` も `--secrets-stdin` を受け付ける。同じ 1 行を渡せば実際の値で検査し、そのときもシークレットストアは開かない。付けなければ `secret:` を解決せず、注記を出して、それが要るプラグインの検査を飛ばす（失敗にはしない）
- `[tools.<name>].env_file` の値にも `secret:` を書ける

## トップレベルのキー

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `version` | int | 1 | 設定スキーマの版。不一致は起動時の検証で失敗する |
| `max_concurrency` | int? | 4 | 同時に走らせるタスク数の全体上限 |
| `[[repositories]]` | 配列 | — | 作業対象のリポジトリ |
| `[plugins.{name}]` | テーブル | — | どのプラグインが存在するかと、その共通設定 |
| `[[workflows]]` | 配列 | — | ワークフロー定義 |
| `[llm]` | テーブル | なし | リポジトリ分類の設定（chat 形式の LLM か decisions モデル）。無いと、分類が要るリポジトリ選択は `pending` へ縮退する |
| `[worktree]` | テーブル | — | worktree の配置と掃除 |
| `[log]` | テーブル | — | ログ |
| `[hooks]` | テーブル | — | エージェント CLI のフックイベント受信 |
| `default_tool` | string? | `"claude"` | ワークフローもリポジトリも指定しないときの既定 AI ツール |
| `[tools.{name}]` | テーブル | — | AI ツールのレジストリ。組み込みを上書き・拡張する |

## スキーマのバージョニング

現行のスキーマは **v1** で、一度も上がっていない。

`version` が一致しない `config.toml` は起動時の検証で拒否され、**totsuka が設定を書き換えることはない**。`config validate` / `run` / `doctor` は同じ検証を共有するので 3 つとも同じ不一致に気づくが、扱いは異なる。`config validate` と `run` はエラーで停止し（`config validate` は exit 1、`run` は人が直すまで直らない起動時の失敗を表す exit 4）、`doctor` は `config` チェックの失敗として報告したうえで他のチェックを続行する。

案内は、どちらが遅れているかで逆になる。

- `version` が totsuka の想定より新しい → **totsuka が古い。** そのスキーマを理解する版へ更新する
- `version` が古い → **設定が古い。** `config.toml` を現行の形へ直し、`version` を書き換える

**`totsuka config migrate` は存在しない。**

## `[[repositories]]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | ブランチ名やログで使う安定した ID |
| `path` | string | 必須 | ローカルクローンのパス（`~` と `${ENV}` を展開） |
| `summary` | string? | なし | LLM がリポジトリを選ぶときに使う説明 |
| `tool` | string? | `default_tool` | このリポジトリへ渡されるタスクの既定 AI ツール。ワークフローの `tool` が優先される |
| `max_concurrency` | int? | 無制限 | リポジトリ単位の同時実行上限 |
| `worktree_location` | string? | `[worktree].location` | このリポジトリの worktree 配置テンプレートを上書きする |
| `project` | string? | なし | このリポジトリの起票先トラッカー（`[[projects]].name`）。**1 つだけ**。書かないのは正常で、トラッカー未設定という意味になる |

## `[[projects]]`

タスクソースが持つ、名前で指せる管轄単位。GitHub Project のボード、Notion のデータベース、Slack のワークスペース、Discord のギルド。

エントリは 2 方向から指される。ワークフローの `projects` は**タスクを引く先**の domain を、リポジトリの `project` は**起票する先**のトラッカーを名指す。GitHub と Notion では両者が一致するが、別の関係である。

**domain が 1 つしか無いソースもエントリが要る。** Slack と Discord は 1 つずつなので下の 2 キーだけになるが、省略はできない —— ワークフローはプラグインではなく domain を指すためである。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | `[[repositories]].project` と `[[workflows]].projects` が指す安定した ID |
| `source` | string | 必須 | この domain を所有する task_source プラグイン |
| その他すべて | — | — | そのプラグインのもの。totsuka は読まずに渡す |

```toml
[[projects]]
name = "tomo-prj"
source = "github"
owner = "tomoya-k31"        # github プラグインが読む
owner_type = "user"
project_number = 6
triage_status = "Inbox"     # 起票した item に付ける Status（省略 = 付けない）

[[projects]]
name = "design-db"
source = "notion"
database_id = "..."         # notion プラグインが読む

[[repositories]]
name = "totsuka"
path = "~/Workspace/github/tomoya-k31/totsuka"
project = "tomo-prj"
```

`source` を書かせるのは、`totsuka config validate` が `[[repositories]].project` → `[[projects]].name` → `[plugins.<source>]` の連鎖を**プラグインを起動せずに**辿れるようにするためで、壊れた参照はオフラインでも検出される。`config validate` は `name` の重複、有効な task_source でない `source`、存在しないエントリを指す `project` を拒否する。

`project` は値 1 つなので、リポジトリの起票先はちょうど 1 つに決まる。2 つのソースが同じリポジトリを主張することは起こりえない。

## `[plugins.{name}]`

`{name}` は、ワークフローが `source` / `agent` で参照するインスタンス名。**これはロスターであって設定ではない** —— プラグイン自身の設定はトップレベルの `[<name>]` テーブルに書く。

このロスターは `[<name>]` を正当と認める根拠でもある: **ロスターに無い名前のトップレベルテーブルは設定エラー**になる。これで core キーのタイポ（`[worktre]`）もプラグイン名のタイポ（`[slak]`）も同じ検査で落ちる。

**totsuka 自身のトップレベルキーと同じ名前のプラグインは使えない**（`version` / `max_concurrency` / `repositories` / `projects` / `plugins` / `default_tool` / `tools` / `workflows` / `llm` / `worktree` / `log` / `hooks` / `prompts`）。`[<name>]` テーブルがそのキーとして読まれ、プラグインが空設定のまま何も言わずに起動してしまうので、ロスター登録の時点で拒否する。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `enabled` | bool | false | 有効かどうか。`totsuka plugin enable/disable` でも切り替わる |
| `kind` | enum | 必須 | `task_source` / `agent_ide` / `notifier` |
| `max_concurrency` | int? | 無制限 | agent プラグイン単位の同時実行上限 |
| `timeout_secs` | int? | 120 | プラグイン呼び出し 1 本のタイムアウト |
| `restart` | bool | true | クラッシュしたプラグインを起動し直すか。1 秒・2 秒・4 秒…と間隔を広げながら**最大 5 回・直近 5 分以内**まで試し、使い切ったら `escalated` を通知する。**`false` にしても死んだことの検知は残る** — ログに出て、実行サマリの `plugin_crashes` に計上され、`escalated` の通知も飛ぶ。エージェントのプラグインなら実行中のタスクも失敗として畳まれる。止まるのは起動し直す動作だけなので、プラグインを手元で調べたいときに使う |

`log_level` というキーは無い。プラグインのログも `[log] level` で絞られる。`log_level` が書かれた設定は起動時にエラーになる。

## `[[workflows]]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | ワークフロー名 |
| `projects` | 文字列配列 | 必須 | このワークフローが**タスクを引く先**の `[[projects]].name`。**タスクソースは書かない** —— 名指した domain の所有者がそれである。空配列はエラー（配る先が無い）。複数書くのは「それらの domain が同じレーン語彙を共有する」という意味で、異なるソースの domain を混ぜるのはエラー。複数形であることに注意: `[[repositories]].project` は 1 つ、こちらは配列 |
| `trigger` | テーブル | `{}` | トリガー条件。**どのタスクが一致するかを決めるのはソースプラグインである。** キー同士は AND・配列は OR・`exclude` はどれか 1 つに一致したら除外、という規則と、ソースごとに読めるキーは下の「`trigger` の語彙」にまとめてある |
| `profile` | enum? | なし | `answer` / `triage` / `design` / `implement` / `unattended` のいずれか。`mode` / `output` / `verification` をまとめて決める |
| `mode` | enum | `profile` が無ければ必須 | `plan` / `implement` |
| `agent` | string | 必須 | agent_ide のインスタンス名 |
| `output` | enum | `profile` が無ければ必須 | `source` / `none` |
| `on_start` | `{ status?, labels? }`? | なし | タスクをエージェントへ渡す直前にソース側のステータスを更新する。実行中であることがボードに映り、多人数運用では `in_progress_statuses` により他メンバーのインスタンスがそのタスクを取り込まなくなる。未設定なら何も書かない。**設定するなら `on_failure` も設定すること** — 失敗時に列が実行中のまま残り、ボードと実態が食い違う。**`on_start` / `on_success` / `on_failure` の未知キーは起動時エラーになる**（有効キーは `status` と `labels`）。検査が要るのは壊れ方が無言だからで、`set_stauts` と書くと**タスクは成功したのにボードだけ動かない** |
| `on_success` | `{ status?, labels? }`? | なし | 成功時にソース側のステータスを更新する |
| `on_failure` | `{ status?, labels? }`? | なし | 失敗時にソース側のステータスを更新する。再試行可能な失敗では書き戻さない |
| `on_*.labels` | string 配列? | なし | タスクのラベルを付け外しする。各要素は `"+name"`（付ける）か `"-name"`（外す）で、**接頭辞の無い要素・空の名前・配列でない値は起動時エラー**。`status` と併記しても単独でもよい（`on_failure = { labels = ["-ai:running"] }`）。status → labels の順に互いに独立して書き、失敗は status と同じく警告ログのみ。付いていないラベルを外すのは成功扱い。**ラベルの書き戻しに対応するソース（現状 github のみ）でしか書けず**、他のソースで書くと起動時エラー。github では Project カードに紐づく Issue / PR に書き、付けるラベルがリポジトリに無ければ既定色で作る。**再実行のループにはならない** —— タスクが再配送されるのはステータス列が変わったときだけで、ラベルの変化では再配送されない。例: `on_start = { status = "In progress", labels = ["+ai:running"] }` / `on_success = { status = "In review", labels = ["+ai:needs-human", "-ai:running"] }` と `trigger.exclude = { label = "ai:needs-human" }` を組み合わせると、人に渡したタスクを二度と拾わない |
| `verification` | enum | `llm` | 完了申告の検収方式。`llm`（セッション内で検収）/ `human`（`totsuka task verify` を待つ）/ `none`。`profile` とは併記できない |
| `timeout_secs` | int? | 0 | 最後のシグナルから無応答が続いてエスカレートするまでの秒数。**`0`（既定）はこのワークフローを掃引の対象外にする**。権限 / idle プロンプトへの応答待ちの時間は無応答に数えない |
| `rubric` | string? | なし | `llm` 検収で使う判定基準。**唯一のプロンプト上書き面**（下記）で、profile の既定より強い |
| `tool` | string? | なし | AI ツールのピン。ワークフロー > リポジトリ > `default_tool` |
| `initial_prompt` | string? | なし | このワークフローのエージェントへ前置きする追加指示。下記参照 |
| `cleanup` | `[worktree]` と同じ語彙 | なし | この workflow のタスクの worktree 掃除を上書きし、`[worktree]` の mode 既定に勝つ。`manual` にするとタスク完了後も worktree と **pane** が残る。後から workflow を削除・改名すると、完了済みタスクは mode 既定へ戻る |

ワークフローは定義順に照合され、最初に一致したものが使われる。**その照合を走らせるのはソースプラグインである。** 起動時にワークフローの一覧を受け取り、タスクがどれに属するかを決め、タスクを渡すときに名前で伝える。totsuka はその名前が実在し、そのソースのものかだけを確かめる。

### `trigger` の語彙

トリガーの意味を決めるのはソースプラグインで、起動時にワークフローの一覧を受け取り first-match を走らせる。1 つだけ totsuka 自身のキーがある: **`status`** はソース側の状態列の値を指し、totsuka は閉路検査の列グラフを組むためにこれを読む —— `on_*` の書き戻し先と文字列を突き合わせるだけで、タスクの照合には使わない。受理するかは各ソースの自由で、状態列を持たない Slack は未知キーとして拒否する。

#### 共通規則

GitHub / Notion のトリガーは次の規則で読む（Slack / Discord は起動の種別そのものを選ぶので、下の「Slack / Discord のキー」を参照）:

- **キー同士は AND、配列は OR。** `trigger = { status = "Todo", label = ["bug", "chore"] }` は「`Todo` 列にあり、かつ `bug` か `chore` が付いている」。キー名は配列を取るものも単数形のまま（`label` / `assignee`）
- **`exclude` はどれか 1 つに一致したら取り込まない。** 中身は trigger と同じキー・同じ値で書く（下記）
- **trigger の未知キーは起動時の硬い失敗になる。** トリガーはキー単位で読まれるので、読み手の居ないキーは捨てられ、条件が 1 つ消える —— つまりタイポはトリガーを**狭めず広げる**（`assinee` と書くと「条件なし」になり、除外したかったタスクにこそ発火する）。エラーはそのソースが読む有効キーを列挙するので、移行案内も兼ねる。 **`exclude` の中のキーも同じ検査を受ける**
- `trigger = {}` はキーが無いので未知キー検査は常に通るが、**それが「全マッチ」を意味するかはソース次第**で、Slack は「起動条件が 1 つも無い」として拒否する。

| ソース | 取り込み条件のキー | `exclude` の中で書けるキー |
|---|---|---|
| github | `status`（文字列）/ `label`（文字列か配列）/ `assignee` / `exclude` | `status` / `label` / `assignee`（`status` / `label` は配列可） |
| notion | `status`（文字列）/ `assignee` / `filter` / `exclude` | `status`（配列可）/ `assignee`。**`filter` は書けない**（下記） |
| slack | `mention` / `to_group` / `reaction` / `from_bot` / `channel` / `channel_name` / `repo` / `from` | なし |
| discord | `channel` / `channel_name` / `repo` / `from` | なし |
| routine | なし（`trigger = {}`。何を走らせるかは各 routine のファイルが持つ） | なし |

#### `status`

github の `status` トリガーは**列への入場がリクエスト**: 完了後でも人間がカードをトリガー列へ差し戻せば同じワークフローが再実行される（誰が再実行するかは assignee と claim が決める）。**別のワークフローのトリガー列に入った場合は、その会話がそのワークフローへ引き渡される** — 列パイプラインの次の段が、同じ worktree・同じエージェントのセッションのまま始まる。引き渡されるのは完了済みの会話だけ。実行中に届いた配送は見送られ、**github なら次の tick で運び直されて引き渡しが成立する**が（notion は 1 ページ 1 回なので、そもそも引き渡しがありません）、ack を先に返す Slack は再配送しないのでそのトリガーは失われる（実行が終わってから付け直すこと）。

#### `label`（GitHub）

Issue / PR に付いているラベルのどれかに一致すれば通る。文字列 1 つか配列（OR）。**大文字小文字を区別しない** —— GitHub はラベル名を大小無視で一意にしているので、`label = "Bug"` は `bug` ラベルに一致する。`label` 単独のトリガーは lane identity を持たないので、タスクごとに**高々 1 回**しか実行されない。

#### `assignee`

**`assignee` は「誰が持っているタスクを取るか」の取り込みゲートである。** `"@me"` / `"@none"` / `"@any"` / ログイン名 / それらの配列（OR）で書く。**省略時は `["@me", "@none"]`** で、これはこのキーが無かった頃の挙動と同じ。背後に第 2 のゲートは無いので、書いた条件が書いていない条件に上書きされることはない。`@` には意味がある —— `me` / `none` / `any` はどれも実在しうるアカウント名なので、`assignee = "any"` は「`any` というユーザー」を指す。**`@any` は他人のタスクも取り込む。** また `@any` は **assignee を読まない唯一の条件**なので、Notion で `property_map.assignee` が未マップでも書ける —— 「assignee で絞り込まない」と述べるための書き方である。他の値はマップが無いと起動時に落ちる。 名前を何と突き合わせるかはソースごとに違い、GitHub は issue 自身の assignee と `github_login`、Notion は `property_map.assignee` が名指すプロパティと `notion_user_id` を使う。GitHub では、`status` を併記しない `assignee` は配送に lane identity を与えないので、そのタスクは**高々 1 回**しか実行されず、アサインし直しても再実行されない（起動時に警告が出る）。Notion はどのトリガーでも lane identity を刻まないため、`status` を足しても再実行にはならない —— 効かない対処になるので、そちらでは警告も出さない。

#### `exclude` — 除外条件

```toml
[[workflows]]
name     = "spec"
projects = ["my-board"]
agent    = "herdr"
profile  = "design"
trigger  = { status = "🤖 Spec", assignee = "@none", exclude = { label = "waiting" } }
```

`🤖 Spec` 列にある未アサインの Issue のうち、`waiting` ラベルが付いたものを取り込まない。ラベルを外すと次のポーリングで取り込まれる。**取り込み後に `waiting` を付けても実行中のタスクは止まらない** —— `exclude` は取り込みの条件である。

- 中身は trigger と同じキー・同じ値で、**どれか 1 つに一致したら除外**する。値の配列も OR なので、`exclude = { label = ["waiting", "blocked"], assignee = "bot" }` は「`waiting` か `blocked` が付いている、または `bot` がアサインされている」を除外する
- `exclude.assignee` は `@me` / `@none` / ログイン名とその配列が書ける。取り込み側と違って**既定は無い**（書かなければ誰も除外しない）。評価に必要な設定（Notion の `property_map.assignee`、`@me` なら `notion_user_id`）が欠けていると起動時に落ちる
- `exclude.status` は配列を書ける。取り込み側の `status` は文字列 1 つのまま
- **検査するのはキーの綴りだけ。** `exclude = {}`（何も除外しない）や `exclude = { assignee = "@any" }`（全部除外する）は書いたとおりに動く。`exclude = { lable = "waiting" }` のようなタイポや、`exclude` の入れ子は起動時に落ちる
- 取り込み条件を書かず `exclude` だけの trigger も書ける。取り込み側の既定（`assignee = ["@me", "@none"]`）はそのまま効く
- **`in_progress_statuses` とは別物である。** あちらはボードの「実行中」列を全ワークフロー共通で弾く設定で、`exclude` を書いても消えない

#### Notion の `filter` — 生の Notion filter

`filter` は Notion の [database query filter](https://developers.notion.com/reference/post-database-query-filter) を書いたままクエリへ渡すキーである。プロパティの型ごとの演算子（`does_not_contain` / `does_not_equal` / `is_empty` / `and` / `or` の入れ子 …）が全部使えるので、**Notion では「〜を含まない」を `filter` の中に直接書ける**:

```toml
trigger = { assignee = "@none", filter = { and = [
  { property = "Status", status = { equals = "🤖 Spec" } },
  { property = "Tags",   multi_select = { does_not_contain = "waiting" } },
] } }
```

`filter` を書くと `status` は Notion へは送られず、取得後の照合にだけ使われる。値に `@{name}` と書くと `[notion.dynamic.{name}]` で解決される（`[notion]` を参照）。

`filter` と `exclude` は役割が違う:

| | `filter`（Notion のみ） | `exclude`（GitHub / Notion） |
|---|---|---|
| 評価する場所 | Notion（クエリ） | totsuka（取得後） |
| 語彙 | Notion の filter 構文 | totsuka 共通の `status` / `label` / `assignee` |
| 否定の書き方 | 演算子ごと（`does_not_contain` 等） | `exclude` テーブル 1 つ |
| 使いどころ | Notion で問い合わせられることなら何でも | どのソースでも同じに読める条件 |

**`exclude` の中に `filter` は書けない。** Notion には生の filter を包む汎用の NOT が無いため。否定は `filter` の中で書く。

#### Slack / Discord のキー

**`mention` はメンショントリガ**（Slack のみ）で、`mention = true` を書いたワークフローが自分宛メンションの行き先になる。**宛先 ID は持たない** — 誰宛が「自分宛」かは `[slack] target_user_id` と自分が所属するユーザーグループで決まるので、ここに書き写して実態とずれることがない。`reaction` / `channel` との併記は拒否される（起動する種別が 2 つになり、設定からどちらか読めないため）。`mention = false` は真偽値として素直に読むので `reaction` の横に書いてよいが、`mention = false` だけの trigger は起動条件が無いので拒否される。

**`to_group` はメンションの宛先による振り分け**で、`mention = true` と併記したときだけ意味を持つ。書いたユーザーグループ宛のメンションがこの workflow へ行き、**`to_group` を持つ workflow は素の `mention = true`（catch-all）より常に優先する —— `[[workflows]]` の並び順は影響しない**。定義順が効くのは、別々のグループを名指した 1 メッセージが 2 つの workflow に一致したとき（`@oncall @design`）の tie-break だけで、先に書いた方が勝つ。名指しされていない所属グループ宛は catch-all に落ちるので、`to_group` を 1 つ足しても他のグループのメンションは今までどおり来る。**書けるのは自分が所属しているグループだけ**で、所属外は起動時に拒否される（自分が関与していない会話がここでエージェントを走らせる経路を作らないため）。`repo` を併記するとリポジトリを固定し、解決（`task/lookup`・LLM 分類）を丸ごと飛ばす。会話が既に決めたリポジトリより優先する。**`repo` は `to_group` を伴わなくても書ける** —— `trigger = { mention = true, repo = "web-app" }` は「どのメンションもこのリポジトリ」になり、分類 LLM を一切呼ばない（候補が 1 つの構成向け）。`to_group` を書いた時点で `usergroups:read` スコープが必須になる。**所属の照合は `totsuka config validate` では行えない** —— ライブな `usergroups.list` が要り、このコマンドは意図的にオフラインだからで、失効トークンを検出できないのと同じ区分である。

**反応するグループそのものを絞るのは `to_group` ではなく `[slack] mention_groups`** である。`to_group` は「どの workflow に渡すか」を決めるだけで、名指ししなかった所属グループ宛は catch-all に落ちてタスクになる。全体連絡用のグループなど、そもそも反応したくないグループがあるなら `mention_groups` に反応したいグループだけを書く。リストに無いグループ宛はどの workflow にも渡らず、個人メンションは影響を受けない。`to_group` に書けるのは `mention_groups` に含まれるグループだけで、外れていると起動時エラーになる（その workflow は決して動かないため）。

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

**`channel` はチャンネル監視トリガ**で、そのチャンネルへのトップレベル投稿がそのままタスクになる。`channel_name`（改名検知のための照合用・必須）/ `repo`（タスクを向けるリポジトリ・必須）/ `from`（起動を許す投稿者を追加する。**既定は自分の投稿だけ**）を伴う。`reaction` との併記は拒否され、`channel` 抜きで残り 3 つだけ書くのも拒否される。監視ワークフローはそれ自体が 1 つの種別なので、`mention = true` を書く必要は無い（書くと併記として拒否される）

### プラグインが定義するキー

プラグインは自分のキーをワークフローへ**フラットに**足せる。totsuka のキーと同じ並びに書く:

```toml
[[projects]]
name = "slack"  # domain を持たないソースもエントリが要る
source = "slack"

[[workflows]]
name = "slack-books"
projects = ["slack"]
agent = "herdr"
profile = "triage"
publish = "direct"      # slack プラグインが定義するキー
```

そのキーが誰のものかは totsuka には分からない —— ワークフローは `source` **と** `agent` の両方を名指すからである。だから決めない: 余ったキーは起動時に両方のプラグインへ渡り、各々が「自分が消費するもの」を答える。

| 引き取り手 | 結果 |
|---|---|
| 0 | **エラー。** タイポ（`profil = "triage"` はここで落ちる）か、そのワークフローが名指していないプラグイン向けのキー |
| 1 | そのプラグインのキー |
| 2 | **エラー。** 1 つのキーが 2 つの意味を持つので、totsuka は選ばない |

`totsuka run` と `totsuka config validate` の両方が検査する。**`--offline` はできない** —— プラグインを起動しないので聞けない。

現在あるキー:

| キー | 所有 | 意味 |
|---|---|---|
| `publish` | slack | `draft`（まず承認を求める。既定）か `direct`（即時投稿）。どちらでもない値は**起動時に失敗する**ので、タイポで承認ゲートが残ったり外れたりすることは無い |

既定の `timeout_secs = 0` は、人間が pane を見ている運用向けである。真にハングしたエージェントも検知されないので、無人のワークフローには上限を書くこと。

`verification = "llm"` が Claude 以外のツールへ解決されうる構成では、`tool = "claude"` のピンを勧める警告が出る。セッション内検収には Claude のフックが要るためである。

### 効く trigger キー

キーはすべてソースプラグインが解釈する。totsuka はテーブルをそのまま渡すだけである。各ソースが理解するもの:

| ソース | キー |
|---|---|
| github | `status`、`label`、`assignee` |
| notion | `status`、生の `filter`、`assignee` |
| slack | `reaction`（持たないワークフローがメンションを受ける） |

### `reaction` — 絵文字でワークフローを選ぶ

```toml
[[workflows]]
name = "slack-implement"
projects = ["slack"]
trigger = { reaction = "hammer" }     # :hammer: を自分で付けたら実装タスク
profile = "implement"
agent = "herdr"

[[workflows]]
name = "slack-reply"                  # メンション（順序は無関係）
projects = ["slack"]
trigger = { mention = true }
profile = "answer"
agent = "herdr"
```

- 絵文字名は Slack が報告する形（コロン無し）の**文字列**。`":eyes:"` と書いてもコロンは剥がされる。👀 は `eyes`、👁 は `eye` で別物である
- **同じ絵文字を 2 つのワークフローに書くと設定エラー。** 片方が黙って勝つのを許さない
- **`mention = true` のワークフローが 2 つあるのもエラー。** メンションが先に書いたほうへ吸われる
- **順序は関係ない。** メンションとリアクションはプラグイン内で別の経路を通るので、リアクションのワークフローをメンションの後ろに書いても隠れない
- 起動するのは自分が付けたリアクションだけで、これを緩める設定は無い

#### `from_bot` — その絵文字を bot の投稿にも効かせる

既定では、リアクションでタスクにできるのは**人間の投稿だけ**である。bot が流す通知を起点にしたい場合は、その bot の id をトリガーに並べる。

```toml
[[workflows]]
name = "pr-approval-review"
projects = ["slack"]
trigger = { reaction = "mag", from_bot = ["B0123ABC"] }
profile = "implement"
agent = "herdr"
```

- **起動するのは相変わらず自分が付けたリアクションだけである。** 許可した bot が投稿しただけでは何も起きない。広がるのは「何に向けて付けられるか」だけ
- 書くのは投稿に付く `bot_id`（`B…`）で、アプリ名でもチャンネル名でもない。チャンネル単位の許可にしていないのは、それだとそのチャンネルに居る bot 全部を許すことになるため
- **編集・削除は、許可した bot の投稿でも対象にならない。** 通るのはその bot が投稿したメッセージそのものだけである
- bot の投稿には送信者の user id が無いので、pane に出る送信者名は `bot_id` がそのまま入る
- **ワークフローごとに書く。全体設定は無い。** 1 箇所に書けるようにすると、手元の絵文字が全部その bot へ一斉に開いてしまう
- `reaction` を伴わない `from_bot`、`channel`（チャンネル監視）との併記、空の `[]`、そして **`B…` の形をしていない値**（`U…` のユーザー id やアプリの表示名）は、いずれも起動時エラーになる。どれも「bot を許可したのに無反応」という形で黙って壊れる書き方なので、起動を止める
- **チャンネル監視では bot の投稿はタスクにならない。** メンションにはこの設定は要らない。自分や所属ユーザーグループへのメンションは、人間の投稿でも bot の投稿でもタスクになる（totsuka 自身の bot の投稿は除く）

### `initial_prompt`

```toml
[[workflows]]
name = "github-design"
projects = ["tomo-prj"]
trigger = { status = "設計待ち" }
profile = "design"
agent = "herdr"
on_success = { status = "設計レビュー待ち" }
initial_prompt = "/grill-me スキルを使用して、詳細設計を行ってください"
```

| 性質 | 挙動 |
|---|---|
| **可視** | pane に見える形で入る。タスクの進め方を丸ごと変えうる指示なので、後から追えるようにしてある |
| **先頭** | タスク本文の前に置かれる |
| **新規会話のみ** | 会話を再開するディスパッチでは入らない。開始宣言のような指示が 3 ターン目に再入力されるとスキルが再起動して文脈を壊すためである。再開できないツールは毎回が新規会話なので毎回入る |
| **リテラル** | プレースホルダ展開を通さないので `{` をそのまま書ける |
| **未設定なら現状どおり** | 空文字列や空白のみは未設定と同じ扱いで、設定していないワークフローの挙動はバイト単位で変わらない |

**人間に問いかけさせる指示を書くと、無人 pane ではハングする。** ツールの応答待ちでは何も発火しないので、`timeout_secs` を書いていればエスカレートするまで、既定の `0` のままなら無期限に止まる。totsuka は但し書きを自動で足さない — 書いた内容と矛盾する指示が混ざりうるためである。

### `profile` — 5 つの原型

噛み合う `mode` / `output` / `verification` の組み合わせに名前を付けたもの。

| profile | mode | output | verification | 想定用途 |
|---|---|---|---|---|
| `answer` | `plan` | `source` | `llm` | 質問に答え、ソースへ返信する |
| `triage` | `plan` | `source` | `llm` | GitHub や Notion へ起票する |
| `design` | `plan` | `none` | `llm` | 詳細設計を issue コメントやページへ書く |
| `implement` | `implement` | `none` | `llm` | 実装してプルリクエストを出す |
| `unattended` | `implement` | `none` | `llm` | **pane に誰も居ない**前提で最後まで走る（routine など）。完了時にあなたの承認を待たず、`AskUserQuestion` だけを禁止し、成果物の URL も求めない |

```toml
[[workflows]]
name = "gh-design"
projects = ["tomo-prj"]
trigger = { status = "設計待ち" }
profile = "design"
agent = "herdr"
on_success = { status = "設計済み" }
```

| 組み合わせ | 結果 |
|---|---|
| `profile` + `mode` / `verification` | **エラー。** profile が決める値なので、書くと「生きて見える死んだ設定」が残る |
| `profile` + `output` | **可。** `output` が勝つ。権限ではなく配線先の選択であり、Slack 起点の implement がプルリクエストの URL をスレッドへ返すのに要る |
| `profile` 無しで `mode` / `output` が欠けている | **エラー。** profile を書くか、両方を明示する |
| `profile` + `rubric` / `tool` / `timeout_secs` / `on_start` / `on_success` / `on_failure` | 可 |
| ボードに存在しない `status` を名指す | **エラー**。`trigger.status` と `on_start` / `on_success` / `on_failure` の書き戻し、各 `[[projects]].triage_status` を、ボードの実際の option と突き合わせる。走るのは **`config validate` のオンライン部と `doctor`** で、起動時ではない（ボードから列を 1 つ消しただけで無関係なワークフローまで止めないため）。ネットワークが要るので `--offline` では走らない。検査するのは workflow が名指した domain だけで、1 domain 1 リクエスト。`in_progress_statuses` は対象外 —— そのソースの全 domain で共通の値なので、あるボードに無い値が正しいこともある。**この検査が無いと綴り違いは無言のまま**である —— ワークフローを 1 ボードに絞っても直らない。存在しない列名は単に一致しないだけで、エラーも警告もログも出ない |
| 存在しない `on_*.labels` のラベルを名指す | **エラー**。付ける側も外す側も、workflow が名指したボードに紐づく各 `[[repositories]]` で存在を確かめる（綴り違いの `-name` は何にも一致せず黙って成功するので、`+name` と同じだけ危ない）。走るのは status の検査と同じく **`config validate` のオンライン部と `doctor` だけ**。`[[repositories]]` は owner を持たないので**ボードの owner の下**で探し、見つからないリポジトリは検査できなかったとして**警告**にする（ボードと owner が違うリポジトリでは設定が正しくてもそうなる） |
| `status` の書き戻しが作る**列の閉路** | **エラー**。列を節点・書き戻しを辺とするグラフに閉路があると、**人間が 1 人も挟まらないまま永久に再実行**され、毎周エージェントが起動する。自分のトリガー列へ書き戻すのはその長さ 1 の場合。エラー文は実際の経路を名指しする。直し方は「どのワークフローもトリガーにしていない列を 1 hop 挟む」（人がそこからカードを動かす）。検査は `[[projects]]` エントリごと・字面の一致のみ — 列名がたまたま同じだけの別のボードは閉路ではなく、グラフが domain ごとに分かれている。ボード間のカード移動は実在するが動かすのは人間で、毎周人手が要るのでこの検査の対象ではない。複数の domain を名指したワークフローは各 domain に書き戻しの辺を張るが、絡み合った 1 グループは 1 件として報告され、検査が到達したボードを名指す |

profile は必須ではない。5 原型で表せない組み合わせ（たとえば `verification = "human"` — 5 原型はいずれも `llm` に解決する）は明示記法で書く。**明示記法には許可の設定が一切入らない**（`auto` モードも禁止リストも無い）ので、Claude の pane は既定の許可プロンプトで止まりうる。誰も見ていない状態で走らせるなら `unattended` を使う。

**戻すときの注意:** `profile` を書いた設定は、古いバイナリではパースエラーになる。totsuka を戻すときは設定も戻すこと。

profile はこの 3 キー以外にも次を決める。

| 決まる挙動 | 対象 profile |
|---|---|
| Claude の設定へ `permissions.deny` を注入する | answer / triage / design（unattended は `AskUserQuestion` だけ） |
| `Bash` をツールごと deny する（コマンドを 1 つも実行できない） | answer |
| Claude の `--permission-mode plan` を**渡さない** | answer / triage / design |
| worktree がブランチ上にあったら成功扱いにせず失敗させる | answer / triage / design |
| Claude の設定へ `permissions.defaultMode = "auto"` を注入する | 全 profile |
| ソースプラグインへ、どの種類の指示を載せるかを伝える | triage / design / implement |
| 検収基準を「成果物の URL が実在すること」に差し替える | triage |
| 完了申告の指示を、後述の確認プロトコル版に差し替える | design / implement |
| 検収基準を「人間が明示的に承認したか」に差し替える | design / implement |
| ソースプラグインへ、会話とは別 ID でタスクを立てるよう伝える | implement / triage |
| 必要な外部ツールが無ければディスパッチ前に待機させる | implement |

### design と implement の完了は人間が承認する

`design` と `implement` は人間が pane を見ている前提の profile で、**完了の最終判断は人間が行う**。

1. エージェントは作業を終えたと思っても完了を**申告せず**、内容を要約して確認を求める
2. totsuka はタスクを入力待ちとして park する（掃引の対象外・並列枠は保持したまま・通知の送信）
3. 人間が pane 上で明示的に承認すると、エージェントが完了を申告してタスクが終わる

検収基準もこれに合わせて変わり、会話を見られるジャッジが「申告より前に人間が承認しているか」を判定する — 質問ダイアログで選択した回答も承認として数えられる。**確認を飛ばして完了を申告したエージェントは、マーカー欠落を止めるのと同じ層でブロックされる。** 確認のための停止は完了申告ではないので、ブロックされない。

長い自走中の誤エスカレートを避けたいなら `timeout_secs` を既定の `0` のままにする。

既知の制限として、「入力待ち」停止の最中に平文で再度問い合わせられた場合（修正指示 → 再確認）は通知が飛ばない。人間が会話の当事者なので実害は小さい。下記のピッカー経由の質問は**再通知される**。

#### 質問は自由テキストではなくピッカーで届く

上記の完了確認や、作業途中の意思決定をエージェントがどう訊いてくるかは、pane で動くツールによって変わる:

- **claude**: `AskUserQuestion`（pane 内の単一選択ピッカー。「Approve completion / Request changes」等の選択肢）で訊く。ピッカーが開いている間、タスクは入力待ちとして park され（並列枠は保持したまま）、届く通知には質問文が入る。pane 上で回答すれば会話が続く。
- **opencode**: native の `question` ダイアログを使う。park の挙動は claude と同じ。
- **codex**: plan mode 以外に質問ダイアログが無いため、従来どおり「入力待ち」で停止する — ただし選択肢を短い番号付きリストで提示するので、番号を打つだけで回答できる。

質問ツールが使えない・失敗した場合は、どのツールも「番号付きリスト + 入力待ち停止」へフォールバックする。

### 検収基準の優先順位

強い順に `[[workflows]].rubric` > **profile の既定**（`triage` は成果物 URL、`design` / `implement` は人間の承認を検証する）> 汎用の既定。

**かつては profile の既定の上にグローバルな層があった。** グローバルの `verification_rubric` を設定済みだと `triage` のワークフローでも URL 検収にならず、グローバルの `marker_self_report` を設定済みだと `design` / `implement` が確認プロトコル版にならなかった。どちらも症状は「投稿していない設計を『書いた』と申告したタスクが通る」— 検収が黙って緩くなる方向である。梯子の順序を入れ替えるのではなく、グローバルな層そのものを削除した。今 profile の既定に勝てるのは、そのワークフロー自身の `rubric` だけである。

### 外部ツールが無いときの待機

`implement` のタスクはプルリクエストを作るので `gh` が要る。無ければ**ディスパッチされず待機**し、通知が一度出る。環境を整えれば数分以内に自分で流れ出すので、操作は要らない。

通知は流れて消えるので、`totsuka status` にも理由が出る。

```text
not starting yet:
  task 12 (2026-08-11T09:00:00Z): gh unavailable in the orchestrator's environment → …
```

`--json` ではタスクの `wait_reason` に入る。**表示は totsuka が記録した内容で、`status` はツールを再検査しない** — status はあなたのシェルで走るので、そこで `gh` が見えても totsuka から見えているとは限らないためである。ディスパッチできれば表示は自動で消えるが、**`totsuka run` が止まっている間に環境を直しても消えない**（次に `run` が回ったときに消える）。

**この検査は間違うことがある。** 判定は totsuka のプロセスで走り、エージェントはシェル環境が効いた pane で走るので、**pane からしか `gh` が見えない構成では「無い」と判定される**。そのため `doctor` は失敗ではなく警告として報告し、ディスパッチも失敗させず待機にとどめる。心当たりがあればこの警告は無視してよい。

**検査しない範囲:** `triage` と `design` も外部へ書くが、**どこへ**書くかはソース依存で、totsuka はプラグインのインスタンス名から判別できない。推測して誤ると動いたはずのタスクを止めるので、検査しない。`doctor` はその旨をスキップ行で明示する。検査するのは「設定されているか」だけで、`gh auth status` は実行しない。期限切れのトークンはここを通り、従来どおり pane で失敗する。

### リアクションで実装タスクを起こす

実行中タスクの権限を広げるのではなく、リアクションで別のタスクを起こす。

```toml
[[workflows]]
name = "slack-implement"
projects = ["slack"]
trigger = { reaction = "hammer" }
profile = "implement"
output = "source"                 # プルリクエストの URL をスレッドへ返すため
agent = "herdr"

[[workflows]]
name = "slack-reply"              # メンション（順序は無関係）
projects = ["slack"]
trigger = { mention = true }
profile = "answer"
agent = "herdr"
```

- タスク ID はスレッドの回答タスクと衝突しない別 ID になる
- **エージェントが見る文脈は、どこにリアクションしたかで決まる。** スレッドの先頭（またはスレッド外の単独メッセージ）なら会話全体、スレッド内の返信 1 つならそのメッセージのみ
- リポジトリは会話から引き継ぐ。回答タスクが解決済みならそれを使い、LLM 呼び出しもピッカーも走らない
- 報告は承認ゲートを通る。実装報告こそ誤送信の影響が大きいためである

**制限。** スレッドの取得は 200 件でクランプされるので、それを超えるスレッドは古い方から欠ける。また回答タスクが実行中のうちにリアクションを付けると 2 つのタスクが並走する。別 worktree なので壊れないが、方針が決まる前に実装が始まることになる。

### ソースプラグインの指示文

`[github.prompts]` と `[notion.prompts]` を書ける。profile がタスクの種類を伝えたときに、そのプラグインが載せる書き込み先の指示である。

| キー | 使われるとき | プレースホルダ |
|---|---|---|
| `triage_instructions` | `profile = "triage"` | github: `{issue_number}` `{repo}` / notion: `{page_url}` `{title}` |
| `design_instructions` | `profile = "design"` | 同上 |
| `implement_instructions` | `profile = "implement"` | 同上 |
| `design_pr_instructions` | `profile = "design"` で、タスクがプルリクエストのとき（github のみ） | `{pr_number}` `{repo}` |
| `implement_pr_instructions` | `profile = "implement"` で、タスクがプルリクエストのとき（github のみ） | `{pr_number}` `{repo}` |

いずれも省略可。**profile を使わない構成ではこのキー群は一切使われず**、タスクの指示は従来どおり空になる。

Slack ソースは同じ種類の情報を読んで、自前の 3 キーから選ぶ。**選択は種類であってタスク ID の接頭辞ではない** — `triage` と `implement` はどちらも接頭辞を持つので、接頭辞で分岐すると triage のタスクに実装指示が渡る。種類が不明なときは推測せず返信指示へ縮退する。

**`profile = "design"` を Slack ソースに書くと何も起きない。** Slack プラグインは design の指示文を持たず、しかも `design` は何も出力しないので、指示を受けたエージェントが動いて結果がどこにも出ない。設定の検証は通ってしまうので、プラグインはディスパッチ時に警告ログを出す。Slack 起点で起票させたいなら `triage` を使う。

**組み込みの既定文は英語で、言語を名指ししない。** 成果物の言語は、エージェントが従う規則で決まる —— スレッド / 元 issue / 元ページと同じ言語で書く、という規則である。自分で上書きするときも**言語名は書かないほうがよい**: 書くと、エージェント側の設定と元メッセージの言語の両方を上書きすることになる。特定の言語を強制したいときだけ明示する。

タスク**本文**のラベル（Slack ソースの `body_template` と添付・スレッド文脈のキー）は別の判断で、日本語のまま残してある。ペインでそれを読むのは人間で、上の指示文はエージェントしか読まないためである。

展開はシングルパスである — issue のタイトルやページ名は他人が書ける内容なので、そこに書かれた `{placeholder}` は文字列として挿入されるだけで指示にはならない。

## `mode = "plan"` は git を構造的には止めない

plan モードは「worktree は作るが push もプルリクエスト作成もしない」モードとして定義され、実装も permission mode やサンドボックスがそれを担保する前提で書かれてきた。**実機ではその前提が破れた** — plan モードのタスクがブランチを切り、コミットし、push し、プルリクエストまで作成した。対象リポジトリ自身の規約が「終わったら push して PR を作れ」と指示していたためである。Claude の `--permission-mode plan` に至っては、plan のままファイルが書かれた実測がある。**書き込みを止める機構として数えないこと。**

**profile を付けない素の `mode = "plan"` は今も検出だけ**である。worktree にブランチが現れると `run` が警告を出す。既存の構成がアップグレードで黙って厳しくならないよう、意図的に警告のままにしてある。

**profile を書いたワークフローは失敗する。** ただし **read-only な profile の read-only 性は保証ではない** — OS レベルで封じるサンドボックスは実現可能と実測済みだが、実装しないと決めた。`cat >` でのファイル書き込みや、`&&` やパイプを挟んだ git / gh は deny を素通りする。read-only profile のタスクの worktree がブランチ上にあると、成果物を公開せず失敗し、worktree とコミットは調査用に保持される。**これは防止ではない** — ブランチがある時点で push は済んでいるかもしれず、取り返せない。失敗させることで「黙って成功」を避けているだけである。復帰するには worktree を detach してから `totsuka task retry`（そのままの retry は同じ検査で再び落ちる）か、`totsuka task cancel` を使う。

副作用の無いモードとして plan を選ぶなら、**対象リポジトリの規約に push や PR 作成を指示する記述が無いか**を確認すること。

## `[tools.{name}]`

pane 内で起動する AI ツール CLI の定義。組み込みとして `claude` / `codex` / `opencode` が常に存在し、同名のエントリで上書きできる。`claude-fast` のように同じ種別の別プロファイルも定義できる。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `kind` | enum | 必須 | アダプタ種別: `claude` / `codex` / `opencode`。コマンドラインの組み立て方と完了検知の方式を決める |
| `command` | string? | kind 名 | 空白区切りのコマンドライン。先頭がプログラムで残りが基本引数（例 `"claude --model haiku"`） |
| `mode_args` | string[]? | kind ごと | implement モードで追加する引数。codex: `["--sandbox", "workspace-write", "--ask-for-approval", "never"]`、opencode: `["--auto"]`、claude: なし |
| `plan_args` | string[]? | kind ごと | plan モードで追加する引数。claude: `["--permission-mode", "plan"]`、codex: `["--sandbox", "read-only", "--ask-for-approval", "never"]`、opencode: `["--agent", "totsuka-plan", "--auto"]`。opencode には `mode_args` / `plan_args` の値によらず（その前に）`--standalone` が必ず付く（無いとセッションが opencode の共有バックグラウンドサーバーで動き、タスクの環境変数が届かないため完了が検知されない）。opencode v2 が必要 |
| `env_file` | string? | なし | `KEY=value` を並べたファイル。値はこの tool が起動するエージェントの環境変数に加わる（下記）。`~` / `${VAR}` を展開した結果が絶対パスであること |

`kind = "codex"` はツール側での一回きりの信頼設定が要る。`kind = "opencode"` は信頼設定こそ不要だが、縮退する箇所が多い。

アダプタは、再開の仕方とフック設定の受け取り方が異なる。claude は設定ファイルを受け取りフラグで再開し、codex はフックをグローバルに登録してサブコマンドで再開し、opencode もグローバル配置でフラグで再開する。opencode でも、タスクの指示とマーカー規約はプラグインがシステムプロンプトへ足すので、pane には表示されない。

### モデルと推論強度の指定

**`[tools.{name}]` に `model` / `effort` の専用キーは無い。** 受け付けるのは上表の 5 キーだけで、他のキーを書くと設定のパース時点で落ちる:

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

綴りは totsuka の抽象ではなく**ツール CLI のもの**なので kind ごとに違う。以下は claude 2.1.233 / codex 0.145.0 / opencode 1.18.4 で確認したもの。**起動されるのは対話 CLI**（`command` の既定は kind 名そのもの）なので、非対話のサブコマンド（`codex exec` / `opencode run`）にしか無いフラグは使えない。

| kind | モデル | 推論強度 |
|---|---|---|
| claude | `--model <alias\|full-name>` | `--effort <low\|medium\|high\|xhigh\|max>` |
| codex | `-m, --model <MODEL>` | `-c model_reasoning_effort=<value>`（専用フラグは無い） |
| opencode | `-m, --model <provider/model>` | **対話 CLI では指定できない**（下記） |

codex の `model_reasoning_effort` は `-c` による設定上書きなので、**CLI 側は値を検証しない**。不正な値でも起動は通り、最初のリクエストで API がエラーを返す（`bogusvalue` を渡すと `Supported values are: 'none', 'minimal', 'low', 'medium', 'high', 'xhigh', and 'max'.`）。

opencode の推論強度は `--variant` だが、**これは `opencode run`（非対話）のフラグで、起動される対話 TUI には無い**。代わりに opencode 側の `opencode.json` でエージェントに `variant` を設定することになるが、公式スキーマはこれを「そのエージェントに**設定されたモデルを使うときにのみ**適用される」と定義しているため、`command` に `-m` を書くと効かない可能性がある（未確認）。モデルと variant のどちらで指定するかは揃えること。

#### ワークフローごとに切り替える

ツール解決はワークフローのピン > リポジトリの既定 > `default_tool` > 組み込みの `claude` の順なので、レジストリに複数のプロファイルを置いて `[[workflows]].tool` で選ぶ:

```toml
[[workflows]]
name = "triage"
tool = "claude-fast"

[[workflows]]
name = "implement"
tool = "claude-deep"
```

#### `mode_args` / `plan_args` には書かない

この 2 つは kind の既定を**丸ごと置き換える**。`plan_args = ["--effort", "low"]` と書くと claude の既定である `["--permission-mode", "plan"]` が消え、plan モードの構造的な境界が外れる。モードに依らない起動オプションは `command` 側に置くこと。

#### `command` はシェルではない

`command` は空白で分割されるだけで、シェル的なクォートは解釈されない。したがって**空白を含む単一の引数は `command` に書けない**。必要な場合は配列である `mode_args` / `plan_args` を使うことになるが、その場合は上記のとおり kind の既定を自分で書き足す必要がある。

### 環境変数を渡す（`env_file`）

エージェントのプロセスを起動するのは herdr / orca / Rex のサーバーで、totsuka ではない。そのため `op run -- totsuka run` としても、totsuka 自身の環境はエージェントに届かない。エージェントに渡したい環境変数（API キー、コミット署名の `GIT_CONFIG_*` など）は `env_file` に書く。手元で `op run --env-file=… -- claude` に渡しているファイルを、そのまま指せる:

```toml
[tools.claude-opus]
kind = "claude"
command = "claude --model opus"
env_file = "~/.claude/.env.tpl"
```

- **書式**: `KEY=value` の行、`#` で始まるコメント行、空行。値の両端の `"…"` / `'…'` は 1 組だけ外す（エスケープも展開もしない）。行末コメントは無い（`#` 以降も値になる）
- **拒否する書式**（黙って読み飛ばさず、ファイル名と行番号付きのエラーにする）: `export ` の接頭辞、複数行の値（閉じないクォート）、`op run` のテンプレート（`{{ … }}`）、重複キー、`[A-Za-z_][A-Za-z0-9_]*` に合わないキー名、**`TOTSUKA_` で始まる名前**（totsuka の予約）。エラーの文言に値は出さない
- **値の解決**: 他のシークレット参照と同じ。`op://` / `keychain:` / `cmd:` / `bw:` はそれぞれのストアから取り、それ以外はリテラルで、その中の `${VAR}` は展開される（未定義の変数はエラー）。そのため `${` という文字の並びそのものは値に書けない（`$` 単独や `$VAR` はそのまま残る）
- **`op run` との違い**: `op run` は `op://` だけを参照として扱う。totsuka は `keychain:` / `cmd:` / `bw:` で始まる値も解決し、リテラル値の `${VAR}` も展開する。同じファイルを両方に読ませるなら、これらで始まるリテラル値を書かないこと
- **タイミング**: `totsuka run` の起動時に 1 回だけ、プラグインを起動する前に、`env_file` を持つ `[tools]` エントリ**すべて**を解決する（ワークフローから使われていない tool も含む。同じファイルは 1 回だけ読む）。1Password の承認は、他の `op://` と同じ起動時の 1 回で済み、エージェントの起動時には何も解決しない。1 つでも解決できなければ `totsuka run` は起動しない。値は run が生きている間持ち続け、読み直さない — **ファイルや保管している値を変えたら `totsuka run` を再起動する**。`--dry-run` では何も解決しない
- **受け渡し**: 解決した値は、その tool で起動するすべてのエージェントの起動時の環境に入る。herdr は API のパラメータで、orca と Rex は名前付きパイプで受け取るので、端末の画面には出ない
- **`totsuka doctor`** は非対話を保つため**何も解決しない**。`tool-env-file` のチェックで検査するのは、ファイルの存在、書式、参照の形、`TOTSUKA_` の名前だけ
- ファイルのパーミッションは検査しない（普通は秘密そのものではなく参照が書かれている）
- **対象外**: 解決した値は `totsuka run` のプロセスのメモリに残る。エージェントの起動とは別の場所で 1Password を呼ぶもの（1Password の SSH エージェントによるコミット署名、orca の端末で読まれる rc の中の `op` など）は、この設定では止まらない

### 承認プロンプトで止まらないこと

**pane には答える人が居ない**ので、3 ツールとも人間に確認を求めない設定で起動する。

| ツール | 設定 | どこで |
|---|---|---|
| claude | `permissions.defaultMode = "auto"` | 設定ファイル（profile のあるワークフローのみ） |
| codex | `--ask-for-approval never` | plan / implement 両方の既定引数 |
| opencode | `--auto` | plan / implement 両方の既定引数 |

**これはエージェントにできることを広げる設定ではない。** 境界はそれぞれ別の機構が持っており、この設定はそれを緩めない。claude の deny はどの permission mode でも適用され、codex の `--sandbox` は承認ポリシーとは別のフラグであり、opencode の `--auto` は「**明示的に拒否されたものを除いて**自動承認する」なので plan エージェントの deny はそのまま残る。

変わるのは、**境界が拒否しないもの**について人間に聞くかどうかだけである。

放っておくとどうなるかは実測してある。何も設定していない claude は手動モードで起動し、allowlist に無いコマンドの手前で確認を出したまま動かなくなる。codex はモデルが必要と判断したときに聞き、opencode もいくつかの分類について聞く。

**`mode_args` / `plan_args` を明示すると既定を丸ごと置き換える**ので、これらのフラグも消える。無人で回すなら自分で書き足すこと。

ディスパッチ時のツール解決は、ワークフローのピン > リポジトリの既定 > `default_tool` > 組み込みの `claude` の順である。完全なコマンドラインをここで組み立てるため、`[herdr]` の `agent_command` / `plan_args` —— かつての後方互換フォールバック —— は**削除済み**である。残っているとプラグインが起動を拒否し、キー名と代替を名指しする。ツールの設定は `[tools.{name}]` で行うこと。

## プロンプト文

AI ツールへ差し込むプロンプト文はバイナリに埋め込まれており、**設定から上書きできない**。設定できるのは完了申告を判定する基準文だけで、綴りはワークフローの `rubric` である。

かつては `[prompts]` テーブル（8 キー）とワークフローごとの `prompts` テーブル（7 キー）があった。どちらも削除した。理由は 2 つ:

- **グローバルなキーを 1 つ書くだけで、profile が選んだ検査が黙って無効になった。** `verification_rubric` をグローバルに設定すると `triage` が成果物 URL を検証しなくなり、`marker_self_report` を設定すると `design` / `implement` が人間確認プロトコルを使わなくなる。どちらも「検収が緩くなる」方向、つまり**気づきにくい方向**へ倒れる
- **設計が追い越した。** それらのテーブルより後に入ったプロンプトはすべて組み込みで、ワークフローの `profile` が選ぶものだった

**まだ書いてある設定は起動しない。** キーごとに何になったかを名指しするエラーで落ちる:

```text
[prompts] sets `verification_rubric`, which was removed in favour of built-in
prompt text → write the criteria as `rubric` on the workflow itself — the one
prompt key that survived
```

| 消えたキー | 代わりに |
|---|---|
| `verification_rubric` | ワークフローの `rubric` に書く |
| `marker_self_report` | 代替なし。完了プロトコルはワークフローの `profile` が選ぶ（`design` / `implement` は人間確認版）。上書きはまさにそれを打ち消していた |
| `branch_convention` | 代替なし。ブランチ規約はエージェントが対象リポジトリから読む |
| `verification_prompt` / `verification_marker_convention` / `verification_background_exemption` / `verification_nonclaim_exemption` | 代替なし。判定プロンプトの組み立て方は組み込みで、そのうち運用者のものだったのが `rubric` である |
| `opencode_plan_agent` | 代替なし。opencode plan エージェントの散文は組み込み（permission の deny マップは元々設定不可） |

**プロンプト文の変更にはリビルドが要る。** これは意図的な巻き戻しである。プロンプト文は調整用のノブではなく、完了と検収の**動作の一部**だと分かったためである。

### `rubric` の書き方

`[[workflows]].rubric` は判定プロンプトの**枝の 1 つ**に入る。組み立て後の全体はこうなる:

```text
This stop may be allowed. That is, at least one of the following holds:

{nonclaim_exemption}      ← 最終メッセージが「入力待ち」または「失敗」を報告している
{background_exemption}    ← バックグラウンドタスク実行中の中間停止
{rubric}                  ← ここに書いた文が入る

{marker_convention}       ← ブロックするとき reason に何を書くか
```

> **rubric は「命令」ではなく「条件」である。** Claude Code は固定のシステムプロンプト配下でフック本文をモデルに渡し、判定を受け取る。否定の判定が停止をブロックし、その理由がエージェントへ差し戻される。**モデルはブロックを制御していないので、「ブロックせず許可してください」と書いても効かない。** その文言を一度出荷したことがあり、ジャッジは当該文言を逐語引用しながら 8 回連続で拒否した。ここには**許可してよい全ケースで真になる条件**を書くこと。

`rubric` は `verification = "llm"` のワークフローでのみ使われる。必要な停止フックを持つのは Claude だけで、他のツールでは `human` へ縮退する。他の verification に設定すると警告になる。

**マーカー自体は設定できない。** フックスクリプトがリテラルとしてパースし、3 ツール共通の唯一の完了信号だからである。

### 優先順位

強い順:

1. `[[workflows]].rubric`
2. **profile の既定** — `triage` は成果物 URL を、`design` / `implement` は人間の承認を検証する
3. 組み込みデフォルト

削除したテーブルはこの上と、1 と 2 の**間**にあった。グローバルなキーが 2 を飛び越せたのはそのためである。

### 展開規則

- **rubric にプレースホルダは書けない。** `{name}` は検証エラーになる。枝はまず単独でレンダリングされ、そのあと組み立てが `{rubric}` を埋めるので、枝の中の名前には解決先が無くそのまま文字列として出荷される
- プレースホルダ名は識別子に限られるため、それ以外の波括弧は中身として素通しされる。`{"ok": true}` のような JSON を rubric に書いてよい
- 波括弧の中にさらに `{` があると、その範囲全体が 1 つの未知の名前になる。この形は警告として報告される
- `[worktree]` のテンプレートは置換方式が異なるため、**波括弧の中身はすべて検査される**。`{repo-name}` のようなタイポはエラーのままである
- 組み立ては 2 段階で各段シングルパスなので、rubric に書いたリテラル `{marker_convention}` は挿入されるだけで展開されない
- **rubric の変更は次のディスパッチから有効。** 既に起動しているエージェントには届かない

### 例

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

## `[llm]`

ヒントを持たないタスクのリポジトリ選択に使うほか、task_source プラグインへ分類の既定値として渡す（プラグイン自身の LLM 設定が常に優先）。

呼び出す API の種類を `api` で選ぶ。

- **`chat`**（既定）: OpenAI 互換の `/chat/completions`。`base_url` の先を OpenRouter / LiteLLM などに向ける。モデルに `{repo, confidence, reason}` を structured output で返させる
- **`decisions`**: TypeSafe Jev のような判定専用モデル。文章を生成せず、候補（＋「どれも当てはまらない」）から 1 つを選び、全候補の確率を返す。候補外の答えは返らない。**既定の呼び出し先は OpenRouter の Decisions API（`https://openrouter.ai/api/alpha/decisions`）で、OpenRouter 側で alpha 扱い**のため、仕様が変わったときや TypeSafe の API を直接使うとき（`https://api.typesafe.ai/v1/systemone`）は `endpoint` で差し替える。OpenRouter の API キーをそのまま使える

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `api` | string? | `"chat"` | `"chat"` / `"decisions"` |
| `model` | string | 必須 | モデル名。decisions なら `~typesafe/jev-latest`（常に最新版）や `typesafe/jev-1.13`（版固定） |
| `base_url` | string | chat では必須 | ベース URL（例 `https://openrouter.ai/api/v1`）。`/chat/completions` を付けて呼ぶ。**decisions では書くとエラー** |
| `max_tokens` | int? | なし | 分類呼び出しの最大トークン。省略時は送らない（プロバイダの既定）。**chat 専用**（decisions では書くとエラー） |
| `endpoint` | string? | OpenRouter の Decisions API | Decisions API の**完全な URL**（ベース URL ではない。ゲートウェイごとにパスが違うため）。**decisions 専用**（chat では書くとエラー） |
| `timeout_secs` | int? | 30 | リクエストのタイムアウト |
| `api_key_ref` | string? | なし | API キーのシークレット参照 |
| `confidence_threshold` | float? | 0.6 | この確信度未満の分類結果は採用せず、タスクを `pending` にして人間に確認を求める。`0.0`〜`1.0`、範囲外は起動時検証でエラー。task_source プラグインへ渡す既定値には含まれない（プラグインは自分の閾値を持つ） |

`api` に合わないキー（decisions の `base_url` / `max_tokens`、chat の `endpoint`）は、無視せず設定の読み込みエラーにする。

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

## `[worktree]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `location` | string? | `<state dir>/worktrees/{repo_name}/{worktree_name}` | 配置テンプレート。`{repo}` `{repo_name}` `{worktree_name}` `{task_id}` `{source}` `{task_number}` `{hash}` `{handle}` `${ENV}` `~` を展開する。`{worktree_name}` は `<task 番号>[-<handle>]-<8 桁 hex>` — `totsuka status` や `totsuka task retry <n>` が使う番号、ソースが付ける短い名前（GitHub は `repo-番号`、Slack と Discord はチャンネル名、Notion は無し）、ソース名とソース側 id から取ったダイジェストの先頭 8 桁である。各部分は個別にも使えるので、区切りを変えたり一部だけ使ったりできる。`{handle}` はソースが出さなければ**空文字**になるので、単独でディレクトリ名にしない。また `{handle}` だけは埋める前に**正規化**される（英数字と `-` `_` 以外は潰す）— プラグインが書く文字列なので `../` のようなものが worktree の外へ出ないようにするためで、`{task_id}` と `{source}` は既存のテンプレートの出力を変えないよう生のままである。`{task_id}` は**ソース側の** id（Slack なら `{channel}:{ts}`）。**`{branch}` は廃止された** — ブランチは worktree ができた後にエージェントが決めるので、ディレクトリ名には使えない。残っていると起動しない |
| `cleanup` | policy? | `manual` | implement モードの掃除ポリシー |
| `plan_cleanup` | policy? | `immediate` | plan モードの掃除ポリシー |
| `git_timeout_secs` | int? | `300` | totsuka が実行する git のコマンド 1 回の上限秒数。超えたら git を止め、そのコマンドを失敗させる。dispatch 中なら自動で再キューされる。`0` で上限なし |

`cleanup` / `plan_cleanup` はどちらも **mode で選ばれる既定**であり、workflow 自身の `cleanup` が書かれていればそちらが勝つ。

**既定値の解決。** `location` を省略したときの `<state dir>` は `$XDG_STATE_HOME/totsuka` で、未設定なら `$HOME/.local/state/totsuka` にフォールバックする。既定値は解決済みのパスとして組み立てられるので `${ENV}` 展開を経由しない。逆に `location` を**明示した場合、未設定の `${ENV}` は空文字ではなくエラー**になり、worktree の作成はディスパッチ時なので、起動時ではなく毎タスクの失敗として現れる。`doctor` の `worktree-location` チェックが事前に検出する。

ポリシーの値は `"immediate"` / `"manual"` / `{ retention_days = 5 }` / `"keep_7d"` / `"keep_28d"`。`keep_*` は 7 日・28 日の糖衣で、他の日数は明示形式で書く。未コミットの変更がある worktree は決して削除されない。

```toml
[worktree]
cleanup      = "keep_7d"              # implement: 7 日保持してから削除
plan_cleanup = "immediate"            # plan: 即削除（既定）
# cleanup    = { retention_days = 3 } # 任意の日数は明示形式で
```

**`git_timeout_secs` の決め方。** 固まった git（スリープ復帰の後に ssh が死んだ接続を待ち続ける、など）を止めるための上限であって、遅いが生きている fetch を取り締まるものではない。ssh の remote を使うなら、`~/.ssh/config` の `ServerAliveInterval` × `ServerAliveCountMax` より長く保つ。そうすれば、死んだ接続は先に ssh が分かりやすいエラーで落とす（[運用ガイド](operations-guide.ja.md#ssh-の-keepalive推奨設定)を参照）。上限が効くのは totsuka 自身が実行する git だけで、エージェントが pane の中で実行する git には届かない。

**pane は worktree に連動する。** worktree を削除すると判定したとき、先にそのタスクの pane が閉じられる。保持された worktree（retention 未経過・`manual`・未コミット変更あり）の pane は残る。**既定の `cleanup = "manual"` では worktree も pane も自動では消えず、タスクごとに pane が増えていく。** コミット済み未 push の作業を pane で確認したい運用でなければ、`keep_7d` を勧める。

## `[log]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `level` | string? | info | `error` / `warn` / `info` / `debug` / `trace`。`--debug` で debug へ引き上がる |
| `log_prompts` | bool | true | プロンプトとペイロードを記録する。実際に出力されるのは debug 以上のときだけ |
| `max_files` | int? | 7 | 日次ログの保持世代数 |

## `[hooks]`

エージェント CLI のフックイベント受信の設定。全キー省略可。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `auth_token_ref` | string? | なし | フックの POST を認証する Bearer トークンのシークレット参照（例 `op://Dev/totsuka/hook-token`）。**運用上は必須** — 未設定だとソケットのパーミッションだけが防御になる |
| `socket_path` | string? | 組み込み既定 | 受信ソケットのパス |
| `spool_dir` | string? | 組み込み既定 | POST に失敗したイベントを退避するディレクトリ |
| `block_retry_limit` | int? | 3 | 停止のブロック差し戻しの連続上限。超えるとエスカレートする |

フック対応のエージェントを使うワークフローがある構成で `auth_token_ref` が未設定だと、`config validate` と `run` がワークフローごとに警告を出し、`doctor` は**失敗**する。フック対応エージェントを使わない構成では `doctor` は警告のみ。参照を設定したのに解決できない場合は、構成によらず失敗する。

## `[github]`

ポーリング型 task source の 1 つで（もう 1 つは `[notion]`）、`poll_interval_secs` がそのままプラグイン自身の fetch 周期になる。置き場所はプラグイン自身の `[github]` テーブルである（隣の Slack ソースはイベント駆動でこの値を使わない）。

```toml
[plugins.github]
enabled = true
kind = "task_source"
poll_interval_secs = 60   # 60 は既定値でもある。0 は警告を出してこれへ戻る
```

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `token` | string | 必須 | API トークン。bearer として送る以外には使わない。必要な権限は下記。`cmd:gh auth token` が使える |
| `status_field` | string | `Status` | ステータス列を保持する single-select フィールド名。**全ボード共通** |
| `github_login` | string | 必須 | 自分のログイン名。自己アサインされたタスクの検出と、claim（タスクを取るときに totsuka が self-assign する先）に使う。**1 login = 1 インスタンス**: 同じログインで複数の totsuka を動かす構成は非対応 — claim の裁定が互いを区別できない |
| `in_progress_statuses` | string[] | `[]` | 「進行中」とみなして取り込まないステータス名。**全ボード共通** |
| `source_name` | string | `github` | 各タスクに刻印されるソース名。ボードを増やしても変わらない —— タスクの `source` はプラグインの識別子で、どのボード由来かは持たない。ワークフローの側は `projects` でボードを個別に名指す |
| `api_url` | string | `https://api.github.com/graphql` | GraphQL エンドポイント（GitHub Enterprise / テスト用） |
| `claim_verify_delay_ms` | int? | `750` | claim（self-assign）の書き込みから読み戻しまでの待ち ms。読み戻しがチームメイトとの競合と黙殺の両方を検出するので、API に反映される前に読んではいけない。`0` も有効（早すぎる読みは再試行 1 回を足すだけ） |
| `max_retries` | int | 3 | リトライ可能な API 失敗の再試行回数。**1 回の呼び出しで眠れる合計は 90 秒**で、次の待ち時間がそれを超えるなら再試行せず本当の原因を返す（スロットルの `retry-after` が長いときに「ハングしたように見える」のを避けるため）。`max_retries` を大きくしても待ち時間の合計はこの予算で頭打ちになる |
| `[github.prompts]` | テーブル | — | このプラグインが送るプロンプト文の上書き |

**ボードはこのテーブルには書かない。** `source = "github"` の `[[projects]]` エントリがボードで、それを使うリポジトリは `[[repositories]].project` でそう言う:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | totsuka のキー。`[[repositories]].project` が指す |
| `source` | string | 必須 | totsuka のキー。`"github"` |
| `owner` | string | 必須 | Project の所有者ログイン（user または組織） |
| `owner_type` | `user` \| `organization` | `user` | `owner` が user か組織か。**エントリごとに指定できる**ので、user 所有と組織所有のボードを混在させられる |
| `project_number` | int | 必須 | `owner` 配下の ProjectsV2 番号。正数チェックは起動時には**走らない** — 下記参照 |
| `triage_status` | string? | なし | triage 起票した item に付ける Status オプション名。**未設定 = Status なしで追加**される。`status` 条件の trigger には一致しないので、**全 workflow が status で絞っている構成なら**ボードでトリアージするまで拾われない（status 条件の無い trigger には一致する — ゲートの実在は trigger の書き方次第）。**polling trigger と同じ値（例 `Todo`）を書くとそのゲートが消え、起票が即・無人実行に流れる** — 意図してやる分には正しいが、既定は事故を防ぐ「なし」 |

```toml
[github]
token = "cmd:gh auth token"
github_login = "your-login"
status_field = "Status"
in_progress_statuses = ["In Progress"]

[[projects]]
name = "my-board"
source = "github"
owner = "your-login"
project_number = 7

[[projects]]
name = "web-board"
source = "github"
owner = "my-org"
owner_type = "organization"
project_number = 3
triage_status = "📥 Inbox"   # 任意: 起票した item をこの列へ

[[repositories]]
name = "totsuka"
path = "~/Workspace/github/your-login/totsuka"
project = "my-board"

[[repositories]]
name = "web-app"
path = "~/Workspace/github/my-org/web-app"
project = "web-board"
```

**TOML の順序に注意。** `[[projects]]` ブロックより*後ろ*に書いたキーは、**そのブロックの中**に入る（テーブル配列は次の見出しまで続く）。`[github]` のキーは `[github]` 見出しの直後に、ボードはその後に置くこと。逆にすると、project エントリの未知キーとして起動が失敗する。

### この紐付けがしていること

2 つの役割がある:

1. **取り込みフィルタ** — そのボードに載っていても、紐づいていないリポジトリの issue は取り込まれない
2. **リポジトリ → ボードの対応表** — Slack から始まった triage タスクが、どのボードへ起票するかを知る材料になる

役割は 2 つだが、書く場所は 1 つである。`project` は値 1 つなので、**リポジトリの起票先はちょうど 1 つ**になり、以前は検査で捕まえていた曖昧さがそもそも書けない。ソースをまたいでも同じで、1 つのリポジトリを GitHub と Notion の両方が主張することはできない。

### `project_number` の誤りは起動時には出ない

`project_number` が 0 や負の数でも**起動は通る**。正の数を要求する検査は設定検証の側にしかなく、起動は設定がデシリアライズできた時点で成功する。

代わりに症状は「毎回の poll で Project が見つからず、**タスクが 1 件も取り込まれない**」になる。起動ログは正常に見える。ここで一番切り分けにくい壊れ方である。捕まえられるのは `totsuka doctor` と `totsuka config validate` だけなので、このファイルを編集したらどちらかを実行すること。

未知のキーはその逆で、起動時の硬い失敗になる。そちらの検査はデシリアライズの最中に走るためである。

### トークンに必要な権限

呼び出しは全て `https://api.github.com/graphql` への POST で、操作は 4 つだけである: Project アイテムの取得、Project / フィールド / アイテムの id 解決、`updateProjectV2ItemFieldValue`、`viewer`。REST も Contents API も使わず、**Issue へは何も書き込まない** —— 成果物はエージェントが自分で書く。

**まずトークンの種別を選ぶこと。ここを間違えると、下の権限表を読んでも解決しない**:

| Project の所有者 | 使えるトークンの種別 |
|---|---|
| **組織**（org） | fine-grained PAT（Organization permissions の Projects）または classic PAT |
| **ユーザー** | **scope を持つトークン** — `project` scope の classic PAT か、`gh auth token` が返す OAuth トークン（同じ scope を持つ）。fine-grained PAT は Account permissions に Projects が無いため、ここでは ProjectsV2 に到達できない。効くのはトークンの呼び名ではなく scope である |

fine-grained PAT の場合（org 所有のボードのみ）:

| 種別 | 権限 |
|---|---|
| Repository | **Metadata: Read**（必須） |
| Repository | **Issues: Read**（write は不要） |
| Organization | **Projects: Read and write** |

**Contents は不要。** classic PAT なら `project` と、`repo`（private リポジトリを含む場合）または `public_repo`。private な組織のボードでは `read:org` も要りうる。

**上の 2 つの表は、いずれもコードが呼んでいるものからの導出であって実測ではない。** どちらの表そのままのトークンも試していない。実際の user 所有 Project に対して通したのは、scope を持つ OAuth トークン 1 本（`gist, project, read:org, repo, workflow`。classic の表の**上位集合**）で、これが 4 操作すべてを通った。したがって classic 側は「少なくともこれだけあれば動く」ことが分かっており、fine-grained 側は**一度も試していない**。どちらも上限だと思って読み、もっと絞りたければ自分の構成で削っていくとよい。

**PR を開くのはこのトークンの仕事ではない。** `implement` のワークフローでは、エージェント自身がペインの環境にあるあなた自身の `gh` 認証を使って `gh pr create` を実行する。`gh auth login` は別個の前提条件である。

### `[github.prompts]`

組み込みのデフォルトはバイナリに埋め込まれており、このテーブルはキー単位の上書きである。キー名がそのまま設定キーになる。

| キー | 使われるとき |
|---|---|
| `triage_instructions` | ワークフローの profile が `triage` のとき |
| `design_instructions` | 同 `design` |
| `implement_instructions` | 同 `implement` |
| `design_pr_instructions` | profile が `design` で、タスクがプルリクエストのとき。`design_instructions` の**代わりに**送られる |
| `implement_pr_instructions` | 同 `implement`。issue 用の文面は「プルリクエストを開け」で終わるので、プルリクエスト自身のブランチ上では 2 本目が開いてしまう |

プルリクエスト用のプレースホルダは `{pr_number}` と `{repo}`。上書きするときに**落としてはいけない点が 3 つ**ある。

- プルリクエストであると**断定形**で書く。
- 読み取りコマンド（`gh pr view {pr_number} --comments` / `gh pr diff {pr_number}`）を名指しする。タスクの本文はプルリクエストの説明文だけで、差分もレビューコメントも含まれない。
- OPEN でなければ何もせず止まらせる。

**ブランチのことは書かない。** worktree がプルリクエストのブランチ上にあるか、その先頭に detached かは totsuka が profile から決めて、自分でエージェントに伝える。

### ボード上のプルリクエストもタスクになる

`profile = "design"` または `"implement"` のワークフローは、**設定を変えなくても**プルリクエストのカードを受ける。trigger（`status` / `label` / `assignee`）と `[[repositories]].project` による取り込みの絞り込みは、issue と同じものが効く。プルリクエストにはさらに 3 つの条件がある。

| 条件 | 理由 |
|---|---|
| ワークフローの profile が `design` か `implement` | プルリクエスト用の指示文面を持つのはこの 2 つだけ。受けないワークフローは黙って見送るので、同じボードの別のワークフローが拾える |
| OPEN である（draft は可） | マージ済み・クローズ済みのブランチに積んだ commit は行き先が無い |
| fork からのプルリクエストではない | head ブランチが `origin` に無い。同じ名前のブランチが `origin` に別の意味で存在しうる（fork の head は `main` であることが多い） |

後ろの 2 つに当たったプルリクエストは、1 件につき 1 回だけ警告をログに出す。

プルリクエストのタスクは、そのプルリクエストを生んだ issue のタスクとは**別物**である。`implement` ではプルリクエストのブランチ上に、`design` ではその先頭 commit に detached で worktree が作られる。

成果物はどちらもプルリクエストへのコメントになる。

| profile | エージェントがすること |
|---|---|
| `design` | このプルリクエストをマージ可能にするための**追加修正の設計**をコメントする。コードレビューではない |
| `implement` | 追加修正を commit して push し、**何をなぜ変えたか**をコメントする。報告するのはそのコメントの URL |

開始できないときは、理由を付けてタスクが失敗する。既定ブランチへはフォールバックしない（別の場所から始めると、同じ変更に 2 本目のプルリクエストが開く）。

| エラーメッセージ | 対処 |
|---|---|
| `the hinted branch … is not on origin` | プルリクエストがマージ・クローズされた可能性がある。カードを確認して、再実行するかキャンセルする |
| `the local branch … has diverged from origin/…` | 手元に同名のブランチがあり、`origin` と分岐している（force-push された可能性）。手元のブランチを消すか `origin` に合わせてから再実行する |
| `the hinted branch … is checked out in another worktree at …` | 別の worktree がそのブランチを使っている。別のタスクのものなら、そちらのカードを trigger 列へ戻して続きをやらせる。そうでなければその worktree を消して再実行する |
| `… is recorded as this task's worktree but is not one of the repository's worktrees any more` | 記録された worktree のパスが、もう git の worktree ではない。そのディレクトリを消して再実行すれば作り直される |
| `could not move the worktree at … to the hinted branch` | 残っていた worktree に、未コミットの変更か、どのブランチからも辿れない commit がある。commit・stash・ブランチを付ける、のいずれかで退避してから再実行する |

**totsuka が issue から作ったプルリクエストには、issue のカードを trigger 列へ戻すほうを使う。** 同じタスクが同じブランチ・同じエージェントのセッションで再開される。そのプルリクエストをボードに載せると別のタスクになり、issue 側の worktree が保持ポリシー（`keep_7d` など）でブランチを使っている間は、上の 3 つ目のエラーで失敗する。プルリクエストのカードが役に立つのは、totsuka のタスクから生まれていないもの（依存更新ボットの更新、人が開いたもの）である。

**依存更新ボットのブランチに push した後の注意。** Renovate は、自分以外の commit が積まれたブランチの更新を止める。その後に rebase のラベルやチェックボックスを使うと、Renovate は自分の commit でブランチを作り直し、エージェントの commit は消える。`implement` が残すコメントが、そのとき何が失われたかの記録になる。詳しくは [Renovate のドキュメント](https://docs.renovatebot.com/updating-rebasing/)を参照。

**タスク完了時の cleanup は、プルリクエストのローカルブランチも消す。** 条件は他のタスクと同じで、全 commit が `origin` から辿れるときだけである。commit は失われないが、以前 `gh pr checkout` で作って放置していた同名のローカルブランチも対象になる（チェックアウト中なら、上の 3 つ目のエラーでそもそも始まらない）。

## `[notion]`

もう 1 つのポーリング型タスクソース。`poll_interval_secs` が取得周期になる。

```toml
[plugins.notion]
enabled = true
kind = "task_source"

[notion]
token = "cmd:ntn auth token --plain"
notion_user_id = "8f2c…"                 # 自分（省略すると自己検知が無効）
property_map = { title = "名前", status = "ステータス", assignee = "担当者" }
in_progress_statuses = ["実装中"]
```

ここの未知キーは起動時の硬い失敗になるので、タイポはすぐ分かる。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `token` | string | 必須 | Notion のトークン。プラグインは bearer として送る以外に触らない。**インテグレーションシークレットのほか、公式 CLI（`ntn`）のログイントークンも使える** —— `cmd:ntn auth token --plain`。プラグインが検証に使うのと同じ `GET /v1/users/me` に `Notion-Version: 2022-06-28` 付きで投げて 200 を返すことを実測済み。`ntn` は資格情報を macOS Keychain（service `notion-cli`、account は workspace id）か、`NOTION_KEYRING=0` のときは `~/.config/notion/auth.json` に持つが、**保存先を直接参照するよりこのコマンド経由が良い**（保存形式は `ntn` の内部都合で変わりうる）。ただし CLI 由来のときは 3 点注意する。**(1) 出力は `ntn` の既定 workspace に従う** —— 別の workspace へ `ntn login` すると、config.toml を 1 文字も変えないまま token が入れ替わり、`database_id` に届かなくなる。固定するなら `cmd:NOTION_WORKSPACE_ID=<workspace id> ntn auth token --plain` と書く。**(2) `cmd:` の解決は起動時 1 回きり**なので、CLI のログインセッションが失効するとポーリングが 401 を吐き続ける（`totsuka run` の再起動で復帰する）。失効しない値が要るならインテグレーションシークレットを `op://` に置く。**(3) 401 と 404 は別の話である** —— トークンそのものが拒否されたときが 401 `unauthorized` で、ページが共有されていない（または id が違う）ときは 404 `object_not_found` が返る（実測）。Notion はこの 2 つ「存在しない」と「共有されていない」を意図的に区別しないので、404 のときに見るのは id と、そのページが CLI でログインした workspace／integration に見えているかである。エラーメッセージは 401 と 404 の双方で、token の種類ごとに次の一手を出し分ける。 |
| `notion_user_id` | string? | なし | 自分の Notion user id。`trigger.assignee` の `@me` がこれと突き合わせる。**省略すると `@me` は誰にも一致しない** —— 既定のトリガーは「未アサインのタスクだけ」になり、`@me` を明示したワークフローは起動に失敗する。GitHub では `github_login` が必須なので、そこは非対称である。**さらに `property_map.assignee` が未設定だと、その「未アサインだけ」も成立しない** —— assignee を読む先が無いので全ページが未アサインに見え、**assignee による絞り込みが消えてデータベースの全ページが取り込まれる**。既定の条件は書かれていないので警告も出ない。assignee で仕事を分けているデータベースでは、必ずこのプロパティをマップすること |
| `property_map` | テーブル | 下記 | どの Notion プロパティがどのフィールドかの対応 |
| `body_source` | enum | `none` | 本文の取得元。`none` / `property`（`property_map.body` が指す `rich_text`）/ `page`（ページのブロックを Markdown 化） |
| `in_progress_statuses` | string[] | `[]` | 「実行中」を意味し取り込みから外すステータス option。全データベース共通 |
| `priority_map` | テーブル | `{}` | 優先度の option 名 → 数値。大きいほど先に走る。`number` 型の優先度プロパティはこの表を使わず値を直接読む |
| `source_name` | string | `notion` | 各タスクに刻まれるソース名 |
| `api_url` | string | `https://api.notion.com/v1` | REST のベース URL |
| `api_version` | string | `2022-06-28` | `Notion-Version` ヘッダ |
| `max_retries` | int | 3 | リトライ可能な API 失敗の再試行回数 |
| `poll_interval_secs` | int? | 60 | 取得周期。**`0` はポーリングを止めない** —— ビジースピンになるので警告を 1 行出して既定の 60 秒へ戻る。止めたいならワークフローを消すか `[plugins.notion] enabled = false` にする。GitHub も同じ挙動。なお `[[workflows]].timeout_secs` の `0` は逆に opt-out を意味する |
| `rate_limit_rps` | int | 3 | クライアント側の毎秒リクエスト数。Notion の公開上限が約 3 rps |
| `[prompts]` | テーブル | — | このプラグインが送る指示文の上書き（下記） |
| `[dynamic.{name}]` | テーブル | `{}` | `trigger.filter` の中で `@{name}` として参照できる名前付き lookup（下記） |

### `[dynamic.{name}]` — `trigger.filter` の動的な値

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

**宣言の無い `@{name}` は起動時に落ちる。** リテラルとして通すと、タイポがそのまま Notion へ送られ、何にも一致せず**取り込み 0 件**になる —— このキーが無くそうとしている静かな失敗そのものである。エラー文は宣言済みの名前を列挙する。

検査は `trigger.filter` の部分木だけを歩く。トリガー表全体に広げると `assignee = "@me"` を未宣言の参照として読んでしまうため、2 つの名前空間はスコープで分けている。したがって **`@{name}` が書けるのは `trigger.filter` の中だけ**で、`trigger.status` には書けない。

**poll を跨ぐキャッシュは無い。** 解決は 1 回の fetch 内でのみメモ化する。lookup の答えが変わることが存在理由なので、キャッシュには staleness ポリシーが必要になるが、スプリントが切り替わる時刻を設定は知らない。代価は「参照している名前 × workflow 数」のクエリが毎 poll 増えることで、既定 60 秒間隔・`rate_limit_rps = 3` に対しては十分小さい。

`[notion]` の下なので、**lookup は全データベース共通**である。データベースごとに違う lookup は書けない。

**Notion 側に派生列を足す道も有効で、触れるボードならそちらが安い。** タスク DB に rollup / formula でスプリントのステータスを引く列を作れば、それを直接フィルタできて totsuka 側の設定は要らない。このキーは、ボードのスキーマが自分の裁量にない場合のためにある。

### `property_map`

**必須は `title` だけ**で、未設定の任意フィールドは単に抽出されない。これにより 1 つのプラグインで任意のデータベース構造を扱える。

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `title` | string | `Name` | タイトルを持つプロパティ（Notion 自身の既定が `Name`） |
| `status` | string? | なし | ステータスのプロパティ。`trigger.status` と `on_*.status` の両方がこれを読み書きする |
| `status_kind` | enum | `status` | `status`（Notion 専用のステータス型）または `select` |
| `assignee` | string? | なし | assignee を持つ `people` プロパティ。**`trigger.assignee` を書くなら必須** —— 無いと全ページが未アサインに見えて条件が何もしなくなるので、動いているように見せず起動時に失敗させる。**そのキーを書かない場合も未設定は無害ではない**: 既定の条件から見ても全ページが未アサインなので、assignee による絞り込みが丸ごと消える（上の `notion_user_id` を参照） |
| `priority` | string? | なし | 優先度を持つ `number` / `select` / `status` プロパティ |
| `repo_hint` | string? | なし | リポジトリ名を持つ `rich_text` / `select` / `status` / `multi_select` / `url` / `title` プロパティ。読む順は `rich_text` → `select`/`status` → `multi_select` → `url` → `title` で、値を持つ最初のものが勝つ。`multi_select` は**ちょうど 1 つ選ばれているときだけ**その option 名を返す —— 0 個と 2 個以上はどちらも「ヒント無し」になり、リポジトリ選択（`[llm]`、無ければ pending）へ落ちる。2 個以上を先頭で代表させないのは、ページが本当に複数のリポジトリを指しているときに、エージェントを任意の 1 つに対して走らせないため。pending のタスクは毎ポーリング再評価されるので、ボード上で 1 つに絞れば次の tick で拾われる |
| `body` | string? | なし | `body_source = "property"` のときに読む `rich_text` プロパティ |

`property_map` は全データベース共通なので、`totsuka config validate` は全部を見る。あるデータベースだけがマップ先プロパティを欠いていると、そこ由来のタスクだけが壊れる —— 1 つ目だけ見て済ませるのが、一番静かな壊れ方になる。

データベースはここではなく `[[projects]]` に書く。`source = "notion"` の要素がこのプラグインのものになる:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `name` | string | 必須 | `[[repositories]].project` が指す名前 |
| `source` | string | 必須 | `"notion"` |
| `database_id` | string | 必須 | ポーリング対象のデータベース |
| `triage_status` | string? | なし | triage で起票したページに付けるステータス。**省略するとステータス無しで作成され**、人間のトリアージゲートが残る。どれかのトリガーが見ている値を書くとそのゲートは消え、起票がそのまま無人の実行へ流れる。`property_map.status` のマップが必要で、無い場合は `config validate` がエラーにする —— ただし `run` は検査しないので、未検証の設定は起動し、ステータス指示は黙って落ちる |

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

### Notion のタスクは高々 1 回しか実行されない

**Notion のタスクは、トリガーが何であれ 1 回しか実行されない。** 配送に lane identity が無いため、ステータスを戻しても再配送は重複として捨てられる。GitHub はステータスセルの変更時刻を記録しているのでカードを列へ戻せば再実行できる —— **ただしトリガーに `status` があるワークフローに限る**。`label` 単独・`assignee` 単独のトリガーは GitHub でも高々 1 回である。Notion API にはプロパティ単位の時刻が無いので、そもそも同じ方法が取れない。

**トリガーに `status` を足しても、Notion のタスクが再実行可能になることはない。**

### `[prompts]`

このプラグインが送る指示文のキー単位の上書き。書かなかったキーは組み込みの文面のまま。

| キー | ワークフローの profile が | プレースホルダ |
|---|---|---|
| `triage_instructions` | `triage` | `{page_url}` `{title}` |
| `design_instructions` | `design` | `{page_url}` `{title}` |
| `implement_instructions` | `implement` | `{page_url}` `{title}` |

## `[slack]`

Slack ソースはイベント駆動で、受け取ったイベントをその場で push するため `poll_interval_secs` は使わない。

**受信経路は Slack アプリを作る前に決めること。** `event_source` で、常駐ソケット接続と、イベントゲートウェイが
答える HTTP Request URL のどちらかを選ぶ。Slack はこの 2 つをアプリ単位で排他に扱うので、後から切り替えるには
もう一方の manifest でアプリを作り直すことになる。manifest は方式ごとに 1 本ずつある ——
ソケットなら `plugins/task-source-slack/manifest.yml`、ゲートウェイなら `manifest.gateway.yml`。

```toml
[plugins.slack]
enabled = true
kind = "task_source"
```

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `app_token` | string? | `socket` では必須 | ソケット接続用の App-Level Token（`xapp-`）。シークレット参照を推奨。**`event_source = "gateway"` では不要** —— WebSocket を開かないので用途が無い。省略してよく、置いたままでも `xapp-` 形式の検査だけは効く。`socket` で欠けていると起動しない |
| `user_token` | string | 必須 | 本人名義の読み書きに使う User OAuth Token（`xoxp-`）。シークレット参照を推奨 |
| `bot_token` | string? | なし | Bot Token（`xoxb-`）。設定すると、返信案やピッカーの到着時に bot が本人へ DM を送る。**未設定なら機能が off になるだけ**（起動時に警告 1 回）。ただし**チャンネル監視トリガを使うなら必須**で、未設定だと起動しない —— 監視の結果は bot 名義で投稿するため。bot を監視チャンネルに招待しておくこと（未招待だと投稿時に `not_in_channel`） |
| `target_user_id` | string | 必須 | 自分の Slack ユーザー ID。このユーザー宛のメンションがタスクになり、トークン自身の identity とも照合される |
| `watch_backfill_limit` | int? | 100 | チャンネル監視で、totsuka が止まっていた間の投稿を起動時に読み直す件数の上限（1 チャンネルあたり）。監視チャンネルが無ければ使われない。**`0` は拒否される** |
| `watch_backfill_max_age_hours` | int? | 24 | 同じく、遡る時間の上限。件数上限だけだと**履歴のあるチャンネルを初めて監視対象にした瞬間に、過去の投稿がそのままタスクになる** —— それを 1 日ぶんに抑える。数分〜数時間の再起動なら取りこぼしは全部拾える。**`0` は拒否される** |
| `event_source` | `"socket"` \| `"gateway"` | `socket` | イベントの受信経路。`socket` は `totsuka run` のプロセス自身が WebSocket を握る方式で、用意するものは無いが、**totsuka が止まっている間のメンションは失われる**。さらに配信失敗が続くと Slack が購読を無効化し、復旧は Slack アプリ設定画面での手作業になる。`gateway` は Slack の配信先を HTTP Request URL に向け、イベントゲートウェイが座標をキューに置き、totsuka は起動しているあいだにそれを引く —— 止まっていた間のぶんも失われない。**Slack はこの 2 つをアプリ単位で排他に扱う**ので、切り替えには manifest の変更と再設定が要る。**ゲートウェイ障害時に自動で `socket` へ落ちるフォールバックが無い**のもこれが理由で、落ちようがない。到達不能時は backoff して警告を出す |
| `[slack.gateway]` | テーブル | なし | `event_source = "gateway"` のときのキューの場所。`project` / `subscription`（メッセージ・リアクション）/ `block_actions_subscription`（ボタン押下）/ `pubsub_url`（既定 `https://pubsub.googleapis.com`）/ `pull_max_messages`（既定 50）。**サブスクリプションが 2 本あるのは保持期間が違うから**で、同じ名前を 2 回書くと拒否される —— 押下が日単位の保持に載り、2 つの取り込みループが同じメッセージを取り合うことになるためである。認証は `gcloud auth application-default print-access-token` へのシェルアウトなので、**サービスアカウントキーを配らない** —— 各利用者が自分の Google アカウントで引き、自分のサブスクリプションだけを許可される |
| `drain_max_age_hours` | int? | 24 | `gateway` 方式で、キューに溜まったイベントをタスクにする時間窓。キューは 7 日保持するので長期不在でも失われないが、復帰した瞬間に 1 週間ぶんのメンションが一斉にタスクになるのは望まれない。**窓をキューの保持期間ではなくこちらに置いているので、出張明けに拾いたければ設定を一時的に上げるだけでよく、再デプロイが要らない。** 窓の外は ack して捨てる。**`0` は拒否される** —— 「全部捨てる」を無言の 0 で表さないため。`socket` 方式では読まれない |
| `drain_limit` | int? | 100 | `gateway` 方式で、1 回の取り込みでタスクにする件数の上限。**`0` は拒否される。** `socket` 方式では読まれない |
| `watch_poll_interval_secs` | int? | 60 | `gateway` 方式でのチャンネル監視のポーリング間隔（秒）。**監視はゲートウェイに載せられない** —— ゲートウェイが転送するのは自分を名指ししたものだけで、監視チャンネルへの普通の投稿は該当しないためである。ゲートウェイに監視チャンネル一覧を持たせると設定が 2 箇所に分かれ、ずれたときの症状が「監視が黙って効かない」になるので、代わりにチャンネル履歴を定期的に読む。**遅くなるのは監視経路だけ**で、メンション・リアクション・承認ボタンはキューから来る。ただしそちらも 1〜2 秒の保証ではない —— キューの読み取りはメッセージを**待つことがある**という規定であって待つ保証は無く、空応答が続けば読み取り側はバックオフする。**`0` は拒否される。** `socket` 方式では読まれない（Slack が push してくる） |
| `thread_context_limit` | int | 6 | タスク本文に含めるスレッド直近メッセージ数（返信要否判定とリポジトリ分類にも同じ件数を渡す） |
| `reply_check_threshold` | float | 0.7 | **返信要否判定**の閾値。メンション経路のタスク（catch-all・`to_group`・既知スレッドへの追いメンション）は、リポジトリの解決より前に「返信が要るか」を `[llm]` に訊かれ、**この値以上の確信度で「不要」のときだけ**タスクにならずに終わる（アプリ DM に送信者・理由・本文の抜粋が届く）。迷った答えはタスクにする側に倒す。判定に**失敗した**（API エラー・401・読めない応答）メンションも中断して DM で知らせる。どちらの場合も、そのメッセージにリアクション起動の絵文字を付ければタスクになる（リアクションとチャンネル監視は判定しない。**bot の投稿は、その bot を `from_bot` で名指すリアクション trigger があるときだけ**）。**このため、メンションに答える workflow があれば `[llm]`（`[slack.llm]` か core の `[llm]`）が必須**で、無ければ `initialize` が `CONFIG_INVALID` になる。`0.0`〜`1.0` の範囲外は拒否 |
| `mention_groups` | string[]? | なし | **反応するユーザーグループを workflow と無関係に限定する**。書いたグループ（`S…`）宛のメンションだけがタスクになり、それ以外の所属グループ宛はどの workflow にも渡らない。**省略すると所属する全グループ**、`[]` は**グループメンション無効**（個人メンションのみ）。個人メンション（`<@自分>`）には効かない。`S…` の形をしていない値（ハンドル `@oncall` やユーザー id）、**所属していないグループ**、**ここに無いグループを名指す `to_group`** はいずれも起動時エラーになる（どれも黙って効かない設定になるため）。値を書くときはユーザートークンに `usergroups:read` スコープが要る |
| `reply_style` | string? | なし | タスク本文へ注入する返信トーンの指示 |
| `[slack.prompts]` | テーブル | — | このプラグインが送るプロンプト文の上書き |
| `source_name` | string | `slack` | 各タスクに刻印するソース名 |
| `[[slack.repos]]` | 配列 | なし | リポジトリ候補。`name`（`config.toml` のものと一致必須）と、任意の `summary` / `path`。**省略すると `config.toml` のリポジトリがそのまま候補になる**ので、通常は書かなくてよい |
| `[[slack.channel_groups]]` | 配列 | なし | チャンネル名の接頭辞で候補を絞る規則。定義順に first-match。`prefix` と `repos` を持つ。マッチは**前方一致だけ**で、`*` はリテラル文字として扱われる（glob・正規表現は無い）。`prefix` は**文字列と文字列配列のどちらでも書ける**（`prefix = "dev-"` / `prefix = ["dev-", "team-"]`）。配列にすると 1 本の `repos` を複数 prefix で共有でき、prefix ごとに同じ候補一覧を書き写さずに済む —— 書き写しは片方だけ古くなったときに設定エラーではなく無言の誤ルーティングになる。配列内はどれか 1 つ当たれば hit で、**外側の定義順 first-match は変わらない**。**空文字は単体でも配列内でも拒否される**（`prefix = ""` も `prefix = ["dev-", ""]` も）。空文字は全チャンネルに当たるので、そのグループが黙って catch-all になってしまうため。空配列も拒否される（何も名指していない）。配列内の空文字は見つかった全件が一度に報告されるので、再起動を繰り返さずに直せる。したがって**全チャンネルに当てる catch-all はここには書けない** —— それは `fallback_repo` の仕事 |
| `fallback_repo` | string? | なし | `[[slack.channel_groups]]` がどれもマッチしないチャンネルの行き先リポジトリ（`[[slack.repos]]` にある名前）。候補 1 件になるので**分類 LLM を経由せず即確定する**。組織横断の質問のように、特定のコードリポジトリに属さないメンションの受け口を 1 つ決めるためのキー。**省略すると全リポジトリが候補**として分類器へ渡る（候補が多いほど精度は落ちトークンも増える）。マッチした規則が候補ゼロに縮んだ場合（`repos` が空、または存在しない名前だけ）も「マッチしなかった」扱いでここへ落ちる。**これを置いても `[slack.llm]` は省略できない** —— 必須判定は宣言された候補数の素朴なカウントで、このキーも `[[slack.channel_groups]]` も読まない。そのため「全規則が 1 件ずつ挙げ、かつこのキーも設定済み」のように分類器に到達しえない構成でも必須になる。**存在しない名前を指すと起動に失敗する**（設定エラー）。`[[slack.channel_groups]]` が未知のリポジトリを参照した場合と同じ扱い。空文字も同様に拒否される —— 「フォールバックを置いたつもり」を黙って無効にしないため |
| `[slack.llm]` | テーブル | なし | 分類の設定。`api`（`"chat"` 既定 / `"decisions"`）/ `base_url`（chat）/ `endpoint`（decisions。省略時は OpenRouter の Decisions API）/ `model` / `api_key` / `confidence_threshold`（既定 0.6。下回るとき、decisions で「どれも当てはまらない」が選ばれたときはピッカーへ）。**省略すると `config.toml` の `[llm]` が既定になる**（キーが解決できる場合のみ）。返信要否判定にも同じ設定を使う。メンションに答える workflow がある、または候補が 2 件以上で、どちらにも無ければ起動に失敗する |
| `api_url` | string | `https://slack.com/api` | Web API のベース URL（テスト用） |
| `max_retries` | int | 3 | 再試行可能な API 失敗の最大再試行回数。**1 回の呼び出しで眠れる合計は 90 秒**で、次の待ち時間がそれを超えるなら再試行せず本当の原因を返す（スロットルの `retry-after` が長いときに「ハングしたように見える」のを避けるため）。`max_retries` を大きくしても待ち時間の合計はこの予算で頭打ちになる |

### `[slack.prompts]`

このプラグインが送るプロンプト文のキー単位の上書き。キー名がそのまま設定キーである。

| キー | 用途 | プレースホルダ |
|---|---|---|
| `reply_instructions` | 返信案の作成指示。`answer` の既定であり、種類が不明なときのフォールバックでもある。このキーは、このプラグインが指示文を持たない kind のフォールバックでもあり、そうした workflow はツールの境界が違う（`answer` はファイル編集もシェルも不可、`design` はどちらも可、profile 無しは制限なし）。**したがってツールの可否を主張してはならず**、書けるのはタスクの目的だけである。ここに変更・コミット・PR 作成を求める文を書くと、`answer` のエージェントは試みて拒否され、返信を 1 つも出さないまま失敗する | — |
| `implement_instructions` | `implement` の既定。実装してプルリクエストを作り、その URL を報告に含めさせる | — |
| `triage_instructions` | `triage` の既定。issue を起票し、その URL を報告に含めさせる | — |
| `reply_style_suffix` | `reply_style` が設定されているときだけ返信指示に追記される | `{style}` |
| `body_template` | pane に表示されるタスク本文。メンション由来のタスクでは `{text}` は元メッセージから **自分（`target_user_id`）宛のメンションタグを除いた**もの（生の `<@U…>` を見せるとエージェントが本人名義の返信に写す）。チャンネル監視のタスクは bot 名義で答えるので、運用者宛のタグも内容として残る | `{sender}` `{channel}` `{text}` |
| `body_attachment_header` | 添付ファイルセクションの見出し。メッセージが添付を持つときだけ出る。**既定文は 2 つのことを言っており、どちらも振る舞いである**: ①「the content was not handed over」—— このプラグインは `files:read` を持たないので中身をダウンロードしない。言わないとエージェントが内容を推測して返信する。文中で指してよいのは、そのプロンプトに実際に書かれているものだけである —— エージェントが読むのは指示文と本文だけで、システム名も「タスク」という作業単位もそこからは見えない。②「where a line carries a link, fetch the file from it yourself」—— エージェント自身の Slack ツール（MCP 等）は permalink から file id を切り出して中身を読める。条件形なのは permalink が省かれる添付があるためで、無条件に書くと存在しないリンクを指すことになる。上書きするなら**両方**残すこと。既定文がツール名を出さないのは意図的で、名指しすると持っていないエージェントに存在しない道具を探させる。**このキーだけ見出しと括弧内で言語が違う**のも意図的で、見出しはペインを見る人間が読むラベル（利用者の言語）、括弧内はエージェントへの指示（英語）である | `{count}` |
| `body_attachment_line` | 添付 1 行ぶん。`{file}` は名前・MIME・サイズ・permalink を**組み立て済み**で渡る（`mimetype` / `size` / `permalink` はどれも欠けうるので、4 つのプレースホルダにすると空の `（・）` が残る） | `{file}` |
| `body_thread_permalink` | **親スレッドの permalink**。メンションがスレッド内の返信だったときだけ出る。トップレベルのメンションはスレッドの根そのものなので、その permalink はタスクの URL が既に持っており、セクションは出さない。**リアクション由来のタスクがスレッドの根ではなく 1 つの返信に付いた場合も出さない** —— そこではスレッド文脈を意図的に渡していない（エージェントは 1 通のメッセージを指されたのであって、会話を指されたのではない）ため、入口だけ渡すと本文を渡さないと決めた判断を裏口から戻すことになる。スレッド文脈と本キーは会話についての 1 つの言明であって、スコープ規則を共有する。**括弧内の文がこのキーの本体である**: タスクの URL はメンション自身を指すので、スレッドの途中でメンションされたエージェントには会話の入口が渡らない。本文に入るスレッド文脈は直近 `thread_context_limit` 件の**窓**であって、その外側へ辿る手段ではない。既定文は「文脈は窓である／この URL がその外側への入口である」と明言しており、落とすと切り取られた会話をそのまま全体だと思って答えるエージェントに戻る。「any thread context below」と条件形で書いてあるのは、下のセクションが常に本文とは限らないため —— 文脈の取得に失敗すると `body_thread_unavailable` に差し替わり、そこではこのリンクの価値はむしろ上がる。`body_attachment_header` と同じく**見出しは利用者の言語・括弧内は英語**で、前者はペインを見る人間が読むラベル、後者はエージェントへの指示だからである | `{url}` |
| `body_thread_header` | スレッド文脈セクションの見出し | `{count}` |
| `body_thread_line` | スレッド文脈 1 行ぶん | `{line}` |
| `body_thread_unavailable` | 文脈の取得に失敗したときにセクションごと差し替わる文 | — |
| `classifier_system` | リポジトリ分類の system プロンプト | `{repo_names}` |
| `classifier_user` | 対応する user メッセージ | `{mention_text}` `{thread_context}` `{catalog}` |
| `classifier_correction` | 応答が JSON として壊れていたときの再試行ターン | — |
| `reply_check_criteria` | **返信要否判定の基準**。両方の backend が読む —— chat は `reply_check_system` の `{criteria}` に、decisions はそのまま質問文になる。組み込みは「共有・FYI・Cc・お知らせ・会議の案内・お礼だけ・軽い依頼・完了報告をリアクションで求める作業依頼・bot の依頼や確認依頼は `no_reply`、人間の依頼・質問・確認依頼はすべて `reply`、迷ったら `reply`」。**組織固有の絵文字名（完了報告に使うもの）はここに書き足す** —— 組み込みはそれを知らない | — |
| `reply_check_system` | 返信要否判定の system プロンプト（chat のみ）。回答形は `{"reply": "reply" \| "no_reply", "confidence", "reason"}` で、`reason` はメンションと同じ言語の 1 文（DM に載る） | `{criteria}` |
| `reply_check_user` | 同 user メッセージ（chat のみ）。`{sender}` は `bot` / `human` | `{sender}` `{mention_text}` `{thread_context}` |
| `reply_check_correction` | 返信要否判定の応答が JSON として壊れていたときの再試行ターン（chat のみ） | — |

注意点。

- **`{text}` は引用済みで渡る。** 書き換えは展開の前に行われるので、先頭の `> ` を落としたテンプレートでも継続行は壊れず、`> ` を残しても二重引用にならない
- **`{text}` `{thread_context}` `{catalog}` の中身は Slack の投稿者が決められる。** 展開はシングルパスなので、本文に `{catalog}` と書かれたメンションはその文字列として挿入されるだけで、候補リストの差し込みにはならない
- 未知のプレースホルダはそのまま出力され、起動時に警告としてログに出る。**エラーにしないのは意図的である** — 症状は下書きに見える `{token}` であって目に見える。コアの `rubric` がエラーにするのは、あちらが検収の判定条件で、壊れても症状が「検収が緩くなる」だけだからである
- **`reply_check_criteria` の悪い上書きは、メンションを黙って落とす方向に効く。** 返信不要と判定されたメンションはタスクにならない（DM は届き、リアクションで救える）。基準を広げすぎたと思ったら、まず DM の理由を読むこと。
- ここは **LLM 向けのプロンプトのみ**である。悪い上書きは分類の劣化や返信案の質低下に留まり、完了検知は壊せない。この被害範囲の違いが、コア側の上書き面を削除しつつ**このテーブルを残した**理由である

## `[discord]`

```toml
[discord]
bot_token = "op://Dev/Discord/bot_token"   # 必須
operator_user_id = "111111111111111111"    # 必須。自分の Discord ユーザー ID
```

`[discord]` の全キー（未知のキーはエラー。導入手順は [Discord セットアップ](discord-setup.ja.md)）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `bot_token` | string | 必須 | Bot Token（Developer Portal → Bot）。**ユーザートークンという選択肢はありません** —— Discord は通常アカウントの自動化を禁止しているため、アプリが投稿できるのは bot 名義だけです |
| `operator_user_id` | string | 必須 | 自分の Discord ユーザー ID。**誰の投稿がタスクを起こすかを決める値**で、既定ではこの ID の投稿だけです。**全桁が数字**で、開発者モードの「ID をコピー」で取れます。ユーザー名を書くと起動時に弾かれます |
| `api_url` | string | `https://discord.com/api/v10` | REST のベース URL |
| `source_name` | string | `discord` | このソースの名前（タスクの `source` に入る） |
| `max_retries` | int | 3 | 再送可能な失敗の再試行回数 |
| `watch_backfill_limit` | int? | 100 | 起動時に読み直す件数（1 チャンネルあたり）。**Discord の上限が 100** なので、超える値は起動時に拒否されます。`0` も拒否 |
| `watch_backfill_max_age_hours` | int? | 24 | 起動時に遡る時間の上限。`0` は拒否 |

トリガは `trigger = { channel = "…", channel_name = "…", repo = "…" }`（+ 任意の `from`）です。**このソースにはトリガがこれしかない**ので、監視するワークフローが 1 本も無い設定は起動時にエラーになります。

## `[routine]`

routine（定期実行）は**ファイル**で定義し、`config.toml` には置きません。routine 1 つが 1 ファイル `<config dir>/routines/<host>/<name>.md` です。`<host>` は `hosts/<host>.toml` と同じ名前、`<config dir>` は `--config` を渡したときはその親、それ以外は `$XDG_CONFIG_HOME/totsuka` です。自分の host のディレクトリが無いマシンでは何も走りません。

```markdown
---
repo: my-repo              # 必須。[[repositories]] の name と完全一致
schedule: "0 9 * * 1-5"    # 必須。cron 5 フィールド（分 時 日 月 曜日）、ローカル時刻
workflow: routine          # このソースを使う workflow が 1 つなら省略可
catchup_window: 6h         # 省略時は [routine].catchup_window
enabled: false             # 省略時 true。false はスケジュールだけを止める（手動実行は可）
---
依存関係の更新を確認して、必要なら PR を出してください。
```

- frontmatter は YAML ではなく平らな `key: value` 行です。値は `"…"` / `'…'` で囲んでよく、空白の後の `#` はコメントです。**未知のキー・同じキーの重複・必須キーの欠落・空の本文は、その routine のエラー**になります（ログに 1 回出し、他の routine は動き続けます）
- `schedule` の各フィールドは `*`・数値・`a-b`・`*/n`・`a-b/n`・それらのカンマ区切りです。曜日は `0`–`7`（0 と 7 が日曜）。日と曜日の両方を制限すると、**どちらかに合う日**に走ります（`*` で始まるフィールドは制限に数えないので、`0 9 */2 * 1` は「奇数日かつ月曜」です）。`MON` などの名前と `@daily` は使えません
- ディレクトリは 30 秒ごとに読み直すので、編集は再起動なしで効きます。時差は起動時に 1 回だけ取るので、**夏時間の切り替えは次の起動から反映されます**
- **PC のスリープ・停止中や `run` の停止中に逃した実行は、`catchup_window` 以内の直近 1 回にまとめて**、戻ったときに 1 回だけ走ります。それより古い回は捨てます。`0` は「時刻どおりのときだけ」です。**ファイルを書いた時刻（分に切り捨て）より前の回は取り戻しません** —— 作ったばかり・`enabled` に戻したばかり・編集したばかりの routine が、直前に過ぎた回をすぐ走らせることはありません
- **前回の実行が終わっていなければ（入力待ちも含む）その回は飛ばします**（キューに積みません）。手動実行（`totsuka routine run <name>`）も同じ理由で断られます。手動実行は定期の回を消費しません

`[routine]` の全キー（未知のキーはエラー）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `catchup_window` | string | `24h` | 逃した実行を取り戻す範囲。`0` / `90m` / `24h` / `7d` の形。routine 自身の `catchup_window` が勝つ |
| `source_name` | string | `routine` | このソースの名前（タスクの `source` に入る） |

routine の workflow は `source = "routine"` の `[[projects]]` を指します。**このソースは何も書き戻さない**ので `output = "none"` にします。無人で走るため **`profile = "unattended"`** を使ってください。`design` / `implement` は完了時に pane 上であなたの承認を待ち、`answer` / `triage` は既定の出力が `source` なので弾かれ、profile を書かないと許可の設定が入らず Claude が許可プロンプトで止まりえます:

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
trigger = {}               # キーは読まない。書くと起動時にエラー
agent = "herdr"
profile = "unattended"     # implement・出力 none・許可プロンプトなし・完了承認なし
```

## `[herdr]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `socket_path` | string? | なし | ソケットの明示パス。解決順の最上位 |
| `session` | string? | なし | 名前付きセッション。`socket_path` 未設定時に使う |
| `[herdr.layout]` | テーブル | 下記 | ディスパッチした pane の配置 |
| `[herdr.kind_map]` | テーブル | `{}` | 実行ファイル名を herdr 側の語彙へ写像する |
| `[identity]` | テーブル | `{ enabled = true }` | ディスパッチがリポジトリとタスクを herdr へ報告するか |
| `request_timeout_secs` | int | 30 | ソケット呼び出し 1 本あたりのタイムアウト |

ソケットの解決順は `socket_path` > `session` > `HERDR_SOCKET_PATH` > `HERDR_SESSION` > 既定パス。

**herdr は 0.7.5 以降が必要。** それより古い herdr に対しては初期化を拒否し、`config validate` と `doctor` がバージョンを名指しで報告する。検査は herdr 自身のバージョンを読むもので、**上限は無い** — 新しい herdr を拒否することはない。

## `[herdr.identity]`

```toml
[herdr.identity]
enabled = true   # 既定
```

ディスパッチは workspace と root pane の**両方**へメタデータを報告する。サイドバーはパネルごとに名前の解決先が違うので、片方だけでは片方のパネルしか直らない。

| token | 値 |
|---|---|
| `totsuka_task` | タスク ID を**そのまま**。比較に使う機械識別子なので整形も切り詰めもせず、上限に収まらない ID は**送らない**（切れた識別子は無い識別子より悪い） |
| `repo` | リポジトリ名（古いオーケストレータからは届かないので省かれる） |
| `task` | タスクのタイトル。**表示用**なので空白を畳んで切り詰める |
| `mode` | `plan` / `implement` |

**totsuka はサイドバーの行構成を書き換えない。** herdr の設定は herdr と運用者のものである。**スニペットを入れていない環境では、報告してもラベル以外は何も変わらない。**

**両方の報告が成功したときだけ**、workspace のラベルを `{repo}: {タイトル}` に rename する。機械可読な所有マーカーは workspace の作成時点で書かれるので、rename に失敗しても残る。リポジトリ名が無ければ rename しない。

**報告の失敗はディスパッチを落とさない**（警告のみ）。identity は装飾であり、herdr が一瞬詰まっただけで走れるタスクを失うほうが高くつく。

`enabled = false` で報告が止まる。

### `[herdr.kind_map]`

herdr は実行ファイルを自身の固定語彙から選ぶので、プラグインは**ファイル名**をその語彙へ翻訳する。`claude` / `codex` / `opencode` はそのまま通るため、通常このテーブルは要らない。必要になるのは、herdr が知らない名前のラッパースクリプトを使うときだけである。

```toml
[herdr.kind_map]
my-claude = "claude"
```

- キーは**ファイル名**と比較する（パスではない）。`/opt/bin/my-claude` は `my-claude` で引く
- 値は検証しない。未知の値は herdr 自身が拒否する。語彙をこちらに複製すると、herdr が増やしたときに黙って食い違う
- `[tools]` レジストリには置かない。あちらは agent に依存しない共有設定なので、herdr 固有の語彙を持ち込むと herdr を使わない構成にも漏れる

### `[herdr.layout]`

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `shell` | bool | `true` | 併設シェル pane を出すか。`false` ならエージェントが全画面になり、他の 2 キーは無視される |
| `direction` | `"down"` / `"right"` | `"down"` | 分割方向。他の値は起動時エラー（`up` / `left` は herdr に存在しない） |
| `ratio` | float | `0.8` | **エージェント側**の取り分。**範囲検査はせず**そのまま渡す |

- 既定は「エージェントを上 80%、シェルを下 20%」
- **併設シェルにはフックの環境変数（Bearer トークンを含む）が渡らない。** 人間が直接叩くシェルにトークンを常駐させないためである
- **レイアウトの失敗はディスパッチを落とさない。** 警告を出して続行し、シェルなし（または herdr の既定配置）に落ちる。`ratio` が不正で herdr が拒否した場合も同じ経路になる

## `[orca]`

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

`[orca]` の全キー（未知のキーはエラー。入れ子のテーブルも同じ）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `orca_bin` | string | `"orca"` | `orca` CLI（`PATH` 上の名前か絶対パス） |
| `request_timeout_secs` | int | `30` | `orca` 1 回の呼び出しの上限秒。超えたら止める。`terminal wait --timeout-ms` / `terminal send --wait-submit` のように自分で待ち時間を指定する呼び出しだけは、「その待ち時間 + 10 秒」とこの値の**大きいほう**で止める（足し算ではない） |
| `[layout]` | テーブル | 下記 | エージェントのタブの配置 |
| `[identity]` | テーブル | `{ enabled = true }` | dispatch がタスク名を orca のサイドバーへ出すか |

`[orca.layout]`:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `shell` | bool | `false` | エージェントの端末から併設シェルを分割するか。**herdr の既定と逆**です。orca はタスクの worktree をサイドバーに出しており、端末はそこから 1 クリックで開けます。分割すると orca のフォーカスも新しい pane へ移ります |
| `direction` | `"horizontal"` か `"vertical"` | なし（orca の既定） | 分割の方向。綴り違いは起動時のエラーになります（分割そのものは best-effort） |

`[orca.identity]`:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `enabled` | bool | `true` | orca のサイドバーで worktree の名前を `{repo}: {title}` にする。拒否されても dispatch は失敗しません |

- **先に各リポジトリを orca に登録してください**（`orca repo add --path <repository>`）。未登録だと dispatch はその旨のエラーで失敗します。
- **廃止キーは名指しで拒否されます。** `agent` / `setup` / `repo_selector` / `plan_prompt_prefix` / `poll_interval_ms` は、代わりの設定（`[tools]` / `default_tool` など）を示すメッセージで起動時に落ちます。

## `[rex]`

タスクごとに Rex のセッション（名前は `{repo}: {title}`）を作り、その中でエージェントを動かします。

```toml
[plugins.rex]
enabled = true
kind = "agent_ide"

[rex]                       # すべて省略可
# rex_bin = "rex"
# request_timeout_secs = 30
```

`[rex]` の全キー（未知のキーはエラー）:

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `rex_bin` | string | `"rex"` | `rex` CLI（`PATH` 上の名前か絶対パス）。Rex は `rex` を自分の端末の中でしか `PATH` に入れないので、既定の `rex` が見つからなければ Mac アプリ内のものを使います: `/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS/rex` |
| `request_timeout_secs` | int | `30` | `rex` 1 回の呼び出しの上限秒。超えたら止めます。`rex wait --for <n>s` だけは「n + 10 秒」とこの値の**大きいほう**で止めます |

- **Rex を起動しておいてください**（Rex アプリを開く）。登録などの前準備は要りません。
- 通知やタスク行のクリックで Rex アプリをタスクのセッションに切り替えるには、Rex の設定で **Remote Control** を有効にしてください。無効でも、セッション内でタスクの端末を前面にし、Rex アプリを前面に出すところまでは行います。

## `[macos]`

通知の設定です。**メニューバーアプリも同じ `[macos]` を読みます。** アプリは `run` の通知を `filter` に通してから出し、通知やタスク行のクリックで、herdr のワークフローなら `activate_bundle_id` のアプリを前面に出します（`agent` が orca / rex のワークフローでは Orca / Rex アプリを前面に出し、このキーは読みません）。

**`[macos]` を書くには `[plugins.macos]` の宣言が要ります**（無いと `config validate` が「unknown top-level table」で落とします）。アプリだけに通知させるなら、プラグインを無効にして宣言します:

```toml
[plugins.macos]
enabled = false             # 通知はアプリが出す。CLI の run からも通知したいなら true
kind = "notifier"

[macos]
backend = "terminal_notifier"            # クリックでタスクの pane を開く（下記）
activate_bundle_id = "org.alacritty"     # 使っているターミナルによる

[macos.filter.events]                    # 全ワークフローに効く。既定は全部 on
done = false

[macos.filter.workflows.slack-reply]     # ワークフロー別。全体の設定より優先される
waiting_input = false
```

`[macos]` の全キー（未知のキーはエラー。入れ子のテーブルも同じ）。**ただし未知のキーを拒否するのは有効な notifier プラグインだけです。** `config validate` は無効なプラグインを起動しないので、上の `enabled = false` の形では `donee = false` のような綴り違いも通り、アプリは知らないキーを黙って無視します。アプリだけで使うなら、キー名はこの表から写してください。クリックで pane を開く設定は [click-to-focus のセットアップ](click-to-focus-setup.ja.md):

| キー | 型 | 既定 | 意味 |
|---|---|---|---|
| `backend` | `"osascript"` か `"terminal_notifier"` | `"osascript"` | 通知の出し方。`osascript` はいつでも使えますが、クリックしても pane は開きません。`terminal_notifier` はクリックで `click_command` を実行し、`activate_bundle_id` を前面に出します（`terminal-notifier` が無ければ通知ごとに `osascript` へ落ちます） |
| `osascript_bin` | string | `"osascript"` | `osascript` の実行ファイル |
| `terminal_notifier_bin` | string | `"terminal-notifier"` | `terminal-notifier` の実行ファイル |
| `activate_bundle_id` | string? | なし | クリックで前面に出すアプリの bundle id（例 `org.alacritty`）。未設定なら notifier プラグインは何も前面に出しません。アプリは orca / rex のワークフローではこのキーに関係なく Orca / Rex を前面に出します |
| `click_command` | string | `"totsuka focus {task_id}"` | クリックで実行するシェルコマンド。`{task_id}` はシェル引用して埋め込まれます。空文字列で無効になります |
| `[filter.events]` | テーブル | 全部 on | 全ワークフロー共通の、イベントごとの on/off |
| `[filter.workflows.<name>]` | テーブル | なし | ワークフロー別の on/off。`[filter.events]` より優先されます |

2 つのフィルタのテーブルに書けるキーは同じ 6 つの `bool` で、書かなければ上の段に従い、最後は on です: `waiting_input` / `done` / `failed` / `pending` / `escalated` / `verification_pending`。

**入れ子は `[macos.filter.events]` で、`[macos.notifier.filter.events]` ではありません。** `[macos]` の中身がそのまま設定です。

## 例

設計から実装へのハンドオフ（**GitHub のみ**。Notion のページは全ワークフローを通して 1 回しか実行されないので、design を通ったページを implement が拾うことはありません）。

```toml
[[workflows]]
name = "design"
projects = ["tomo-prj"]
trigger = { status = "設計待ち" }
profile = "design"          # mode / output / verification を解決する
agent = "herdr"
on_success = { status = "設計レビュー待ち" }

[[workflows]]
name = "implement"
projects = ["tomo-prj"]
trigger = { status = "実装待ち" }
profile = "implement"
agent = "herdr"
on_success = { status = "レビュー待ち" }
```

---

このページは内部ドキュメント `ai-docs/development/config-reference.md` から生成されている。設計上の判断や実測の経緯はそちらにある。

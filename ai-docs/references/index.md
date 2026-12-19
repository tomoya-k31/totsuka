# references

外部資料の要約ミラー（Citationsの参照先）。

<!-- concept を追加・改名・削除したら `bash scripts/okf-index-build.sh` を実行する。
     description は frontmatter から転記される（手で書かない）。
     並び順と表示タイトルは手で決めてよい — スクリプトはそれを保存する。 -->
<!-- okf:index:begin -->
* [herdr Socket API / 統合エージェント capability（外部一次情報ミラー）](herdr-socket-api.md) - herdr の Socket API（NDJSON・1接続1リクエストの接続モデル・workspace/pane/agent メソッド・events.subscribe・agent_status・pane レイアウト）と統合エージェント capability マトリクスの要約。agent_ide プラグイン（#60/#124/#356）設計の根拠。protocol 17 で agent.start が manifest 駆動（kind + 既存 pane）へ、プロンプト投入が agent.prompt へ変わった破壊的変更を含む。Claude Code は lifecycle authority を持たず状態は screen manifest 由来（done は発火しない）という制約を含む。
* [orca CLI 制御サーフェス / エージェント capability（外部一次情報ミラー）](orca-cli-control.md) - orca（onorca.dev / stablyai/orca ADE）を CLI から制御する手段（worktree/terminal/automations、tui-idle 状態検知、セレクタ、permission-bypass フラグ、resume/hibernation）の要約。agent_ide プラグイン（#61）設計の根拠。Claude Code は状態が status-line hook 由来の OSC state dots に依存し、構造化 plan/preview API を持たないという制約を含む。
* [Rex CLI 制御サーフェス（外部一次情報ミラー + 実測）](rex-cli-control.md) - Rex（superlogical の端末マルチプレクサ）を rex CLI / API から制御する手段の要約。セッション・ブロック・run・wait・capture・block.event、終了コード、Program Status Protocol（OSC 7501）と Program Resume Protocol（OSC 7577）、--env が保存されること、rex が PATH に無いこと。agent-ide-rex（ADR-0122）の根拠で、Rex 1.0.1（API revision 31）の実測を含む。
* [herdr サイドバー設定（[ui.sidebar.*] のトークン語彙）](herdr-sidebar-config.md) - herdr の左サイドバー（spaces / agents）の行構成を決める [ui.sidebar.*].rows の書き方。組み込みトークンの一覧、$name によるメタデータ参照、rows_by_agent によるエージェント種別ごとの差し替え、インラインスタイル、1 パネル 16 行・1 行 16 トークンの上限（report_metadata 側の 16 とは別物）を、herdr 0.7.5 / protocol 17 の実機確認から記録する。spaces と agents の語彙は包含関係ではなく、どちらにもリポジトリ名のトークンは無い。
* [herdr の暗黙契約（schema に載らない依存）](herdr-implicit-contracts.md) - totsuka が herdr の Socket API schema に載っていない振る舞いへ依存している箇所の一覧と、その確かめ方。metadata token 値の 80 文字上限（超過は黙って切られる）、pane id の w1:p1 形式、herdr 内部の 5 秒下限、workspace.create の env が root pane に適用されること、pane.split が env を継承しないこと（セキュリティ前提）を扱う。型化も CI の schema 差分もこの層を一切カバーしない。
<!-- okf:index:end -->

# glossary

ドメイン用語・社内略語。1用語=1ファイル。

<!-- concept を追加・改名・削除したら `bash scripts/okf-index-build.sh` を実行する。
     description は frontmatter から転記される（手で書かない）。
     並び順と表示タイトルは手で決めてよい — スクリプトはそれを保存する。 -->
<!-- okf:index:begin -->
* [Task（タスク）](task.md) - タスクソース由来の作業単位。共通スキーマ（plugin-protocol の Task 型）に正規化され、状態DBの1行として9状態のステートマシン（F-71）を遷移する。
* [Task Source（タスクソース）](task-source.md) - タスクの供給元（GitHub / Notion 等）。task_source プラグインが task/submit（push）・task/update_status・result/publish を実装して接続する。
* [Project（プロジェクト / domain）](project.md) - ソースが持つ、名前で指せる管轄単位（config.toml の [[projects]]）。github はボード、notion はデータベース、slack / discord はワークスペース / ギルド。[[workflows]].projects が取り込み元として、[[repositories]].project が起票先として指す。GitHub Projects の Project とは別の概念。
* [Agent IDE（エージェントIDE）](agent-ide.md) - コーディングエージェントを動かす実行環境（herdr / orca / Rex 等）。agent_ide プラグインが task/dispatch・session/attach・state/subscribe を実装して接続する。
* [Notifier（ノーティファイア）](notifier.md) - waiting_input / done / failed / pending イベントを人間へ届ける通知プラグイン。配送は fire-and-forget でタスク実行に影響しない（F-93）。
* [worktree（ワークツリー）](worktree.md) - タスク専用の git 作業ディレクトリ。「1 task = 1 repo = 1 worktree = 1 branch」の正規化単位で、完了後は掃除ポリシー（immediate / retention_days / keep_7d / keep_28d / manual）が「判定 → pane 解放 → 削除」の3段で適用される。
* [dispatch（ディスパッチ）](dispatch.md) - キュー済みタスクをエージェントに割り当てる操作。スロット確保 → worktree 準備 → task/dispatch RPC → セッションID永続化までを指す。
* [Workflow（ワークフロー）](workflow.md) - projects × trigger × mode × agent × output の名前付き束ね（F-80）。タスクは定義順の first-match で最大1つのワークフローに割り当てられる（F-81）。タスクソースは名指した projects の所有者として導出される。mode / output / verification は profile の 4 原型でまとめて指定することもできる。
* [エフェメラル承認フロー](ephemeral-approval.md) - エージェントの返信案をスレッド内エフェメラルに提示し、承認ボタン押下時のみ本人名義で送信する task-source-slack の仕組み。勝手に送信しないための防波堤。提示面は当初 self-DM 記録との 2 面だったが、押下後の後始末が片方だけ成功しうるため 1 面に減らした。押下後はナッジ DM に ✅/❌ を書き戻してからエフェメラルを削除し、書き戻せない構成では置換にフォールバックする。
* [会話継続（conversation continuity）](conversation-continuity.md) - 1 スレッド = 1 会話を 1 タスクとして扱い、追いメンションを同じタスクへの追加メッセージとして取り込むことで worktree・ブランチ・エージェントセッションを共有する仕組み。#242 でタスク同一性そのものを会話単位に変えた。
* [AI Tool（AI ツール）と 2 軸モデル](ai-tool.md) - pane 内で起動する AI エージェント CLI（Claude Code / Codex / OpenCode）。pane を管理する agent プラグイン（herdr 等）とは直交する軸で、[tools] レジストリと tool フィールド（workflow > repo > default_tool > 組み込み claude）で選択される。
* [pane（ペイン）](pane.md) - エージェント CLI が実際に動くターミナル区画（herdr の pane）。dispatch 時に worktree を cwd、label を totsuka + source task id として作られ、pane_control capability 越しの session/focus・session/release・session/list で制御され、寿命は worktree の掃除ポリシーに連動する。
* [click-to-focus（クリックで pane を開く）](click-to-focus.md) - 通知をクリックすると、その通知を出したタスクの herdr pane が前面に来る機能（F-94）。terminal-notifier の -activate（GUI 前面化）+ -execute（totsuka focus → 制御 UDS /focus → agent_ide の session/focus 委譲）の 2 段で実現し、縮退はすべて静か。
* [要対応（Attention）](attention.md) - 人間が動かさない限り永久に進まない非終端タスクの集合。pending / waiting_input / verifying / escalated / queued+wait_reason の 5 状態と、許可を求めて止まっている running からなり、メニューバーのバッジ（F-109）が数える対象。終端状態を含めないのは、含めると数字が単調増加して 0 に戻らなくなるため。
* [チャンネル監視トリガ（channel watch）](channel-watch.md) - 特定チャンネルへのトップレベル投稿そのものをトリガにして 1 投稿 = 1 タスクを起こす仕組み。メンションもリアクションも要らないぶん「投稿できる人」が実行できる人になるため、既定の起動者は操作者本人だけで、trigger.from が唯一の明示的な緩和口になる。会話継続の対象外。
* [起動時バックフィル（startup backfill）](startup-backfill.md) - チャンネル監視ソースが起動時に、監視チャンネルの直近 N 件かつ年齢上限以内を読み直して再送し、プラグイン停止中の取りこぼしを回収する仕組み。台帳が重複を Duplicate として無害化するため永続カーソルを持たず、取りすぎ側に倒してある（Discord は task/lookup で既知の投稿の再送を省く）。
* [Event Gateway（イベントゲートウェイ）](event-gateway.md) - Slack の配信を HTTPS で受け、本文を保存せずに座標へ射影して Pub/Sub へ流す、totsuka の外で動く常駐しないサービス。event_source = "gateway" のときだけ経路に入る。ゲートウェイが健全に動いているかぎり、totsuka が止まっている間もイベントは失われず、Slack による購読の自動無効化も起きない。
* [branch hint（ブランチヒント）](branch-hint.md) - タスクソースが Task に添える「この仕事が属する既存のブランチ」の名前（Task.branch_hint、protocol 0.7.5）。ソースは名前を言うだけで、implement のステージはそのブランチ上に、plan のステージはその先頭 commit に detached で worktree を作るという使い分けは core が持つ。repo hint と違って助言ではなく、honour できなければタスクは失敗する。
* [PR タスク](pr-task.md) - GitHub Project 上の PullRequest item から取り込まれた Task。id は PR の node id で、その PR を生んだ issue のタスクとは別物。branch hint に PR の head ブランチを持ち、design はその先頭 commit に detached な worktree で追加修正を設計し、implement はそのブランチ上で commit を積む。成果物はどちらも PR へのコメント。
* [Trigger（トリガー）](trigger.md) - ワークフローがどのタスクを取り込むかを決める条件（[[workflows]].trigger）。解釈するのはソースプラグインで、github / notion では取り込み条件（キー同士は AND、配列は OR）と除外条件 exclude（どれか 1 つに一致したら取り込まない）の 2 つからなる。
<!-- okf:index:end -->

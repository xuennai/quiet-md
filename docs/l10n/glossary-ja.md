# Japanese (ja) glossary

Terms and conventions for `src/l10n/ja.rs`. Chinese is the source and English is a reference. Add new strings using the terms below. If a concept isn't listed, check how macOS (Japanese) names it first, then Notion and Obsidian in Japanese; for Windows-only text, use Microsoft's Japanese terms. Once you choose a term, add it here.

## Conventions

| Topic | Rule |
|---|---|
| Register | Sentences (descriptions, messages, confirmations) use です・ます. Menu items, buttons, labels and toggles use a noun or the plain dictionary form of a verb: 「開く」, 「名前を変更」, 「ゴミ箱に入れる」. Toasts that report a finished action use 〜しました: 「コピーしました」. |
| Errors | 「〜できません：{}」 for a failure that is still happening, and 「〜できませんでした」 / 「〜に失敗しました」 for a one-off failure. Requests use 「〜してください」. Retries use 「もう一度お試しください」. Use 対応 for "supported" (「対応していません」), not サポート. |
| Changelog lines | Full sentences in です・ます past tense (「〜しました」, 「〜できるようになりました」) without a final 「。」, the same as the source. |
| Second person | Avoid あなた. Leave the subject out, or use 自分 for the user (「所有者：自分」). |
| Punctuation | Full-width 、。：？！（）「」『』. Use 「」 for quoted UI names and titles and 『』 for book titles. Use the single ellipsis character … exactly as the source does. Keep the source's ` · ` separators and ` / ` alternatives, with spaces around them. Keep ASCII parentheses only inside code or literal syntax. |
| Spacing | Put a half-width space between Japanese text and Latin words, numbers or placeholders: 「Markdown ファイル」, 「{} 個」, 「最大 4 組」. Exception: compact time expressions and dates have no space: 「5分前」, 「{}時間前」, 「1日前」, 「{y}年{mo}月{d}日」. |
| Long vowels | Follow Apple. Drop the trailing ー on フォルダ, コンピュータ, サーバ, ブラウザ, エディタ, フィルタ, ポインタ, プレースホルダ, マネージャ, インストーラ, ユーザ. Keep it where Apple or Microsoft keep it: サイドバー, リマインダー, カレンダー, メンバー, レイヤー, ギャラリー, エクスプローラー (Windows name). Use インターフェイス, the Apple spelling. |
| Keys | Write key names as Enter, Esc, Backspace, Space (スペース in prose), Tab, Ctrl, Alt, Shift. Copy ⌘⇧⌥⌃ and shortcuts such as Ctrl+Shift+M exactly. 「Enter で保存」. |
| Product | **Quiet**, never Quiet.md, except in the website domain. The CLI is lowercase `quiet`. Leave .quiet, .gitignore, .assets, Markdown, CSV, DocxXML, YAML front matter, PDF, PNG and SVG untranslated. |
| Third-party names | SiYuan (思源笔记), Feishu (飞书, as in the English UI), Obsidian, Notion, iCloud Drive (iCloud 云盘), Baidu. |

## Core concepts

| 中文 | English | 日本語 | Notes |
|---|---|---|---|
| 文档 | document | ドキュメント | Never 書類 or 文書. The exception is the macOS folder 文稿, which is 書類. |
| 笔记 | note | メモ | Quick note and notes app: クイックメモ, メモウインドウ, メモアプリ. A database's note column is メモ列. SiYuan 笔记本 is ノートブック. |
| 快速笔记 / 新建笔记窗口 | quick note / New Note Window | クイックメモ / 新規メモウインドウ | Matches the macOS Quick Note name. |
| 文件夹 | folder | フォルダ | 子文件夹 = サブフォルダ, 顶层文件夹 = 最上位フォルダ |
| 文档库 | library | ライブラリ | |
| 我的文档 | My documents | マイドキュメント | Quote it as 「マイドキュメント」 in sentences. |
| 主页 | Home | ホーム | |
| 数据库 (also 数据表, 多维表格) | database | データベース | The old name 数据表 is also translated as データベース. |
| 画板 | board | ボード | 未命名画板 = 名称未設定のボード |
| 置顶 / 取消置顶 | pin / unpin | ピン留め / ピン留めを外す | |
| 收藏 | favorites | お気に入り | |
| 回收站 | Trash | ゴミ箱 | 移到回收站 = ゴミ箱に入れる, 清空回收站 = ゴミ箱を空にする, 彻底删除 = 完全に削除 |
| 快捷键 | shortcut | ショートカット | 键盘快捷键 = キーボードショートカット, 全局快捷键 = グローバルショートカット, 组合键 / 一组 (one stroke) = キーの組み合わせ / 1 組 |
| 侧栏 | sidebar | サイドバー | 展开 / 收起侧栏 = サイドバーを表示 / 隠す |
| 目录 / 文档大纲 | outline / table of contents | 目次 | |
| 标题 (heading) | heading | 見出し | 一级标题 = 見出し 1 |
| 标题 (title) | title | タイトル | |
| 块 | block | ブロック | |
| 高亮块 | callout | コールアウト | |
| 分栏 / 栏 | columns / column | 段組み / 段 | A table column is 列. |
| 子页面 / 子文档 | child page | 子ページ | |
| 提及 | mention | メンション | |
| 日期提醒 / 提醒 | date reminder / reminder | 日付リマインダー / リマインダー | |
| 模板 | template | テンプレート | |
| 导入 / 导出 | import / export | 読み込む / 書き出す (noun: 読み込み / 書き出し) | macOS style |
| 打印 | print | プリント | macOS style. Don't use 印刷. |
| 阅读模式 / 编辑模式 | reading / editing mode | 閲覧モード / 編集モード | |
| 专注模式 | Focus Mode | 集中モード | |
| 打字机模式 | Typewriter Mode | タイプライターモード | |
| 段落聚焦 | paragraph focus | 段落フォーカス | |
| 引用列表 / 反向引用 | references / backlinks | 参照リスト / バックリンク | |
| 资源 | assets | リソース | |
| 版本历史 | version history | バージョン履歴 | |
| 未命名 | Untitled | 名称未設定 | macOS style |

## Menus and editing (macOS Japanese)

| 中文 | English | 日本語 |
|---|---|---|
| 文件 / 编辑 / 显示 / 前往 / 窗口 / 帮助 | File / Edit / View / Go / Window / Help | ファイル / 編集 / 表示 / 移動 / ウインドウ / ヘルプ |
| 格式 / 插入 | Format / Insert | フォーマット / 挿入 |
| 设置… / 关于 Quiet / 退出 Quiet | Settings… / About / Quit | 設定… / Quiet について / Quiet を終了 |
| 隐藏 Quiet / 隐藏其他 / 全部显示 | Hide / Hide Others / Show All | Quiet を非表示 / ほかを非表示 / すべてを表示 |
| 撤销 / 重做 | Undo / Redo | 取り消す / やり直す |
| 剪切 / 拷贝, 复制 / 粘贴 / 全选 | Cut / Copy / Paste / Select All | カット / コピー / ペースト / すべてを選択 |
| 创建副本 | Duplicate | 複製 |
| 粘贴为纯文本 | Paste as plain text | プレーンテキストとしてペースト |
| 最小化 / 缩放 | Minimize / Zoom | しまう / 拡大/縮小 |
| 最大化 / 还原 (Windows title bar) | Maximize / Restore | 最大化 / 元に戻す（縮小） |
| 进入 / 退出全屏 | Enter / Exit Full Screen | フルスクリーンにする / 解除 |
| 新建 | New | 新規 (新建文档 = 新規ドキュメント) |
| 重命名 | Rename | 名前を変更 |
| 在访达中显示 | Show in Finder | Finder で表示 |
| 在文件资源管理器中显示 | Show in File Explorer | エクスプローラーで表示 |
| 应用程序 / 文稿 / 桌面 | Applications / Documents / Desktop | アプリケーション / 書類 / デスクトップ |
| 通用 / 外观 / 关于 / 高级 | General / Appearance / About / Advanced | 一般 / 外観 / 情報 / 詳細 |
| 检查更新 / 更新 | Check for Updates / Update | アップデートを確認 / アップデート |
| 跟随系统 / 浅色 / 深色 | System / Light / Dark | システムに合わせる / ライト / ダーク |
| 输入法 | input method | 入力ソース |

## Formatting and blocks

| 中文 | 日本語 |
|---|---|
| 正文 | 本文 |
| 加粗 / 斜体 / 下划线 / 删除线 | 太字 / 斜体 / 下線 / 取り消し線 |
| 行内代码 / 代码块 | インラインコード / コードブロック |
| 无序列表 / 有序列表 / 待办事项, 任务列表 | 箇条書きリスト / 番号付きリスト / ToDo リスト |
| 引用 / 分割线, 分隔线 | 引用 / 区切り線 |
| 表格 / 单元格 / 行 / 列 | 表 / セル / 行 / 列 |
| 图片 / 视频 / 附件 | 画像 / 動画 / 添付ファイル |
| 公式 | 数式 |
| 图表 (Mermaid) | 図 |
| 描述 (caption) | キャプション |
| 裁剪 | トリミング |
| 左对齐 / 居中对齐 / 右对齐 | 左揃え / 中央揃え / 右揃え |
| 缩进 / 增加缩进 / 减少缩进 | インデント / インデントを増やす / インデントを減らす |
| 文字颜色 / 背景颜色 | 文字の色 / 背景色 |
| 封面 / 图标 | カバー / アイコン |
| 查找和替换 / 区分大小写 / 全词匹配 / 正则表达式 | 検索と置換 / 大文字と小文字を区別 / 単語単位で検索 / 正規表現 |

## Database

| 中文 | English | 日本語 |
|---|---|---|
| 字段 / 记录 / 视图 | field / record / view | フィールド / レコード / ビュー |
| 筛选 / 排序 / 分组 | filter / sort / group | フィルタ / 並べ替え / グループ化 |
| 填色 | color rows | 色付け |
| 统计 | summary | 集計 |
| 单选 / 多选 / 复选框 | single / multiple select / checkbox | 単一選択 / 複数選択 / チェックボックス |
| 人员 / 成员 | person / members | ユーザ / メンバー |
| 关联 / 双向关联 / 查找引用 | link / two-way link / lookup | リンク / 双方向リンク / ルックアップ |
| 自动编号 | auto number | 自動採番 |
| 表格视图 / 看板 / 日历 / 甘特图 / 表单 | grid / kanban / calendar / Gantt / form | グリッドビュー / カンバン / カレンダー / ガントチャート / フォーム |
| 冻结 | freeze | 固定 |
| 主字段 | primary field | プライマリフィールド |
| 选项 | option | オプション |
| 为空 / 不为空 / 等于 / 包含 | is empty / not empty / is / contains | 空である / 空ではない / 等しい / 含む |

## Vim mode

| 中文 | English | 日本語 |
|---|---|---|
| Vim 编辑模式 | Vim mode | Vim モード |
| 普通 / 插入 / 可视模式 | Normal / Insert / Visual | ノーマル / 挿入 / ビジュアルモード |
| 整行可视 | Visual line | ビジュアル行 |
| 删除 / 修改 / 复制 (yank) / 粘贴 | delete / change / yank / paste | 削除 / 変更 / ヤンク / ペースト |
| 整行 | whole line | 行全体 |
| 文本对象 / 内部 / 连同边界 | text object / inner / around | テキストオブジェクト / 内側 / 外側を含む |
| 词 / 字符 | word / character | 単語 / 文字 |
| 行首 / 行尾 / 文档开头 / 结尾 | line start / end, document start / end | 行頭 / 行末 / ドキュメントの先頭 / 末尾 |
| Flash 跳转 / 标签 | Flash jump / label | Flash ジャンプ / ラベル |

## Board (whiteboard)

| 中文 | 日本語 |
|---|---|
| 画布 / 画框 / 元素 | キャンバス / フレーム / 要素 |
| 描边 / 填充 / 实心 / 斜线 / 交叉线条 | 線 / 塗りつぶし / ベタ塗り / 斜線 / 網掛け |
| 编组 / 解除编组 / 锁定 | グループ化 / グループ化を解除 / ロック |
| 绑定 / 吸附 | バインド / スナップ |
| 置于顶层 / 置于底层 / 上移一层 / 下移一层 | 最前面へ / 最背面へ / 前面へ / 背面へ |
| 色调明暗 | 濃淡 |

## Recurring phrases

| 中文 | 日本語 |
|---|---|
| 已复制 / 已删除 / 已恢复 | コピーしました / 削除しました / 復元しました |
| 正在…中 / 正在下载… | 〜中… / ダウンロード中… |
| 请稍后再试 / 请重试 | しばらくしてからもう一度お試しください / もう一度お試しください |
| 原文件保持原样 | 元のファイルはそのままです |
| 撤销可以恢复。 | 取り消すと元に戻せます。 |
| 开 / 关 (toggle) | オン / オフ (〜をオンにしました) |
| 推荐 | おすすめ |
| 默认 | デフォルト (never 既定) |

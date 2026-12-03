# Glossary: Traditional Chinese (Taiwan), `zh_tw`

This glossary fixes the terms used in `src/l10n/zh_tw.rs`. Follow it when you add or change strings so the interface stays consistent. Traditional Chinese here means **Taiwan usage**, not a character-by-character conversion of Simplified Chinese: 文件 (not 文檔), 資料夾 (not 文件夾), 檔案, 設定, 程式碼, 支援, 網路, 記憶體, 游標, 預設 and so on.

References, in order of precedence:
1. macOS Traditional Chinese (Taiwan) system UI: menu names, Finder, edit actions (還原 / 重做 / 剪下 / 拷貝 / 貼上), 丟到垃圾桶, 結束, 按一下 / 按兩下, 快速鍵, 剪貼板, iCloud 雲碟.
2. Windows Traditional Chinese, but only for Windows-specific strings: 檔案總管, 還原 (window "Restore").
3. Notion, Obsidian and Lark in Traditional Chinese, for note-app and database concepts.

The Chinese key (Simplified) is the source. English is a reference only. Where they disagree, use what the UI actually shows (check the call site).

## Voice, punctuation, formatting

| Topic | Rule |
|---|---|
| Person | Formal **您** for the user, never 你. The one exception is the literary font-preview sample paragraph (好的閱讀字型…), which keeps 你 as prose. |
| Tone | Plain, polite statements. Use 請… for requests. Confirmations are questions such as 確定要…嗎？ or a direct question like 將文件庫改為真實資料夾？. |
| Buttons and menu items | Short verb phrases with no punctuation: 新增文件, 丟到垃圾桶. |
| Punctuation | Full-width ，。：；？！（）. Quotes and UI names use 「」, nested 『』. Never use “” for UI names. |
| Ellipsis | The single character `…`, exactly as in the source, e.g. 設定…. If the source has `...`, keep it. |
| Separators | Keep the source's ` / `, ` · ` and ` › ` with their spaces, e.g. 設定 › 文件庫. Use 、 for lists in a sentence. |
| CJK / Latin spacing | Put one half-width space between Han characters and Latin letters or digits: 匯入 {} 個 Markdown 檔案, 提前 5 分鐘. Not before full-width punctuation. |
| Numbers / dates | Use 年 月 日 with spaces around numbers in prose (`{vy} 年 {vm} 月`). Compact templates stay as the source has them: `{mo}月{d}日`. Weekdays are 週一…週日. "This/next week" is 本週 / 下週. |
| Measure words | 份 for 文件, 篇 for 筆記, 個 for 檔案 / 資料夾 / 項目, 筆 for 記錄 (database records). |
| Keep verbatim | Placeholders (`{}`, `{n}`, `{p}`…), plural syntax, `#`, ⌘⇧⌥⌃, Ctrl+Shift+M, Esc / Enter / Backspace, file names and commands (`quiet`, `.quiet`, `.gitignore`, `.assets`), Markdown, CSV, DocxXML, YAML front matter, Mermaid, LaTeX, PDF, Agent, Skill, CLI. |
| Product name | **Quiet**. The CLI is lowercase `quiet`. Don't write Quiet.md. |

## Core concepts

| 中文 | English | 譯法 | Notes |
|---|---|---|---|
| 文档 | document | 文件 | Measure word 份. 我的文档 → 我的文件. |
| 笔记 | note | 筆記 | 快速笔记 → 快速筆記 (quick-note window). |
| 文件 (file on disk) | file | 檔案 | |
| 文件夹 | folder | 資料夾 | 顶层文件夹 → 頂層資料夾; 子文件夹 → 子資料夾 |
| 文档库 | library | 文件庫 | Distinct from 資料庫 (database). |
| 主页 | Home | 首頁 | 项目主页 → 專案首頁 |
| 数据库 / 数据表 (old name) | database | 資料庫 | Anything that refers to the database feature, including the key 数据表, uses 資料庫. |
| 多维表格 | Base | 多維表格 | Lark term, kept as a search keyword. |
| 画板 | board / whiteboard | 白板 | 新建画板 → 新增白板 |
| 置顶 | pin / Pinned | 釘選 | 取消置顶 → 取消釘選; 已添加到“置顶” → 已釘選 |
| 收藏 | Favorites | 收藏 | |
| 回收站 | Trash | 垃圾桶 | 移到回收站 → 丟到垃圾桶; 清空回收站 → 清空垃圾桶 |
| 彻底删除 / 永久删除 | delete permanently | 永久刪除 | |
| 快捷键 | keyboard shortcut | 快速鍵 | 全局快捷键 → 全域快速鍵; 组合键 → 組合鍵 |
| 侧栏 | sidebar | 側邊欄 | Never 側欄. |
| 目录 / 文档大纲 | outline / table of contents | 目錄 / 文件大綱 | Follow the source word. |
| 标题 | title / heading | 標題 | 一级标题 → 標題 1 |
| 正文 | body text | 內文 | 正文字号 → 內文字體大小 |
| 块 / 内容块 | block | 區塊 / 內容區塊 | 代码块 → 程式碼區塊 |
| 高亮块 | callout | 提示框 | |
| 分栏 | columns | 分欄 | One column = 欄 (新增分栏 → 新增欄). |
| 子页面 / 子文档 | child page / subdocument | 子頁面 / 子文件 | |
| 提及 | mention | 提及 | |
| 日期提醒 | date reminder | 日期提醒 | 提前 5 分钟 → 提前 5 分鐘 (not "5 分鐘前") |
| 倒计时 | countdown | 倒數計時 | |
| 模板 | template | 範本 | |
| 主题 | theme | 主題 | |
| 导入 / 导出 | import / export | 匯入 / 匯出 | |
| 版本历史 / 历史版本 | version history | 版本紀錄 / 歷史版本 | Use 紀錄 for history/log and 記錄 for database records. |
| 反向引用 | backlinks | 反向連結 | |
| 双链 | wikilink | 雙向連結 | |
| 阅读模式 / 编辑模式 | reading / editing mode | 閱讀模式 / 編輯模式 | |
| 专注模式 / 打字机模式 / 段落聚焦 | Focus / Typewriter / Paragraph focus | 專注模式 / 打字機模式 / 段落聚焦 | |
| 公式 (math, LaTeX) | equation | 方程式 | 转为公式 → 轉為方程式 |
| 公式 (database) | formula | 公式 | |
| 思源笔记 | SiYuan | 思源筆記 | |
| Obsidian 库 | vault | 儲存庫 | |

## Menus and edit actions (macOS TW names)

| 中文 | English | 譯法 |
|---|---|---|
| 文件 (menu) | File | 檔案 |
| 编辑 | Edit | 編輯 |
| 显示 (menu) | View | 顯示 |
| 窗口 | Window | 視窗 |
| 帮助 | Help | 說明 |
| 设置… | Settings… | 設定… |
| 退出 Quiet | Quit Quiet | 結束 Quiet |
| 隐藏 Quiet / 隐藏其他 / 全部显示 | Hide / Hide Others / Show All | 隱藏 Quiet / 隱藏其他 / 顯示全部 |
| 最小化 / 缩放 | Minimize / Zoom | 最小化 / 縮放 |
| 进入 / 退出全屏幕 | Enter / Exit Full Screen | 進入 / 結束全螢幕 |
| 撤销 | Undo | 還原 |
| 重做 | Redo | 重做 |
| 剪切 | Cut | 剪下 |
| 拷贝 / 复制 (copy) | Copy | 拷貝 |
| 复制 (duplicate) / 创建副本 | Duplicate | 複製 / 建立副本 |
| 粘贴 | Paste | 貼上 |
| 全选 | Select All | 全選 |
| 剪贴板 | clipboard | 剪貼板 |
| 恢复 (restore a version or a Trash item) | Restore | 回復 (as in Time Machine). Not 還原, which means Undo. |
| 还原 (window, Windows) | Restore | 還原 |
| 恢复默认 | Reset to default | 重設為預設值 |
| 新建 | New | 新增 |
| 打开 / 关闭 | Open / Close | 開啟 / 關閉 |
| 保存 | Save | 儲存 |
| 重命名 | Rename | 重新命名 |
| 移动到 | Move to | 移至 / 移動到 |
| 查找 / 替换 | Find / Replace | 尋找 / 取代 |
| 正则表达式 | regular expression | 規則運算式 |
| 搜索 | search | 搜尋 |
| 打印 | Print | 列印 |
| 单击 / 点击 | click | 按一下 |
| 双击 | double-click | 按兩下 |
| 拖动 / 拖拽 | drag | 拖曳 |
| 选择 (select content) / 选择 (choose) | select / choose | 選取 / 選擇 |
| 批量 | batch | 批次 |
| 访达 | Finder | Finder |
| 文件资源管理器 (Windows) | File Explorer | 檔案總管 |
| 文件管理器 (Linux) | file manager | 檔案管理員 |
| 应用 / 应用程序 | app / Applications | 應用程式 / 「應用程式」資料夾 |
| iCloud 云盘 / 文稿 / 下载 | iCloud Drive / Documents / Downloads | iCloud 雲碟 / 文件 / 下載項目 |

## Formatting and block types

| 中文 | 譯法 |
|---|---|
| 正文 / 一级标题… | 內文 / 標題 1… |
| 加粗 / 斜体 / 下划线 / 删除线 | 粗體 / 斜體 / 底線 / 刪除線 |
| 行内代码 / 代码块 | 行內程式碼 / 程式碼區塊 |
| 无序列表 / 有序列表 / 待办事项 / 任务列表 | 項目符號清單 / 編號清單 / 待辦清單 / 待辦清單 |
| 引用 / 分割线 | 引用 / 分隔線 |
| 链接 / 超链接 | 連結 / 網址 (as a URL field) |
| 图片 / 视频 / 音频 / 附件 | 圖片 / 影片 / 音訊 / 附件 |
| 描述 (image caption) | 圖說 |
| 裁剪 | 裁切 |
| 缩进 / 减少缩进 | 縮排 / 減少縮排 |
| 字体 / 字体大小 / 字号 | 字型 / 字體大小 / 字級 |
| 列表 (generic) | 清單 |
| 宫格 | 格狀 |
| 单元格 / 行 / 列 (table) | 儲存格 / 列 (row) / 欄 (column) |

## Database (資料庫)

| 中文 | English | 譯法 |
|---|---|---|
| 字段 / 字段/列 | field | 欄位 |
| 记录 | record | 記錄 (measure word 筆) |
| 视图 | view | 檢視 (表格檢視, 看板檢視, 行事曆檢視, 甘特圖檢視, 表單檢視) |
| 筛选 / 排序 / 分组 | filter / sort / group | 篩選 / 排序 / 分組 |
| 填色 | color rows | 填色 |
| 关联 / 双向关联 | link / two-way link | 關聯 / 雙向關聯 |
| 查找引用 / 引用 (lookup) | lookup | 查詢參照 / 參照 |
| 单选 / 多选 / 复选框 | single / multiple select, checkbox | 單選 / 多選 / 核取方塊 |
| 升序 / 降序 | ascending / descending | 遞增 / 遞減 |
| 行高 | row height | 列高 |
| 冻结 | freeze | 凍結 |
| 默认值 | default value | 預設值 |
| 货币 names | | 人民幣, 美元, 歐元, 英鎊, 港元, 澳元, 加拿大元, 韓元, 日圓… |

## Vim mode

| 中文 | English | 譯法 |
|---|---|---|
| Vim 编辑模式 | Vim mode | Vim 編輯模式 |
| 普通模式 / 插入模式 / 可视模式 | Normal / Insert / Visual | 一般模式 / 插入模式 / 視覺模式 |
| 整行可视 | Visual line | 整行視覺 |
| 文本对象 | text object | 文字物件 |
| 复制 (yank) | yank | 拷貝 |
| 光标 | caret / cursor | 游標 |
| 字符 / 词 | character / word | 字元 / 詞 |
| Flash 跳转 | Flash jump | Flash 跳轉 |

## Updates, sync, recurring sentence patterns

| 中文 | 譯法 |
|---|---|
| 检查更新 / 正在检查更新… / 已是最新版本 | 檢查更新 / 正在檢查更新… / Quiet 已是最新版本 |
| 重启以更新 | 重新啟動以更新 |
| 安装包 | 安裝套件 |
| 同步 | 同步 |
| …失败：{} | 無法…：{} or …失敗：{} (keep it short in toasts) |
| 请稍后重试 / 请重试 | 請稍後再試 / 請再試一次 |
| 找不到… | 找不到… |
| 暂不支持… | 暫不支援… |
| 是否…？ / 确认…？ | 確定要…嗎？ / 是否…？ |
| 撤销可以恢复。 | 還原即可取回。 |
| 原文件保持原样 | 原始檔案保持原樣 |

# Notion

> 初稿（2026-12-02）。结论：**目前没有任何 Notion 专门支持，不能宣称兼容。** 用户定：只做导出包导入，不接 API。

## 现状

| 方向 | 特性 | 状态 | 代码 | 测试 |
|---|---|---|---|---|
| 导入 | 「从其他应用导入」里的 Notion 入口 | 缺失（`import_sources.rs` 注释写明有意不列，原因见 `feat/import-from-apps` 的 9b13e83b） | `src/import_sources.rs:10` | — |
| 导入 | 把「Markdown & CSV」导出包当普通 Markdown 文件夹导入 | 能进来，但：标题带 32 位 ID 后缀（`页面 1a2b…`）；子页面在父页面旁边的同名文件夹里，不是子文档；页面间链接是带 ID 的相对路径（`%20` 编码），改名后不跟随；数据库是 `.csv`，不在白名单里，不显示 | `ImportKind::Folder` | — |
| 导入 | 单个数据库 CSV → 数据表 | 能用「从 CSV 新建数据库…」一个一个导入；字段类型全部是文本，关系/汇总/人员/页面链接变成文字，行对应的页面（正文）不关联 | `crates/core/src/table/csv.rs` `import` | `table::csv` 测试 |
| 导入 | HTML 导出包 | 缺失 | — | — |
| 导入 | Notion 官方 API | 缺失（与「少依赖、本地优先」冲突，需用户定） | — | — |
| 粘贴 | 从 Notion 复制粘贴 | 走通用 HTML 粘贴；图片会下载（0.1.13） | `paste::html_to_blocks` | 无 Notion 专门测试 |
| 导出 | 给 Notion 导入用的 Markdown | 通用 Markdown 导出，未针对 Notion 验证（标注、公式、表格、图片在 Notion 导入里的表现未测） | `markdown::export` | `exports_common_blocks` 等 |
| 导出 | 数据表 → CSV | 有 | `table/csv.rs` `export` | 同上 |
| 外观 | Notion 主题 | 有（与兼容无关） | `src/themes.rs`、`assets/themes/notion.css` | — |

## Notion 导出包要处理的点（导入器设计输入）

- 文件名：`标题 <32 位十六进制>.md`，文件夹同名不带 `.md`；`Untitled`；超长标题被截断；同名页面靠 ID 区分。
- 层级：`父 <id>.md` + `父 <id>/子 <id>.md` → Quiet 的文件夹即文档（`父/父.xml` 或 `X/X.md` 约定）。
- 链接：`[标题](父%20<id>/子%20<id>.md)` → 去掉 ID 后的相对路径；也有 `notion.so` 绝对链接。
- 数据库：`库 <id>.csv` + `库 <id>_all.csv` + 每行一个 `库 <id>/行 <id>.md`（行页面开头是 `属性: 值` 列表）→ 数据表 + 行笔记（数据表「笔记列」，DATA_TABLE_DIRECTION.md 3.5）。字段类型推断：日期、数字、复选、单选/多选、URL、关系（指向别的数据库行）。
- 块：callout（导出为 `<aside>` HTML）、toggle（`<details>`）、同步块、列（导出时丢列布局）、公式 `$$`、代码块语言、内嵌页面、书签、图片和附件（同名文件夹里）、页面图标和封面（Markdown 导出里丢，HTML 导出里有）。
- 包本身：zip 嵌 zip（大工作区分卷）、文件名编码（Windows 路径长度）。

## 反馈

（待归档）

## 格式跟踪

| 日期 | 变化 | 影响 |
|---|---|---|
| 2026-12-02 | 语料：在用户的 Notion 里建私有页面「Quiet compat test（虚构内容）」（Private 区顶层，内容全部虚构），导出 Markdown & CSV 和 HTML 两份，原样存在 `crates/core/tests/fixtures/compat/notion/`（见那里的 README）。Notion 的 Markdown 导出本身就会丢掉目录、同步块（变成普通段落）、分栏（拆成先后段落）和嵌入（只剩链接）；HTML 导出保留目录 | 导入器的基准 |

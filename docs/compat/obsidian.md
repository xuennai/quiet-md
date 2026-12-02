# Obsidian

> 初稿（2026-12-02）。依据：总控的只读代码审计（基于 caf4d00e）+ 兼容线探针（parse → 改 → write，未经 Store）。两者结论一致的已合并；标「探针」的行还没有固定成测试，不能对外引用。

## 结论

- **现在能如实说**：直接打开 Obsidian 库原地编辑；没改的文件不写，没改的块逐字节保留；wikilink、图片嵌入、标注、脚注、公式、front matter 保存后都还在；改名会更新 `[[…]]`。
- **还不能说**「Obsidian compatible」：改过的块里，若干常用写法会被转义或改写（下表「⚠ 改义」）；合并校验失败时整篇按标准形式重写；Quiet 粘贴的图片在 Obsidian 里看不到；属性、标签、笔记嵌入、Canvas、Bases 都不支持。

## 风险排序（修复顺序）

1. **改过的块丢语法**（会改写用户内容）。修法原则：认不出的语法原样保留，不转义、不改写。2026-12-02 已修：改过的块只保留读回必需的转义（`least_escaped`，以 Quiet 自己的读法为准，作者原有的转义保留）、行首块标记转义、未知代码块标签原样、`~x~` 在文件里是原文、裸网址不变。剩：嵌套标注、`1)`、Tab 缩进、`~~~`/`js` 写法、标注标题行、惰性续行。
2. **整篇回退**（`write_file_with`）：拼接结果读回不一致时整篇按标准形式重写。2026-12-02 已改：先试完整转义；标准形式本身也读不回时保留没动的行（随机 3000 个文件里，回退的 2 例都属于这种）。剩：标准形式能读回、拼接却读不回时仍整篇重写，随机测试里没出现，待改成逐块回退。
3. **粘贴图片进隐藏的 `.assets/`**，不跟随 `attachmentFolderPath`，Obsidian 不索引点开头文件夹（#513，产品决定）。
4. **新建默认 `.xml`**，Obsidian 看不到；`.quiet/`、`.assets/` 出现在 Git 和同步盘里（产品决定）。
5. 笔记 / PDF 嵌入不渲染、改名不更新；块 ID 链接不跳转。
6. 没有属性界面，不认 `aliases` / `tags`，没有标签索引。
7. `.canvas`、`.base` 被忽略；`==高亮==`、`%%注释%%` 显示成原文。

## 使用方式

| 方式 | 入口 | 说明 |
|---|---|---|
| 直接打开库 | 添加顶层文件夹（`top_folders.rs`） | 原地编辑 `.md`；库里新增 `.quiet/`，插图时新增 `.assets/`（#513 待定：是否改为跟随 `.obsidian/app.json` 的附件设置） |
| 复制导入 | 从其他应用导入 → Obsidian（`src/import_sources.rs`，`ImportKind::Folder`） | 复制进 Quiet 的库，原库不动 |

库里能看到的文件：`.md` / `.markdown` / `.mdown`、图片、PDF 等白名单类型（`shown::LIBRARY_FILES`）。`.canvas`、`.base` 不显示（缺失，见下）。

## 语法矩阵

列含义见 [README](README.md#记号)。「不碰时」= 文件里有这种语法、但用户只改了别的块。探针下全部为「不变」，表里不再重复，只列显示和「改这一块时」。

### 文件级

| 特性 | 状态 | 显示 | 改这一块时 | 代码 | 测试 |
|---|---|---|---|---|---|
| YAML front matter | 保留 | 不显示，不能编辑（属性面板由同步线做，见共享笔记 properties-api.md） | 不变（永远原样写回） | `markdown::front_matter`、`store.rs serialize_with_copies` | `front_matter_needs_a_closing_line`、`saving_keeps_untouched_lines` |
| front matter 里的 `created` / `updated` 等 | 只读 | 作为文档创建/修改时间 | — | `markdown::front_matter_times` | `front_matter_says_when_a_page_was_made_and_changed` |
| `tags:` / `aliases:` | 缺失 | 不参与标签、不参与 `[[别名]]` 解析 | — | — | — |
| CRLF、BOM | 往返 | — | 不变 | `preserve`、`serialize_with_copies` | `saving_keeps_untouched_lines`（CRLF） |
| 整篇回退 | 部分修复 | — | 拼接结果读不回时，先换严格空行、再换完整转义；只有标准形式本身读得回才整篇重写，否则保留没动的行 | `markdown::write_file_with` | `markdown::tests::untouched_lines_outlive_what_the_writer_cannot_say` |
| 末尾没有换行 | 等价改写 | — | 补一个 `\n` | `preserve` 末尾处理 | 探针 |
| 新建笔记的格式 | 缺失（默认 `.xml`，Obsidian 看不到；设置里可改默认为 Markdown） | — | — | `settings.rs:89-91` | — |
| Quiet 写进库的东西 | — | `.quiet/`（每设备元数据、`history/` 最多 200 MiB、`trash/`、`local/`）；第一次插图建 `.assets/`；删除进 `.quiet/trash/` 而不是 Obsidian 的 `.trash/`；改标题即改文件名 | — | workspaces.md:126 | 待补（Store 级） |
| 内嵌 base64 图片 | 等价改写 | 抽到 `.assets/b64-*` | 下次保存时那一块改写为文件引用 | `data_images::absorb` | — |
| `.obsidian/` | 不碰 | 扫描跳过 | — | `markdown::INTERNAL_FOLDERS`、扫描跳过点开头 | 待补（Store 级） |
| `.canvas` / `.base` | 缺失 | 不显示；`[[Board.canvas]]` 读成链接，`![[Tasks.base]]` 显示为原文 | 不变 | — | 探针 |

### 链接与嵌入

| 特性 | 状态 | 显示 | 改这一块时 | 代码 | 测试 |
|---|---|---|---|---|---|
| `[[Note]]` | 往返 | 链接，点击打开；解析规则同 Obsidian（最短路径、跨根） | 不变 | `markdown::wiki_parts`、`resolve_wiki` | `wiki_links_read_as_links_and_write_back`、`wiki_links_resolve_like_obsidian` |
| `[[Note\|别名]]` | 往返 | 显示别名 | 不变 | 同上 | 同上、`wiki_parts_split_page_heading_and_alias` |
| `[[Note#标题]]`、`[[#标题]]` | 往返 | 链接；跳到标题 | 不变 | `heading_anchors`、`find_heading` | `heading_anchors_and_links` |
| `[[Note#^块ID]]` | 往返（不跳转） | 链接，显示原文 `Note#^abc`，点击只打开笔记 | 不变 | `wiki_parts` | 探针 |
| `[[别名]]`（front matter `aliases`） | 缺失 | 解析不到 | — | `resolve_wiki` | — |
| 改名/移动后更新 `[[…]]` | 往返 | 改名时重写引用它的文件（类似 Obsidian「自动更新内部链接」，无开关）；**`![[Note]]` 嵌入不更新** | — | `store.rs:2579-2668`（#522）、`markdown::retarget_wiki` | `store::tests::moves_rewrite_wiki_links` |
| 表格里的 `[[N\|别名]]` | 往返 | 链接 | 不变 | `pipe_table` | 探针 |
| `[x](<My Note.md>)` | 往返 | 链接 | 等价改写为 `My%20Note.md` | `link_at` | 探针 |
| `![[pic.png]]`、`![[pic.png\|300]]` | 往返 | 图片（含宽度）；按 `attachmentFolderPath` 和隐藏目录都能找到 | 不变；**在 Quiet 里改图片宽度**：等价改写为 `![](路径)` 或 `<img width>` | `markdown::wiki_images` | `wiki_embeds_become_pictures_when_the_file_is_there`、`wiki_embeds_round_trip_in_place`、`wiki_embeds_reach_pictures_in_a_hidden_attachment_folder`、`obsidian_picture_queries_and_widths`、`store::tests::wiki_embeds_show_as_pictures_and_stay_written`、`transfer::tests::imported_vault_embeds_become_library_pictures` |
| 粘贴/插入图片的位置 | 缺失 | 进根目录 `.assets/`，Obsidian 里看不到（#513） | — | FORMAT.md:84 | — |
| `![[Note]]`、`![[Note#标题]]`、`![[Note#^id]]` 笔记嵌入 | 保留 | **显示为原文**，不展开 | 不变 | — | 探针 |
| `![[doc.pdf#page=3]]` | 保留 | 原文 | 不变 | — | 探针 |

### 块

| 特性 | 状态 | 显示 | 改这一块时 | 代码 | 测试 |
|---|---|---|---|---|---|
| 标注 `> [!note] 标题` | 往返 | 标注块，类型/图标/颜色，未知类型保留 | 改正文：不变；**改标题行：⚠ 改义**（标题被写成正文第一行 `**标题**`） | `paste::md_callout`、`markdown::callout_title` | `callouts_in_a_markdown_file_round_trip`；探针 |
| 折叠 `[!tip]-` / `[!tip]+` | 往返 | 折叠符号保留在 `md-type` | 同上 | 同上 | 同上 |
| 嵌套标注 `> > [!tip]` | 缺失 | 外层是标注，内层显示成 `> [!tip] …` 文字 | **⚠ 改义**：改外层任意一行，内层不再被转义，但内层两行之间被插入 `>` 空行而拆开（待修：嵌套标注建模） | `md_callout` | 探针 |
| 任务 `- [ ]` / `- [x]` | 往返 | 勾选框 | 不变；`[X]` 等价改写为 `[x]` | `paste::todo_prefix` | `random_edits_keep_files_readable` |
| 自定义任务状态 `[/]` `[-]` `[>]` `[?]` | 保留 | 普通列表项，文字带 `[/]` | 改这一项：不变；改同一列表的其他项：中间插空行，列表拆成两段（待修） | `todo_prefix`、`least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 列表嵌套（Tab 缩进，Obsidian 默认） | 往返 | — | 等价改写：改其中任一项，**整个列表**的 Tab 换成 4 个空格 | `Writer::block` 列表 | 探针 |
| `1)` 有序列表 | 往返 | — | **⚠ 改义**：改了的项写成 `1.`，和没改的 `2)` 在 CommonMark 里成了两个列表 | 同上 | 探针 |
| 引用 `>`（多段） | 往返 | — | 不变 | — | 探针 |
| 引用惰性续行 `> a⏎lazy` | 往返 | 两行在 Quiet 里都在引用内 | **⚠ 改义**：改后续行被移出引用 | `quote_line` | 探针 |
| 代码块（反引号、波浪线） | 往返 | 高亮 | 等价改写：`~~~js` → ```` ```javascript ````（待修：保留原写法） | `lang::from_token` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| **未知语言代码块**：`dataview`、`dataviewjs`、`query`、`tasks`、插件代码块 | 保留 | 纯文本代码块，标签原样 | 不变（文件里的围栏标签只认精确别名，认不出就原样留着） | `paste::md_blocks`（`lang::from_token`）、`Writer::block` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| mermaid | 往返 | 渲染图（pele-rs） | 不变 | `pre lang="mermaid"` | `mermaid_fences_round_trip` |
| 数学块 `$$…$$` | 往返 | 居中公式 | 改公式：待测；在公式段落后接着打字会变成行内 `$…$`（等价性待评估） | `paste::display_math` | `display_math_round_trips`、`display_math_export_keeps_surrounding_text` |
| 表格 | 往返 | 对齐保留，列宽存在 `.quiet` | 等价改写：分隔行对齐写法规范化 | `pipe_table`、`apply_table_widths` | `exports_tables`；探针 |
| 分隔线 `***` / `---` | 往返 | — | 不变 | `divider` | 探针 |
| Setext 标题 `Title⏎===` | 缺失 | **显示成段落 + `=====`** | 不变 | `md_blocks` | 探针 |
| `## 标题 ##` | 往返 | — | 等价改写：去掉尾部 `##` | — | 探针 |
| `####### 七级` | 缺失 | 读成 h7（Obsidian 里是普通段落） | ⚠ 改义：写成 `######` | — | 探针 |
| 缩进代码块（4 空格） | 缺失 | 显示成带前导空格的段落 | 不变 | — | 探针 |
| 脚注 `[^1]` + `[^1]: …` | 往返 | 引用是上标，定义是普通段落 | 不变 | `paste::footnote_ref` / `footnote_def` | `footnotes_are_written_back_as_they_are` |
| 行内脚注 `^[…]` | 保留 | 原文 | 不变 | `least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 注释块 `%%⏎…⏎%%` | 保留 | **显示为可见文字** | 不变 | — | 探针 |
| HTML 块 `<div>`、`<details>`、`<!-- -->` | 保留 | 每行显示成一个原文段落 | 不变 | `least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 块 ID 独占一行 `^list-id` | 保留 | 原文段落 | 不变 | — | 探针 |

### 行内

| 特性 | 状态 | 显示 | 改这一块时 | 代码 | 测试 |
|---|---|---|---|---|---|
| `**粗**` `*斜*` `~~删~~` `***粗斜***` | 往返 | — | 等价改写：`_斜_` → `*斜*`、`__粗__` → `**粗**`；列表符号 `*` `+` → `-` | `paste::md_inline`、`markdown::inline` | `exports_common_blocks` |
| `<u>下划线</u>` | 往返 | 下划线 | 不变 | 同上 | `underline_round_trips` |
| 行内公式 `$…$` | 往返 | 公式 | 不变 | `has_math` | `inline_equations_are_not_escaped` |
| 单波浪线 `~x~` | 保留 | 原文（文件里不再读成下划线；粘贴飞书 Markdown 时仍是下划线） | 不变 | `paste::FileRules` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 需转义的字符 `my_var`、`2*3` | 往返 | — | 不变；只有读回会变的才转义（`2*3*4` → `2*3\*4`） | `least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 高亮 `==…==` | 保留 | **原文，不高亮** | 不变 | — | 探针 |
| 标签 `#tag`、`#a/b` | 保留 | **原文，无标签功能** | 不变 | — | 探针 |
| 带下划线的标签 `#my_tag` | 保留 | 原文 | 不变 | `least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 块 ID `段落 ^abc123` | 保留 | 原文 | 不变 | — | 探针 |
| 行内注释 `%%…%%` | 保留 | 显示为可见文字 | 不变 | — | 探针 |
| Dataview 行内字段 `Key:: 值`、`` `= 表达式` `` | 保留 | 原文 / 行内代码 | 不变 | — | 探针 |
| 行内 HTML `<mark>` `<sup>` `<sub>` `<span style>` | 保留 | 原文标签 | 不变；作者自己写的 `\<b>` 转义也保留 | `least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 自动链接 `<https://…>` | 保留 | 原文 | 不变 | `least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 裸网址 `https://…`、`www.…` | 往返 | 链接 | 不变 | `paste::md_inline`、`markdown::inline` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 引用式链接 `[a][r]` | 保留 | 原文 | 不变 | `least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| 反斜杠转义 `\*`、行首 `1\.`、`\#` | 往返 | 显示去掉反斜杠 | 不变：行首像块标记的文字（`# ` `> ` `- ` `+ ` `1. ` `1) ` `---`）写出时转义，文件里原有的转义保留 | `markdown::hold_start`、`least_escaped` | `markdown::tests::words_that_open_like_a_block_stay_words` |
| 硬换行：行尾两空格 / `\` | 部分 | 两行读成两段（与 Obsidian 默认显示一致） | 行尾 `\`：不变；行尾两空格：被去掉（Obsidian 默认显示相同） | `least_escaped` | `markdown::tests::edited_blocks_keep_what_the_reader_takes_as_words` |
| `:smile:` | 保留 | 原文（Obsidian 本身也不渲染） | 不变 | — | 探针 |

## 「改这一块时」问题的根因

只改动过的块会用 Quiet 的标准写法重新生成（`Writer::block` → `inline` → `escape`）。Quiet 不建模的语法在解析时被当成普通文字，重新生成时其中的 `[` `<` `\` 被转义，或者行首标记没有被转义。修法分两层（见施工计划）：
1. **行内原文保留**：解析时记下每段普通文字的源码；写回时文字没变就原样输出源码，只有用户真正改过的文字段才转义。这一层一次堵住 HTML、`^[…]`、`[/]`、`[a][r]`、`<url>`、`\` 换行等所有「不认识就被转义」的情况。
2. **常用语法建模**：高亮、标签、嵌套标注、自定义任务状态、未知语言代码块、笔记嵌入、`%%` 注释、Setext 标题等逐个变成「往返」。

## 反馈

（2026-12-02 总控 Obsidian 审计已并入本页。待归档：GitHub issues、`Quiet Maintenance/` 里 X 上的反馈。已知相关：#463 Obsidian 单换行、#464 绝对路径图片、#469 Windows 分隔符、#471 @ 提及、#513 附件位置。）

## 格式跟踪

| 日期 | 变化 | 影响 |
|---|---|---|
| — | Obsidian Bases（`.base`，YAML 定义的数据库视图） | 不显示；`![[x.base]]` 原文保留。和数据表的关系待评估；#498「Import Obsidian bases」 |
| — | JSON Canvas（`.canvas`，开放格式） | 不显示。可评估映射到画板（Excalidraw）只读预览或导入 |

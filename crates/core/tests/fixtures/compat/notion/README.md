# Notion 导出样本

两个 zip 都是 Notion 网页版原样下载的导出包，没有改动、没有解压。页面里的人名、数据、文字全部是虚构的（韩梅梅、Li Lei、Lucy、Lily 等），没有真实个人信息。

- 导出日期：2026-12-02（Notion 网页版 app.notion.com）
- 源页面：私有页面 `Quiet compat test（虚构内容）`（工作区 Private 区顶层），导出时它的子页面和数据库一并带上

| 文件 | 导出选项 |
| --- | --- |
| `export-markdown-csv.zip` | 格式 Markdown & CSV；Database views = Current view；Page content = Everything；Include subpages 开；Create folders for subpages 开 |
| `export-html.zip` | 格式 HTML；Database views = Current view；Page content = Everything；Include subpages 开；Create folders for subpages 开；Export comments 关 |

zip 里的文件名是 UTF-8 但没设 UTF-8 标志位，`unzip -l` 会把中文显示成 `?`，按 UTF-8 解码即可。

## 页面内容

- 页面图标（emoji 🥉）、封面（Notion 图库 `woodcuts_16.jpg`，导出里只是外链）
- H1 / H2 / H3；段落里有粗体、斜体、删除线、下划线、行内代码、红色文字、黄色背景高亮、行内链接、行内公式、日期提及（@Today）、子页面提及
- 无序列表（嵌套三层）、有序列表、待办（一项勾选一项未勾）、折叠列表（内含一段文字）、折叠标题（H2，内含一段文字）
- 引用、callout（💡）、分隔线、目录块
- 代码块：Python 一个、Mermaid 一个
- 块级公式
- 简单表格（带表头行）
- 两栏布局，每栏一段文字
- 同步块：原件一个，另一处粘贴了一份同步副本
- 图片：上传的 64×64 纯色 PNG（`quiet-test.png`）
- 书签和嵌入各一个，都指向 https://example.com
- 子页面 `子页面 Subpage（韩梅梅的笔记）`，内含文字和孙页面 `孙页面 Sub-subpage`
- 行内数据库 `人物 People（主库）`，4 行，属性：Name（标题）、Text、Number、Select、Multi-select、Date、Person（全空）、Checkbox、URL、Relation（指向下面的城市库，单向）、Formula（`prop("Number") * 2`）；「韩梅梅 Han Meimei」一行的页面正文写了一句话
- 行内数据库 `城市 Cities（关联库）`，2 行，只有标题列，作为 Relation 的目标

## 没做到或导出里丢掉的

- 内容都建出来了，没有跳过的块类型。
- Markdown 导出里没有目录块，同步块和副本都成了普通段落，两栏拆成先后两段，嵌入只剩一个裸链接；这是 Notion 导出本身的行为。
- 块的排列顺序和上面列的不一样（多数块是逐个插在引用块后面的），不影响用作样本。

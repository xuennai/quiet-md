# Arabic (ar) glossary

Reference for translating Quiet's interface into Modern Standard Arabic (`src/l10n/ar.rs`). New strings should follow the terms and conventions below. Sources: the Arabic macOS system UI (menu names, Finder, Trash, Settings, edit commands), Arabic Microsoft Windows / Office (File Explorer, Word formatting terms), Apple Freeform (board), Excalidraw's Arabic translation (canvas tools), and the conventions of Notion / Obsidian / Lark where they have Arabic equivalents. Chinese is the source; English is a reference.

## Conventions

| Topic | Rule |
|---|---|
| Register | Modern Standard Arabic, neutral and concise. |
| Person / mood | Address the user in the masculine singular imperative for instructions (`اكتب`, `اختر`, `أدخل`, `اضغط`). Menu items, buttons and commands use the verbal noun (masdar): `فتح`, `حذف`, `إعادة تسمية`, `إدراج صف`. |
| Status messages | Past passive or `تم` + masdar for results (`تم النسخ`, `حُذف هذا التذكير`), `جارٍ` + masdar for progress (`جارٍ التنزيل…`), `تعذّر` + masdar for errors (`تعذّر حفظ المستند: {}`), `فشل` + masdar for short failure titles (`فشل التحديث`). |
| Questions | End with the Arabic question mark `؟` (`حذف نهائي؟`). |
| Punctuation | Arabic comma `،`, semicolon `؛`, question mark `؟`. The full stop is `.`. Quotation marks are guillemets `«…»` (for UI names and placeholders such as `«{}»`). Ellipsis is the single character `…`, as in the source. The colon is `:` with no space before it. |
| Numbers | Western digits (0–9), as everywhere else in the app. |
| Plurals | Use CLDR categories `zero/one/two/few/many/other` in `{n|…}` forms. `one` → `مستند واحد`, `two` → dual (`مستندان`, or `مستندين` after a preposition/verbal noun), `few` (3–10) → `# مستندات` (plural, genitive), `many` (11–99) → `# مستندًا` (singular, accusative tanwin), `other` (100+, 0) → `# مستند` (singular, genitive). `other` is mandatory. |
| Direction | The UI may lay out LTR. Don't add bidi control marks unless mixed text needs them to render correctly (e.g. `‏` RLM before a Latin token that starts a clause, `‎` LRM before `.quiet`). Arrows in "A → B" lists are written `←` because Arabic text is shaped RTL. |
| Kept as is | Placeholders `{}`, `{n}`, `#`, key glyphs `⌘ ⇧ ⌥ ⌃`, `Ctrl+Shift+J`, key names `Enter`, `Esc`, `Backspace`, `Space` in key hints, file names and commands (`quiet`, `.quiet`, `.gitignore`, `.assets`), format names (Markdown, DocxXML, CSV, YAML front matter, PDF, PNG, SVG, LaTeX, Mermaid), product names (iCloud Drive, Finder, Obsidian, SiYuan, Feishu, Notion, Craft). |
| Product name | **Quiet** (never Quiet.md). The CLI is lowercase `quiet`. Skill and CLI are kept in Latin script (`Skill`, `CLI`). |

## Core concepts

| 中文 | English | Arabic | Notes |
|---|---|---|---|
| 文档 | document | مستند (مستندات) | Also for 页面 when it means a document; 子页面 = صفحة فرعية. |
| 笔记 / 快速笔记 | note / quick note | ملاحظة / ملاحظة سريعة | Quick-note window: نافذة ملاحظة جديدة. Database note column: ملاحظة. |
| 文件夹 | folder | مجلد | 顶层文件夹 = مجلد رئيسي; 子文件夹 = مجلد فرعي. |
| 文档库 | library | المكتبة | Also the Settings tab name (not «المستندات»). |
| 我的文档 | My documents | مستنداتي | |
| 主页 | Home | الصفحة الرئيسية | |
| 数据库 (formerly 数据表 / 多维表格) | database | قاعدة بيانات (قواعد بيانات) | Every former "data table" string uses this. |
| 画板 | board | لوحة (لوحات) | As in Apple Freeform. |
| 画布 | canvas | مساحة الرسم | Kept distinct from «لوحة» (board). |
| 置顶 / 取消置顶 | pin / unpin | تثبيت / إلغاء التثبيت; section: المثبّتة | Never use تثبيت for "freeze" (see database). |
| 收藏 | favorites | المفضلة | |
| 回收站 | Trash | سلة المهملات | 移到回收站 = نقل إلى سلة المهملات; 清空回收站 = إفراغ سلة المهملات. |
| 快捷键 | keyboard shortcut | اختصار (اختصارات لوحة المفاتيح) | 全局快捷键 = الاختصار العام. |
| 侧栏 | sidebar | الشريط الجانبي | |
| 目录 / 文档大纲 | outline | المخطط التفصيلي | Toggle: إظهار / إخفاء المخطط التفصيلي. |
| 标题 (doc title) | title | العنوان | |
| 标题 (heading) | heading | عنوان; 一级标题 = عنوان 1 | |
| 块 | block | كتلة (كتل) | |
| 高亮块 | callout | كتلة تنبيه | |
| 分栏 | columns | أعمدة | |
| 子页面 | child page | صفحة فرعية | |
| 提及 | mention | إشارة | |
| 反向引用 | backlinks | الإشارات العكسية | 引用列表 = المراجع. |
| 日期提醒 | date reminder | تذكير بالتاريخ | |
| 模板 | template | قالب | |
| 主题 | theme | سمة | |
| 导入 / 导出 | import / export | استيراد / تصدير | |
| 版本历史 / 历史版本 | version history / version | سجل الإصدارات / إصدار | Not «نسخة» (that is a copy). |
| 副本 / 创建副本 | copy / duplicate | نسخة / إنشاء نسخة; 复制视图 = تكرار العرض | |
| 资源 | assets | الموارد | |
| Agent | agent | الوكيل | |

## Menus and editing

| 中文 | English | Arabic |
|---|---|---|
| 文件 / 编辑 / 显示 / 窗口 / 帮助 | File / Edit / View / Window / Help | ملف / تحرير / عرض / نافذة / مساعدة |
| 设置 | Settings | الإعدادات |
| 关于 Quiet / 退出 Quiet | About / Quit | حول Quiet / إنهاء Quiet |
| 撤销 / 重做 | Undo / Redo | تراجع / إعادة |
| 剪切 / 拷贝 / 粘贴 | Cut / Copy / Paste | قص / نسخ / لصق |
| 全选 | Select All | تحديد الكل |
| 粘贴为纯文本 | Paste as plain text | لصق كنص عادي |
| 拷贝为 Markdown | Copy as Markdown | نسخ بصيغة Markdown |
| 查找和替换 | Find and replace | بحث واستبدال |
| 新建 | New | جديد / إنشاء |
| 重命名 | Rename | إعادة تسمية |
| 删除 / 永久删除 | Delete / Delete permanently | حذف / حذف نهائي |
| 恢复 | Restore | استعادة |
| 访达 / 文件资源管理器 / 文件管理器 | Finder / File Explorer / file manager | Finder / مستكشف الملفات / مدير الملفات |
| 在访达中显示 | Show in Finder | إظهار في Finder |
| 显示 / 隐藏 | Show / Hide | إظهار / إخفاء (button "显示" alone = عرض) |
| 展开 / 收起 | Expand / Collapse | توسيع / طي |
| 剪贴板 | clipboard | الحافظة |
| 重试 | Retry | إعادة المحاولة |
| 放弃修改 | Discard changes | تجاهل التغييرات |

## Formatting and blocks

| 中文 | English | Arabic |
|---|---|---|
| 正文 | text / body | نص |
| 加粗 / 斜体 / 下划线 / 删除线 | Bold / Italic / Underline / Strikethrough | غامق / مائل / تسطير / يتوسطه خط |
| 代码 / 行内代码 / 代码块 | code / inline code / code block | شيفرة / شيفرة ضمن السطر / كتلة شيفرة |
| 链接 | link | رابط |
| 无序 / 有序列表 | bulleted / numbered list | قائمة نقطية / قائمة مرقّمة |
| 待办 / 任务 | to-do / task | قائمة مهام / مهمة |
| 引用 (block) | quote | اقتباس |
| 分割线 | divider | فاصل |
| 表格 / 行 / 列 / 单元格 | table / row / column / cell | جدول / صف / عمود / خلية |
| 公式 (math) / 公式 (database) | equation / formula | معادلة / صيغة |
| 图表 | diagram | مخطط |
| 描述 (caption) | caption | تسمية توضيحية |
| 裁剪 | crop | اقتصاص |
| 缩进 | indent | المسافة البادئة |
| 对齐 | align | محاذاة |
| 字体 / 字号 | font / size | خط / حجم الخط |
| 等宽 | monospace | ثابت العرض |
| 正则表达式 | regular expression | تعبير نمطي |

## Database

| 中文 | English | Arabic |
|---|---|---|
| 字段 / 记录 / 视图 | field / record / view | حقل / سجل / عرض |
| 筛选 / 排序 / 分组 | filter / sort / group | تصفية / ترتيب / تجميع |
| 升序 / 降序 | ascending / descending | تصاعدي / تنازلي |
| 冻结 / 取消冻结 | freeze / unfreeze | تجميد / إلغاء التجميد |
| 单选 / 多选 | single / multiple select | اختيار واحد / اختيار متعدد |
| 关联 / 查找引用 | link / lookup | ربط / بحث مرجعي |
| 表格视图 / 看板 / 日历 / 甘特 / 表单 | grid / kanban / calendar / Gantt / form | عرض الشبكة / كانبان / التقويم / جانت / نموذج |
| 附件 | attachment | مرفق |
| 已填写 / 未填写 | filled / empty | مُعبّأ / فارغ |

## Vim mode

| 中文 | English | Arabic |
|---|---|---|
| Vim 编辑模式 | Vim mode | وضع Vim |
| 普通 / 插入 / 可视模式 | Normal / Insert / Visual mode | الوضع العادي / وضع الإدراج / الوضع المرئي |
| 文本对象 | text object | كائنات نصية |
| 词 / 字符 / 整行 | word / character / whole line | كلمة / حرف / السطر كاملًا |
| Flash 跳转 | Flash jump | قفز Flash |
| 标签 (jump label) | label | تسمية |
| 输入法 | input method | مصدر الإدخال |

## Updates, sync and errors

| 中文 | English | Arabic |
|---|---|---|
| 检查更新 | Check for updates | البحث عن تحديثات |
| 下载 / 安装 / 重启以更新 | Download / Install / Restart to Update | تنزيل / تثبيت / إعادة التشغيل للتحديث |
| 同步 | sync | مزامنة |
| 真实文件夹 | real folders | مجلدات حقيقية |
| 单独打开的文件 | file opened on its own | ملف مفتوح بمفرده / وحده |
| 原位打开 | open in place | الفتح في مكانه |
| X 失败：{} | Could not X: {} | تعذّر + masdar: {} |
| X 失败 (title) | X failed | فشل + masdar |
| 找不到 X | X not found | لم يُعثر على X / X غير موجود |
| 撤销可以恢复。 | Undo brings it back. | يمكن استعادته بالتراجع. |

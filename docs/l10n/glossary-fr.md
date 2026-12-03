# French (fr) glossary

Reference for translating Quiet's interface into French (`src/l10n/fr.rs`). New strings follow this table. Sources, in order of priority: the French macOS system UI (menus *Fichier / Édition / Présentation / Fenêtre / Aide*, Finder, *Corbeille*, *Réglages*), then Notion, Obsidian and Lark in French, then Microsoft Word / Windows for Windows-only strings (*Explorateur de fichiers*). The board (Excalidraw-based) strings follow Excalidraw's French wording where it does not clash with the terms below.

## Conventions

| Topic | Rule |
|---|---|
| Person | **vous**: *Saisissez un titre*, *Réessayez*, *Appuyez sur Entrée*. Never *tu* (one exception: the sentence the user pastes to their AI agent, `按照 {} 安装…`, speaks to the agent: *Installe…*). Avoid gendered agreement with the user (*Voulez-vous continuer ?*, not *Êtes-vous sûr ?*). |
| Mood | Buttons, menu items and toggles: infinitive or noun (*Enregistrer*, *Placer dans la corbeille*, *Mode lecture*). Instructions and placeholders: imperative (*Saisissez…*, *Faites glisser…*). Tooltips that describe a click: *Cliquer pour …*. Setting descriptions: third person present (*Affiche le plan…*, *Lit seulement…*). |
| Capitalization | Sentence case: capital on the first word only (*Nouvelle fenêtre de note*, *Rechercher des mises à jour…*). Proper names keep theirs (Finder, Markdown, SiYuan). Vim mode names are capitalized: *Normal, Insertion, Visuel*. |
| Spacing before punctuation | **U+00A0 (no-break space)** before `: ; ? !` and `»`, and after `«` — everywhere, in one uniform width (U+202F is not used). Written as the literal character in `fr.rs`. No space before `…`, `,` `.`. |
| Quotation marks | « » with U+00A0 inside for names and quoted UI labels: *Retirer « {} » de la barre latérale ?*. Menu paths use › without quotes: *Réglages › Bibliothèque*. |
| Apostrophe | Typographic ’ (U+2019) only; never `'`. |
| Ellipsis | Single character … wherever the source has … or `...` in prose. |
| Failure messages | *Impossible de + infinitive* (*Impossible d’enregistrer : {}*). Short status titles use *Échec de la/du + noun* (*Échec de la restauration*). |
| Success toasts | Short past participle (*Déplacé*, *Restauré*, *Lien copié dans le presse-papiers*, *« {} » copié dans « {} »*). |
| Plurals | `{n|one:# …|other:# …}` (or `{|one:…|other:…}` for an unnamed `{}`) whenever a count changes the wording. French CLDR: `one` covers 0 and 1. |
| Numbers / units | Space before %: *{} %*. Thousands separator: space (*2 000 × 400*). Mo, Go. Countdown units: *jours / heures / minutes / secondes*. Relative time: *il y a {} min*, *il y a {} h*, *à l’instant*. |
| Dates | Day before month: `{d}/{mo}/{y}`, `{d}/{mo}`, `{vm}/{vy}`. Weekdays short *lun mar mer jeu ven sam dim*, full *lundi … dimanche* (lowercase). *événement* (traditional spelling). |
| Keys | *Entrée* (Enter/Return), *Échap* (Esc), *Retour arrière* (Backspace), *Espace*, *Tab*. Keep ⌘⇧⌥⌃ and *Ctrl+Shift+M* exactly as in the source (do not localize to *Maj*). |
| Product | **Quiet** (never Quiet.md). CLI `quiet` lowercase. Keep `.quiet`, `.gitignore`, `.assets`, `.excalidraw`, Markdown, DocxXML, CSV, YAML front matter, iCloud Drive, SiYuan, Obsidian, Feishu as is. Use *app* (Apple French) for "application". |
| Length | Menu items and buttons stay short; prefer *Activer / quitter le mode plein écran* over paraphrase. |

## macOS menus and system terms

| 中文 | English | Français |
|---|---|---|
| 关于 Quiet | About Quiet | À propos de Quiet |
| 设置 / 设置… | Settings | Réglages / Réglages… |
| 服务 / 隐藏 Quiet / 隐藏其他 / 全部显示 | Services / Hide / Hide Others / Show All | Services / Masquer Quiet / Masquer les autres / Tout afficher |
| 退出 Quiet | Quit Quiet | Quitter Quiet |
| 文件 / 编辑 / 显示 (menu) / 窗口 / 帮助 | File / Edit / View / Window / Help | Fichier / Édition / Présentation / Fenêtre / Aide |
| 撤销 / 重做 | Undo / Redo | Annuler / Rétablir |
| 剪切 / 拷贝·复制 / 粘贴 / 全选 | Cut / Copy / Paste / Select All | Couper / Copier / Coller / Tout sélectionner |
| 最小化 / 缩放 / 最大化 / 还原 | Minimize / Zoom / Maximize / Restore | Placer dans le Dock / Réduire/agrandir / Agrandir / Restaurer |
| 进入 / 退出全屏幕 | Enter / Exit Full Screen | Activer / quitter le mode plein écran |
| 放大 / 缩小 / 实际大小 | Zoom In / Out / Actual Size | Zoom avant / Zoom arrière / Taille réelle |
| 访达 / 文件资源管理器 / 文件管理器 | Finder / File Explorer / file manager | Finder / Explorateur de fichiers / gestionnaire de fichiers |
| 在访达中显示 | Show in Finder | Afficher dans le Finder |
| 剪贴板 | Clipboard | presse-papiers |
| 应用程序（文件夹） | Applications | Applications |
| 文稿 / 桌面 / 下载 | Documents / Desktop / Downloads | Documents / Bureau / Télécharger (see report: key shared with the verb) |
| 确定 / 取消 / 确认 | OK / Cancel / Confirm | OK / Annuler / Confirmer |
| 输入法 | Input method | source de saisie |

## Core concepts

| 中文 | English | Français | Note |
|---|---|---|---|
| 文档 | document | document (m.) | Never *note* or *page* for a document. |
| 笔记 | note | note (f.) | Quick-note window and database note column; *Note rapide*, *Nouvelle fenêtre de note*. |
| 快速笔记 / 随手记 | quick note | note rapide | |
| 文件夹 / 子文件夹 / 顶层文件夹 | folder | dossier / sous-dossier / dossier de premier niveau | |
| 文档库 | library | bibliothèque | Settings tab *Bibliothèque*. |
| 我的文档 | My documents | Mes documents | |
| 主页 | Home | Accueil | |
| 数据库（旧名 数据表） | database | base de données | Also for the key 数据表. |
| 多维表格 | Base | Base | Lark product name. |
| 画板 | board | tableau blanc | Never bare *tableau* (= table). |
| 画布 | canvas | canevas | |
| 表格 | table | tableau | |
| 置顶 / 取消置顶 | pin / unpin | épingler / désépingler; section *Épinglés* | |
| 收藏 | favorites | favoris | |
| 回收站 | Trash | Corbeille (as a title) / corbeille (in running text) | *Placer dans la corbeille*, *Vider la corbeille*. |
| 快捷键 | keyboard shortcut | raccourci clavier / raccourci | |
| 侧栏 | sidebar | barre latérale | |
| 目录 / 文档大纲 | outline | plan / Plan du document | Not *table des matières*. |
| 标题 | heading / title | titre | *Titre 1…9* for heading levels. |
| 正文 | body text | texte | |
| 块 | block | bloc | |
| 高亮块 | callout | encadré | |
| 分栏 | columns | colonnes | |
| 子页面 / 子文档 | child page | sous-page | |
| 提及 | mention | mention | |
| 日期提醒 | date reminder | rappel de date | |
| 倒计时 | countdown | compte à rebours | |
| 公式 | equation (LaTeX) / formula (database) | équation / formule | |
| 模板 | template | modèle | |
| 主题 | theme | thème | |
| 导入 / 导出 | import / export | importer / exporter; noun *import*, *exportation* | |
| 副本 / 创建副本 | copy / duplicate | copie / dupliquer | |
| 版本历史 / 命名版本 | version history | historique des versions / version nommée | |
| 反向引用 / 引用列表 | backlinks / references | rétroliens / références | |
| 资源（图片和附件） | assets | ressources | |
| 阅读模式 / 编辑模式 | reading / edit mode | mode lecture / mode édition | |
| 专注模式 / 打字机模式 / 段落聚焦 | Focus mode / Typewriter / Paragraph focus | mode concentration / mode machine à écrire / focus sur le paragraphe | |
| 原位打开 | open in place | ouvrir sur place / là où il est | |
| 单独打开的文件 | file opened on its own | fichier ouvert seul | |
| Obsidian 库 | vault | coffre | |
| 命令行工具 | command line tool | outil en ligne de commande | |
| Agent / Skill | agent / skill | agent / skill (m.) | |

## Editing and formatting

| 中文 | English | Français |
|---|---|---|
| 加粗·粗体 / 斜体 / 下划线 / 删除线 | Bold / Italic / Underline / Strikethrough | Gras / Italique / Souligné / Barré |
| 行内代码 / 代码块 | Inline code / Code block | Code en ligne / Bloc de code |
| 无序列表 / 有序列表 / 待办·任务列表 | Bulleted / Numbered / To-do list | Liste à puces / Liste numérotée / Liste de tâches |
| 引用 / 分割线 | Quote / Divider | Citation / Séparateur |
| 链接 / 编辑链接 / 移除链接 | Link | Lien / Modifier le lien / Supprimer le lien |
| 文字颜色 / 背景颜色 | Text / Background color | Couleur du texte / Couleur de fond |
| 缩进 / 增加·减少缩进 | Indent | Retrait / Augmenter·Diminuer le retrait |
| 自动换行 | Wrap lines | Renvoyer à la ligne |
| 清除格式 | Clear formatting | Effacer la mise en forme |
| 转换为 | Turn into | Convertir en |
| 查找 / 替换 / 全部替换 | Find / Replace / Replace all | Rechercher / Remplacer / Tout remplacer |
| 区分大小写 / 全词匹配 / 正则表达式 | Match case / Whole word / Regex | Respecter la casse / Mot entier / Expression régulière |
| 描述（图片、表格） | caption | légende |
| 裁剪 | crop | recadrer |
| 封面 / 图标 | cover / icon | couverture / icône |
| 粘贴为纯文本 | Paste as plain text | Coller en texte brut |
| 复制为 Markdown | Copy as Markdown | Copier en Markdown |
| 中英文之间自动加空格 | spacing between Chinese and English | espace entre chinois et latin |
| 斜杠菜单 | slash menu | menu barre oblique |

## Database

| 中文 | English | Français |
|---|---|---|
| 字段 / 记录 / 视图 / 选项 | field / record / view / option | champ / enregistrement / vue / option |
| 筛选 / 排序 / 分组 / 填色 | filter / sort / group / color | filtrer / trier / grouper / colorer |
| 表格视图 / 看板 / 日历 / 甘特 / 表单 | grid / kanban / calendar / Gantt / form | vue grille / kanban / calendrier / Gantt / formulaire |
| 单选 / 多选 / 复选框 | single / multiple select / checkbox | sélection unique / sélection multiple / case à cocher |
| 关联 / 双向关联 / 查找引用 | link / two-way link / lookup | lien / lien bidirectionnel / recherche |
| 人员 / 附件 / 评分 / 进度 / 货币 | person / attachment / rating / progress / currency | personne / pièce jointe / évaluation / progression / devise |
| 自动编号 / 创建于 / 最后更新于 | auto number / created / last modified | numérotation automatique / créé le / modifié le |
| 冻结 | freeze | figer |
| 统计 / 求和 / 平均值 / 计数 | summary / sum / average / count | synthèse / somme / moyenne / nombre |
| 符合以下 所有 / 任一 条件 | match all / any | respecter toutes les / l’une des conditions suivantes |
| 等于 / 包含 / 为空 | is / contains / is empty | est / contient / est vide |

## Board (whiteboard)

| 中文 | English | Français |
|---|---|---|
| 选择 / 套索选择 / 抓手 | Selection / Lasso / Hand | Sélection / Sélection au lasso / Main |
| 矩形 / 菱形 / 椭圆 / 箭头 / 线条 | shapes | Rectangle / Losange / Ellipse / Flèche / Ligne |
| 自由书写 / 橡皮 / 便签 / 画框 | Draw / Eraser / Sticky note / Frame | Dessin libre / Gomme / Pense-bête / Cadre |
| 描边 / 填充 / 透明度 | stroke / fill / opacity | trait / remplissage / opacité |
| 置于顶层·底层 / 上移·下移一层 | bring to front / back | Mettre au premier plan·à l’arrière-plan / Avancer·Reculer |
| 编组 / 解除编组 / 锁定 | group / ungroup / lock | Grouper / Dégrouper / Verrouiller |
| 手写（字体） | hand-drawn | à main levée; *police manuscrite* for the CJK handwriting font |
| 流程图 | flowchart | diagramme de flux |

## Vim

| 中文 | English | Français |
|---|---|---|
| Vim 编辑模式 | Vim mode | Mode Vim |
| 普通 / 插入 / 可视 模式 | Normal / Insert / Visual | mode Normal / Insertion / Visuel |
| 整行可视 | Visual line | Visuel ligne |
| 光标 | caret | curseur |
| 删除 / 修改 / 复制 (yank) / 粘贴 | d / c / y / p | Supprimer / Modifier / Copier / Coller |
| 文本对象 / 内部 / 连同边界 | text object / inner / around | objet textuel / Intérieur / Autour |
| Flash 跳转 / 标签 | Flash jump / label | Saut Flash / étiquette |
| 词 / 词首 / 词尾 | word | mot / début du mot / fin du mot |

## Updates, sync, import / export

| 中文 | English | Français |
|---|---|---|
| 检查更新… / 自动检查更新 | Check for Updates… | Rechercher des mises à jour… / Rechercher les mises à jour automatiquement |
| 已是最新版本 | up to date | Quiet est à jour |
| 重启以更新 | Restart to Update | Redémarrer pour mettre à jour |
| 下载更新 / 新版本 | download | Télécharger / nouvelle version |
| 同步 | sync | synchronisation / synchroniser |
| 导入中断 / 导入失败 | import stopped / failed | L’importation s’est arrêtée / Impossible d’importer |
| 原文件保持原样 | originals untouched | les originaux restent tels quels |
| 改为真实文件夹 | move to real folders | convertir en vrais dossiers |

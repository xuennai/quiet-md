# Spanish (es) glossary

Reference for translating Quiet's interface into Spanish (`src/l10n/es.rs`). Add new entries the way this table does. Sources, in order of priority: the Spanish macOS system UI (menus, Finder, Trash, Settings), then Notion, Obsidian and Lark in Spanish, and Microsoft Word / Windows for Windows-only strings (e.g. *Explorador de archivos*). The variety is neutral Spanish that leans on Apple's es-ES wording (*Ajustes*, *ordenador*, *vídeo*, *Cuenta atrás*).

## Conventions

| Topic | Rule |
|---|---|
| Person | **tú**, never *usted*: *Escribe un título*, *Inténtalo de nuevo*, *Pulsa Intro*. No *Seleccione*, *Haga clic*. |
| Mood | Buttons and menu items take the infinitive (*Guardar*, *Mover a la papelera*). Hints and instructions speak to the user in the imperative (*Haz clic para expandir*, *Arrastra para recolocar la imagen*). |
| Capitalization | Sentence case: only the first word and proper names are capitalized (*Nueva ventana de nota*, *Buscar actualizaciones…*). The app's mode and feature names are capitalized when quoted mid-sentence (*Modo de lectura*, *Orden manual*). |
| Questions / exclamations | Always use the opening marks ¿ ¡. In a plural form, every form carries its own marks: `{|one:¿Eliminar el elemento seleccionado?|other:¿Eliminar los # elementos seleccionados?}`. |
| Quotation marks | Use angle quotes « » for names and quoted UI text (*¿Quitar «{}» de la barra lateral?*). Don't use “ ”. Menu paths need no quotes: *Ajustes › Biblioteca*. |
| Ellipsis | The single character … where the source has one. Keep ASCII `...` only where the source string has it. |
| Failure messages | *No se pudo + infinitive* (*No se pudo guardar: {}*, *No se pudo abrir el documento*). Avoid *Error al …* and *… falló*. |
| Success toasts | A short past participle (*Movido*, *Eliminado*, *Restaurado*, *Enlace copiado al portapapeles*), or *Se + preterite* when there is an argument (*Se eliminó {}*, *Se copió «{}» en «{}»*). |
| Plurals | Write `{n|one:# …|other:# …}` (or `{|one:…|other:…}` for an unnamed `{}`) wherever a count changes the wording. Spanish uses only the `one` and `other` categories. |
| Keys | *Intro* (Enter/Return), *Retroceso* (Backspace), *Esc*, *Espacio*, *Tab*. Keep ⌘⇧⌥⌃ and Ctrl+Shift+M exactly as in the source. |
| Units | Countdown labels: *días / horas / min / seg*. Relative time: *hace {} min*, *hace {} h*. |
| Dates | Day before month: `{d}/{mo}/{y}`, `{d}/{mo}`, `{vm}/{vy}`. Weekdays: *lun mar mié jue vie sáb dom* (short) and *lunes … domingo* (full). |
| Product | **Quiet** (never Quiet.md). The CLI is `quiet` (lowercase). Keep `.quiet`, `.gitignore`, `.assets`, Markdown, DocxXML, CSV, YAML front matter, iCloud Drive, SiYuan and Obsidian as they are. |
| Length | Menu items and buttons stay short. Prefer *Activar / salir de pantalla completa* over longer paraphrases. |

## macOS menus and system terms

| 中文 | English | Español |
|---|---|---|
| 关于 Quiet | About Quiet | Acerca de Quiet |
| 设置… | Settings… | Ajustes… |
| 服务 / 隐藏 Quiet / 隐藏其他 / 全部显示 | Services / Hide / Hide Others / Show All | Servicios / Ocultar Quiet / Ocultar otros / Mostrar todo |
| 退出 Quiet | Quit Quiet | Salir de Quiet |
| 文件 / 编辑 / 显示 (menu) / 窗口 / 帮助 | File / Edit / View / Window / Help | Archivo / Edición / Visualización / Ventana / Ayuda |
| 撤销 / 重做 | Undo / Redo | Deshacer / Rehacer |
| 剪切 / 拷贝(复制) / 粘贴 | Cut / Copy / Paste | Cortar / Copiar / Pegar |
| 全选 | Select All | Seleccionar todo |
| 最小化 / 缩放 | Minimize / Zoom | Minimizar / Zoom |
| 进入 / 退出全屏幕 | Enter / Exit Full Screen | Activar / salir de pantalla completa |
| 放大 / 缩小 / 实际大小 | Zoom In / Out / Actual Size | Ampliar / Reducir / Tamaño real |
| 访达 | Finder | el Finder (*Mostrar en el Finder*) |
| 文件资源管理器 (Windows) | File Explorer | Explorador de archivos |
| 文件管理器 (Linux) | File manager | gestor de archivos |
| 应用程序 (folder) | Applications | Aplicaciones |
| 文稿 / 桌面 | Documents / Desktop | Documentos / Escritorio |
| 回收站 | Trash | papelera (*Papelera* only as a standalone label) |
| 剪贴板 | Clipboard | portapapeles |
| 电脑 | computer | ordenador |
| 应用 | app | app |

## Core concepts

| 中文 | English | Español | Notes |
|---|---|---|---|
| 文档 | document | documento | 页面 → *página*; 子页面 / 子文档 → *subpágina* |
| 笔记 | note (Quick Note window) | nota | *Nota rápida*, *Nueva ventana de nota* |
| 文件夹 / 顶层文件夹 | folder / top-level folder | carpeta / carpeta de primer nivel (*carpeta principal* in the sidebar) | |
| 文档库 | library | biblioteca | The Settings tab is *Biblioteca* too |
| Obsidian 库 | vault | bóveda | |
| 主页 | Home | Inicio | No string uses it yet; use this when one appears |
| 我的文档 | My documents | Mis documentos | |
| 数据库 (and the old 数据表) | database | base de datos | Never *tabla de datos* |
| 多维表格 | Base | Base | |
| 画板 | board / whiteboard | pizarra | |
| 置顶 / 取消置顶 | pin / unpin | fijar / dejar de fijar; *Fijados* (section) | |
| 收藏 | favorites | favoritos | |
| 快捷键 | shortcut | atajo (de teclado) | 全局快捷键 → *atajo global*; 组合键 → *combinación* |
| 侧栏 | sidebar | barra lateral | |
| 目录 / 文档大纲 | outline / table of contents | esquema | |
| 标题 (heading) | heading | título | *Título 1…9*; a table's header row → *fila de encabezado* |
| 标题 (document title) | title | título | |
| 正文 | body text | texto / cuerpo | |
| 块 / 内容块 | block | bloque / bloques de contenido | |
| 高亮块 | callout | destacado | |
| 分栏 | columns | columnas | |
| 引用 (block) | quote | cita | |
| 引用列表 / 反向引用 | references / backlinks | referencias / retroenlaces | |
| 提及 | mention | mención | |
| 日期提醒 | date reminder | recordatorio de fecha | |
| 倒计时 | countdown | cuenta atrás | |
| 公式 | equation (editor) / formula (database) | ecuación / fórmula | |
| 模板 | template | plantilla | |
| 导入 / 导出 | import / export | importar / exportar | *Importar en «{}»*, *Exportar como CSV* |
| 副本 / 创建副本 | copy / duplicate | copia / duplicar | |
| 版本历史 / 历史版本 | version history | historial de versiones / versión anterior | |
| 资源 (assets) | assets | recursos | 移出 → *retirar* |
| 开始指南 | Getting started guide | Primeros pasos / guía | |
| 斜杠菜单 | slash menu | menú de barra diagonal | |
| 专注模式 / 打字机模式 / 段落聚焦 | Focus / Typewriter mode / Paragraph focus | Modo concentración / Modo máquina de escribir / Enfoque de párrafo | |
| 阅读模式 / 编辑模式 | reading / edit mode | Modo de lectura / Modo de edición | |
| 网页搜索 | Web search | Búsqueda web | |
| 页宽 | page width | ancho de página | |
| 封面 / 图标 | cover / icon | portada / icono | |
| 图片描述 | caption | pie de foto | 表格标题 → *título de la tabla* |
| 视频 | video | vídeo | |
| Agent / Skill / 命令行工具 | agent / skill / CLI | agente / skill / herramienta de línea de comandos | |

## Editing and formatting

| 中文 | English | Español |
|---|---|---|
| 加粗 / 斜体 / 下划线 / 删除线 | Bold / Italic / Underline / Strikethrough | Negrita / Cursiva / Subrayado / Tachado |
| 行内代码 / 代码块 | inline code / code block | código en línea / bloque de código |
| 链接 / 超链接 | link | enlace |
| 无序列表 / 有序列表 / 待办 | bulleted / numbered / to-do list | lista con viñetas / lista numerada / lista de tareas |
| 分割线 | divider | separador |
| 缩进 / 增加缩进 / 减少缩进 | indent | sangría / aumentar sangría / reducir sangría |
| 对齐 | align | alinear (*Alinear a la izquierda*, *Centrar*, *Alinear arriba/abajo*) |
| 文字颜色 / 背景颜色 | text / background color | color del texto / color de fondo |
| 清除格式 | clear formatting | borrar formato |
| 转换为 | turn into | convertir en |
| 查找和替换 / 正则表达式 / 区分大小写 / 全词匹配 | find & replace / regex / match case / whole word | buscar y reemplazar / expresión regular / coincidir mayúsculas y minúsculas / solo palabras completas |
| 自动换行 | wrap lines | ajustar líneas |
| 粘贴为纯文本 | paste as plain text | pegar como texto sin formato |
| 合并 / 拆分单元格 | merge / split cells | combinar / dividir celdas |
| 展开 / 收起 | expand / collapse | expandir / contraer (sidebar and panels: *mostrar / ocultar*) |
| 删除 / 移除 | delete / remove | eliminar / quitar |
| 彻底删除 | delete permanently | eliminar definitivamente |
| 恢复 | restore | restaurar |
| 重命名 | rename | renombrar (*cambiar el nombre* in sentences) |
| 恢复默认 | reset | restablecer |

## Database

| 中文 | English | Español |
|---|---|---|
| 字段 / 记录 / 视图 / 选项 | field / record / view / option | campo / registro / vista / opción |
| 表格视图 / 看板 / 日历 / 甘特 / 表单 | grid / kanban / calendar / Gantt / form view | vista de tabla / kanban / calendario / Gantt / formulario |
| 筛选 / 排序 / 分组 / 填色 | filter / sort / group / color | filtrar / ordenar / agrupar / colorear |
| 升序 / 降序 | ascending / descending | ascendente / descendente |
| 单选 / 多选 / 复选框 | single / multiple select / checkbox | selección única / selección múltiple / casilla |
| 关联 / 双向关联 / 查找引用 | link / two-way link / lookup | vínculo / vínculo bidireccional / búsqueda |
| 人员 / 成员 | person / member | persona / miembro |
| 冻结 | freeze | inmovilizar |
| 行高: 低 / 中等 / 高 / 超高 | Short / Medium / Tall / Extra tall | Baja / Media / Alta / Muy alta |
| 统计: 计数 / 求和 / 平均值 / 最大值 / 最小值 | Count / Sum / Average / Max / Min | Recuento / Suma / Promedio / Máximo / Mínimo |
| 已填写 / 未填写 | filled / empty | rellenos / vacíos |
| 符合以下 所有 / 任一 条件 | match all / any | Cumplir todas las / alguna de las siguientes condiciones |

## Board (whiteboard)

| 中文 | English | Español |
|---|---|---|
| 画布 | canvas | lienzo |
| 画框 | frame | marco |
| 编组 / 解除编组 | group / ungroup | agrupar / desagrupar |
| 描边 / 填充 | stroke / fill | trazo / relleno |
| 置于顶层 / 上移一层 / 下移一层 / 置于底层 | bring to front / forward / backward / send to back | traer al frente / traer adelante / enviar atrás / enviar al fondo |
| 吸附 / 箭头绑定 | snap / arrow binding | ajustar a / vinculación de flechas |
| 边角: 尖锐 / 圆润 | edges: sharp / round | esquinas: anguloso / redondeado |
| 线条风格: 朴素 / 艺术 / 漫画家 | sloppiness | estilo de línea: sencillo / artístico / caricaturesco |
| 色调明暗 | shades | tonos |

## Vim

| 中文 | English | Español |
|---|---|---|
| Vim 编辑模式 | Vim mode | Modo Vim |
| 普通 / 插入 / 可视 模式 | Normal / Insert / Visual | modo Normal / Inserción / Visual |
| 整行可视 | Visual line | Visual de línea |
| 文本对象 / 内部 / 连同边界 | text object / inner / around | objetos de texto / interior / alrededor |
| 删除 / 修改 / 复制(yank) | delete / change / yank | eliminar / cambiar / copiar |
| Flash 跳转 | Flash jump | salto Flash |
| 光标 | caret | cursor |
| 输入法 | input method | método de entrada |

## Updates, sync, settings

| 中文 | English | Español |
|---|---|---|
| 检查更新 | check for updates | buscar actualizaciones |
| 下载 / 安装 / 重启以更新 | download / install / restart to update | descargar / instalar / reiniciar para actualizar |
| 已是最新版本 | up to date | Quiet está actualizado |
| 同步 | sync | sincronizar / sincronización |
| 通用 / 外观 / 界面 | General / Appearance / Interface | General / Apariencia / Interfaz |
| 跟随系统 / 浅色 / 深色 | System / Light / Dark | Sistema / Claro / Oscuro |
| 字体 / 字号 | font / size | fuente / tamaño |
| 原位打开 | open in place | abrir donde está / en su sitio |
| 原文件保持原样 | originals untouched | los originales siguen como estaban |

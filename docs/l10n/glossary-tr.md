# Turkish (tr) glossary

Reference for translating Quiet's interface into Turkish (`src/l10n/tr.rs`). Add new entries the way this table does. Sources, in order of priority: the Turkish macOS system UI (menu bar, Finder, Çöp Sepeti, Ayarlar), then Notion / Obsidian / Excalidraw in Turkish, and Microsoft Word / Windows for Windows-only strings (e.g. *Dosya Gezgini*, *Ekranı Kapla*). Chinese is the source text; English is a reference.

## Conventions

| Topic | Rule |
|---|---|
| Person | **siz**, formal: *Başlık girin*, *Tekrar deneyin*, *Enter'a basın*. Never *sen* forms (*gir*, *dene*). Exception: the sentence the user pastes to their AI agent may use the bare imperative (*… kur.*). |
| Mood | Menu items and buttons use the bare verb stem (*Kaydet*, *Çöp Sepeti'ne Taşı*, *Sabitle*). Hints and instructions use the *-(y)In* imperative (*Genişletmek için tıklayın*). Settings descriptions use the 3rd person present (*Kenar çubuğunun üstünde kalır*). |
| Questions | Confirmation titles use the passive *-sın mı?* (*Çöp Sepeti boşaltılsın mı?*, *“{}” silinsin mi?*). |
| Failure messages | *-(y)AmAdI* (*Kaydedilemedi: {}*, *Belge açılamadı*, *Kurulamadı*, *Geri yüklenemedi*). Avoid *… başarısız* / *Hata: …*. |
| Success toasts | Short passive past (*Taşındı*, *Silindi*, *Kopyalandı*, *Sabitlendi*). |
| Capitalization | Menu bar items, window titles and dialog buttons that are Title Case in English are Title Case (*Yeni Not Penceresi*, *Pencereyi Önde Tut*, *Gerçek Boyut*). Everything else sentence case. Turkish casing: *i → İ*, *ı → I*. |
| Quotation marks | Curly double quotes “ ” around names and quoted UI text (*“{}” kenar çubuğundan kaldırılsın mı?*). No « » and no 「」. Menu paths take no quotes: *Ayarlar › Kitaplık*. A suffix after a closing quote attaches without an apostrophe (*“Elle sıralama”yı*). |
| Apostrophe | Straight ASCII `'` before suffixes on proper names and product names, following vowel harmony: *Quiet'i, Quiet'te, Quiet'ten, Quiet'in*, *Finder'da*, *Dosya Gezgini'nde*, *iCloud'dan*, *SiYuan'dan*, *Çöp Sepeti'ne / 'ni / 'nde / 'nden*, *Belgelerim'de*, *Ayarlar'dan*. Don't use ’. |
| Ellipsis | The single character … where the source has one; ASCII `...` only where the source has it. |
| Plurals | Turkish nouns stay singular after a number (*3 belge*, *5 dakika*). `{n}` / `{}` alone is enough; a `{n|one:…|other:…}` form is only needed when the wording really changes (*Seçili öğe* vs *Seçili # öğe*). |
| Keys | *Enter*, *Esc*, *Boşluk* (Space), *Geri Sil* (Backspace), *Tab*. Keep ⌘⇧⌥⌃ and Ctrl+Shift+M exactly as in the source. |
| Numbers / dates | Percent sign before the number: *%{}*. Dates day-first with dots: `{d}.{mo}.{y}`, `{d}.{mo}`, `{vm}.{vy}`. Thousands separator `.` (*2.000 × 400*). Weekdays short *Pzt Sal Çar Per Cum Cmt Paz*, full *Pazartesi … Pazar*. Relative: *{} dk önce*, *{} sa önce*, *az önce*, *Evvelsi gün*. |
| Product | **Quiet** (never Quiet.md). The CLI is `quiet` (lowercase). Keep `.quiet`, `.gitignore`, `.assets`, Markdown, DocxXML, CSV, YAML front matter, iCloud Drive, SiYuan, Obsidian, Feishu, Base, Skill, PATH as they are. |
| Length | Menu items and buttons stay short; drop *lütfen*. |

## macOS menus and system terms

| 中文 | English | Türkçe |
|---|---|---|
| 关于 Quiet | About Quiet | Quiet Hakkında |
| 检查更新… | Check for Updates… | Güncellemeleri Denetle… |
| 设置… / 设置 | Settings… | Ayarlar… / Ayarlar |
| 服务 / 隐藏 Quiet / 隐藏其他 / 全部显示 | Services / Hide / Hide Others / Show All | Servisler / Quiet'i Gizle / Diğerlerini Gizle / Tümünü Göster |
| 退出 Quiet | Quit Quiet | Quiet'ten Çık |
| 文件 / 编辑 / 显示 (menu) / 窗口 / 帮助 / 前往 | File / Edit / View / Window / Help / Go | Dosya / Düzen / Görüntü / Pencere / Yardım / Git |
| 撤销 / 重做 | Undo / Redo | Geri Al / Yinele |
| 剪切 / 拷贝 · 复制 / 粘贴 | Cut / Copy / Paste | Kes / Kopyala / Yapıştır |
| 粘贴为纯文本 | Paste as plain text | Düz metin olarak yapıştır |
| 全选 | Select All | Tümünü Seç |
| 最小化 / 缩放 / 最大化 (Windows) | Minimize / Zoom / Maximize | Simge Durumuna Küçült / Büyüt/Küçült / Ekranı kapla |
| 进入 / 退出全屏幕 | Enter / Exit Full Screen | Tam Ekrana Geç / Çık |
| 放大 / 缩小 / 实际大小 | Zoom In / Out / Actual Size | Yakınlaştır / Uzaklaştır / Gerçek Boyut |
| 访达 | Finder | Finder (*Finder'da Göster*) |
| 文件资源管理器 (Windows) | File Explorer | Dosya Gezgini (*Dosya Gezgini'nde Göster*) |
| 文件管理器 (Linux) | file manager | dosya yöneticisi |
| 应用程序 文件夹 | Applications folder | Uygulamalar klasörü |
| 文稿 / 桌面 / 下载 | Documents / Desktop / Downloads | Belgeler / Masaüstü / İndirilenler |
| 剪贴板 | clipboard | pano (*panoya kopyala*) — never use *pano* for boards |
| 输入法 | input method | giriş kaynağı |
| 触控板 | trackpad | izleme dörtgeni |
| 小应用 | Widgets | Widget'lar |

## Core concepts

| 中文 | English | Türkçe | Notes |
|---|---|---|---|
| 文档 | document / page | belge | Use *belge* even where English says "page". |
| 子文档 / 子页面 | child page | alt sayfa | *Yeni Alt Sayfa*, *Alt Sayfa Listesi* |
| 笔记 | note | not | Quick-note window and notes in a folder. |
| 快速笔记 / 随手记 | quick note | hızlı not | *Yeni Not Penceresi* |
| 文件夹 | folder | klasör | *Adsız Klasör*, *üst düzey klasör* (top-level) |
| 文档库 | library | kitaplık | *Ayarlar › Kitaplık* |
| 我的文档 | My documents | Belgelerim | |
| 主页 | Home | Ana sayfa | |
| 数据库 (旧名 数据表) | database | veritabanı | Includes the key 数据表 → *veritabanları*. |
| 画板 | board / whiteboard | çizim tahtası | *Yeni çizim tahtası*, *Adsız çizim tahtası* |
| 画布 | canvas | tuval | |
| 置顶 / 取消置顶 | pin / unpin | sabitle / sabitlemeyi kaldır | List: *Sabitlenenler* |
| 收藏 | Favorites | Favoriler | |
| 回收站 | Trash | Çöp Sepeti | *Çöp Sepeti'ne Taşı*, *Çöp Sepeti'ni Boşalt* |
| 移到回收站 / 彻底删除 | Move to Trash / Delete permanently | Çöp Sepeti'ne Taşı / Kalıcı Olarak Sil | |
| 恢复 | Restore | Geri Yükle | |
| 快捷键 | shortcut | kısayol | *Klavye Kısayolları*; global → *genel kısayol* |
| 侧栏 | sidebar | kenar çubuğu | |
| 目录 / 文档大纲 | outline / table of contents | İçindekiler | |
| 面包屑 | breadcrumb | içerik yolu | |
| 标题 | heading / title | başlık | *Başlık 1–9* |
| 正文 | body text | metin | |
| 块 | block | blok | *Kod Bloğu* |
| 高亮块 | callout | Belirtme Kutusu | |
| 分栏 | columns | sütunlar | |
| 引用 (block) | quote | alıntı | |
| 反向引用 / 引用列表 | backlinks / references | geri bağlantılar / referanslar | |
| 块引用 (SiYuan import) | block reference | blok başvurusu | |
| 提及 | mention | bahsetme | |
| 日期提醒 / 提醒 | date reminder / reminder | tarih hatırlatıcısı / hatırlatıcı | |
| 倒计时 | countdown | geri sayım | |
| 公式 | equation | denklem | Database formula field: *formül* |
| 封面 / 图标 | cover / icon | kapak / simge | |
| 模板 | template | şablon | |
| 主题 | theme | tema | |
| 导入 / 导出 | import / export | içe aktar / dışa aktar | |
| 版本历史 | version history | sürüm geçmişi | |
| 同步 | sync | eşitleme | |
| 更新 | update | güncelleme / güncelle | *Güncellemek için yeniden başlat* |
| 副本 / 创建副本 | copy / duplicate | kopya / çoğalt | *{} kopyası* |
| 手动排序 | manual order | elle sıralama | |
| 资源 (asset) | asset | kaynak | *Kullanılmayan kaynaklar* |
| Agent | agent | ajan | Settings section *Ajan* |
| Obsidian 库 | vault | kasa | |
| 专注模式 / 打字机模式 / 段落聚焦 | Focus / Typewriter / Paragraph focus | Odak modu / Daktilo modu / Paragraf odağı | |
| 阅读模式 / 编辑模式 | reading / editing mode | Okuma modu / Düzenleme modu | |

## Editing and formatting

| 中文 | English | Türkçe |
|---|---|---|
| 加粗 · 粗体 / 斜体 / 下划线 / 删除线 | Bold / Italic / Underline / Strikethrough | Kalın / İtalik / Altı Çizili / Üstü Çizili |
| 行内代码 / 代码块 | inline code / code block | satır içi kod / kod bloğu |
| 无序 / 有序 / 任务列表 · 待办事项 | bulleted / numbered / to-do list | Madde İşaretli / Numaralı / Yapılacaklar Listesi |
| 分割线 · 分隔线 | divider | ayırıcı |
| 链接 / 超链接 | link / URL | bağlantı / URL |
| 图片 / 描述 (caption) | image / caption | görsel / alt yazı |
| 文字颜色 / 背景颜色 | text / background color | metin rengi / arka plan rengi |
| 缩进 / 增加 / 减少缩进 | indent / increase / decrease | girinti / girintiyi artır / azalt |
| 自动换行 | wrap lines | satırları kaydır |
| 查找 / 替换 / 正则表达式 | find / replace / regular expression | bul / değiştir / düzenli ifade |
| 区分大小写 / 全词匹配 | match case / whole word | büyük/küçük harf duyarlı / tam sözcük |
| 字 / 字符 | word / character | sözcük / karakter |
| 斜杠菜单 | slash menu | eğik çizgi menüsü |

## Database

| 中文 | English | Türkçe |
|---|---|---|
| 字段 / 记录 / 视图 / 选项 | field / record / view / option | alan / kayıt / görünüm / seçenek |
| 筛选 / 排序 / 分组 / 填色 | filter / sort / group / color | filtre(le) / sırala / grupla / renklendir |
| 表格 / 看板 / 日历 / 甘特 / 表单 视图 | grid / kanban / calendar / Gantt / form view | Tablo / Kanban / Takvim / Gantt / Form görünümü |
| 单选 / 多选 / 复选框 | single / multiple select / checkbox | tekli seçim / çoklu seçim / onay kutusu |
| 关联 / 双向关联 / 关联字段 | link (relation) / two-way link / link field | ilişki / çift yönlü ilişki / ilişki alanı — never *bağlantı*, which is a hyperlink |
| 查找引用 / 要引用的字段 | lookup / field to look up | arama / aranacak alan |
| 人员 / 成员 | person / members | kişi / üyeler |
| 附件 | attachment | ek |
| 自动编号 / 评分 / 进度 / 货币 | auto number / rating / progress / currency | otomatik numara / puan / ilerleme / para birimi |
| 统计 / 计数 / 求和 / 平均值 | summary / count / sum / average | özet / adet / toplam / ortalama |
| 等于 / 不等于 / 包含 / 为空 / 早于 / 晚于 | is / is not / contains / is empty / before / after | eşittir / eşit değil / içerir / boş / şundan önce / şundan sonra |
| 冻结 | freeze | dondur |

## Vim

| 中文 | English | Türkçe |
|---|---|---|
| Vim 编辑模式 | Vim mode | Vim modu |
| 普通 / 插入 / 可视 模式 | Normal / Insert / Visual mode | Normal / Ekleme / Görsel mod |
| 整行可视 | Visual line | Görsel satır |
| 复制 (yank) | yank | kopyala |
| 文本对象 / 内部 / 连同边界 | text object / inner / around | metin nesnesi / iç / çevresiyle |
| Flash 跳转 / 标签 | Flash jump / label | Flash atlama / etiket |
| 光标 | caret | imleç |

## Board (Excalidraw)

| 中文 | English | Türkçe |
|---|---|---|
| 描边 / 填充 / 透明度 | stroke / fill / opacity | kontur / dolgu / opaklık |
| 手写 / 斜线 / 交叉线条 | hand-drawn / hachure / cross-hatch | el yazısı / tarama / çapraz tarama |
| 编组 / 解除编组 / 画框 | group / ungroup / frame | grupla / grubu çöz / çerçeve |
| 便签 / 橡皮 / 抓手 / 套索 | sticky note / eraser / hand / lasso | yapışkan not / silgi / el / kement |

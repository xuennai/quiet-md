# Vietnamese (vi) glossary

Reference for translating Quiet's interface into Vietnamese (`src/l10n/vi.rs`). New strings follow this table. Sources, in order of priority: the Vietnamese macOS system UI (menus *Tệp / Sửa / Xem / Cửa sổ / Trợ giúp*, *Sao chép / Dán*, Finder, *Thùng rác*, *Cài đặt*), then Obsidian and Lark in Vietnamese, then Microsoft Word / Windows for Windows-only strings (*Trình khám phá Tệp*). Board strings (Excalidraw-based) follow common Excalidraw / PowerPoint Vietnamese wording where it does not clash with the terms below.

## Conventions

| Topic | Rule |
|---|---|
| Person | **bạn** when the user must be addressed (*Ghi chú của bạn ở ứng dụng nào?*). Most strings avoid a pronoun altogether. Never *anh/chị/quý vị*. |
| Politeness | Requests: *Hãy …* for instructions (*Hãy thêm một trường liên kết trước*), *vui lòng …* for retry/try-later phrases (*vui lòng thử lại*). |
| Mood | Buttons, menu items: bare verb or noun phrase (*Lưu*, *Chuyển vào Thùng rác*, *Chế độ đọc*). Placeholders: bare verb (*Nhập tiêu đề*). Setting descriptions: declarative sentence. |
| Capitalization | Sentence case: capital on the first word only (*Cửa sổ ghi chú mới*, *Kiểm tra cập nhật…*). Proper names keep theirs (Finder, Markdown, SiYuan, Obsidian, *Thùng rác* as Apple writes it). Fragments that the code glues into a sentence start lowercase (loss list in the convert dialog, `文档就是电脑上的文件。`, `代码块仍然用主题的等宽字体`, the `@media` theme warning). |
| Punctuation | Western half-width punctuation, no space before `: ; ? !`. Quoted names and UI labels use curly quotes “…” (never 「」 or straight quotes): *Gỡ “{}” khỏi thanh bên?*. Menu paths use ›: *Cài đặt › Thư viện*. Ellipsis is the single character … where the source has it; source `...` is kept as is. |
| Trailing spaces | Keep the trailing space the English has on fragments that are concatenated (*Thư mục này chứa hơn {} tệp. *, *Không tải được, *). |
| Failures | *Không thể + verb* (*Không thể lưu: {}*, *Không thể khôi phục*), or *Không + verb + được* for read/load (*Không đọc được tệp*, *Không tải được từ iCloud*). Do not use *… thất bại*. |
| Success toasts | *Đã + verb* (*Đã xóa*, *Đã di chuyển*, *Đã ghim*); no *thành công* suffix. |
| Confirmations | Short question, no *Xác nhận…* prefix: *Xóa vĩnh viễn?*, *Dọn sạch Thùng rác?*. |
| Plurals | Vietnamese has only the CLDR `other` form: write `{n}` / `{}` directly, never a plural block. |
| Numbers / dates | Thousands separator `.` (*2.000 × 400*). Dates day-first: `{d}/{mo}/{y}`, `{d}/{mo}`, *Tháng {vm} năm {vy}*. Format specs (`:02`) only work in the template, so translations write plain `{d}`. Weekdays *Thứ Hai … Chủ Nhật*, short *T2 … CN*. Relative: *vừa xong*, *{} phút trước*, *hôm qua*, *hôm kia*. |
| Keys | *Enter*, *Esc*, *Backspace*, *phím cách* (in prose) / *Space* (in Markdown syntax hints). Keep ⌘⇧⌥⌃ and *Ctrl+Shift+M* exactly as in the source. |
| Product | **Quiet** (never Quiet.md). CLI `quiet` lowercase. Keep `.quiet`, `.gitignore`, `.assets`, `.excalidraw`, Markdown, DocxXML, CSV, YAML front matter, iCloud Drive, SiYuan, Obsidian, Feishu/Lark, Skill, Agent, CLI as is. |
| Length | Menu items and buttons stay short (*Bỏ ghim*, not *Gỡ khỏi “Ghim”*). |

## macOS menus and system terms

| 中文 | English | Tiếng Việt |
|---|---|---|
| 关于 Quiet | About Quiet | Giới thiệu về Quiet |
| 设置 / 设置… | Settings | Cài đặt / Cài đặt… |
| 服务 / 隐藏 Quiet / 隐藏其他 / 全部显示 | Services / Hide / Hide Others / Show All | Dịch vụ / Ẩn Quiet / Ẩn ứng dụng khác / Hiển thị tất cả |
| 退出 Quiet | Quit Quiet | Thoát Quiet |
| 文件 / 编辑 / 显示 (menu) / 窗口 / 帮助 / 前往 | File / Edit / View / Window / Help / Go | Tệp / Sửa / Xem / Cửa sổ / Trợ giúp / Đi |
| 后退 / 前进 | Back / Forward | Quay lại / Tiến tới |
| 撤销 / 重做 | Undo / Redo | Hoàn tác / Làm lại |
| 剪切 / 拷贝·复制 / 粘贴 / 全选 | Cut / Copy / Paste / Select All | Cắt / Sao chép / Dán / Chọn tất cả |
| 剪贴板 | Clipboard | bảng nhớ tạm |
| 最小化 / 缩放 / 最大化 / 还原 | Minimize / Zoom / Maximize / Restore | Thu nhỏ / Thu phóng / Phóng to tối đa / Khôi phục |
| 进入 / 退出全屏幕 | Enter / Exit Full Screen | Vào / Thoát chế độ toàn màn hình |
| 放大 / 缩小 / 实际大小 | Zoom In / Out / Actual Size | Phóng to / Thu nhỏ / Kích thước thực tế |
| 访达 / 文件资源管理器 / 文件管理器 | Finder / File Explorer / file manager | Finder / Trình khám phá Tệp / trình quản lý tệp |
| 在访达中显示 | Show in Finder | Hiển thị trong Finder |
| 应用程序 (folder) / 文稿 / 桌面 | Applications / Documents / Desktop | Ứng dụng / Tài liệu / Màn hình nền |
| 显示 (verb, toggles) / 隐藏 | Show / Hide | Hiện / Ẩn |
| 展开 / 收起 (sidebar, outline) | Show / Hide | Hiện / Ẩn |
| 展开 / 收起 (tree, groups) | Expand / Collapse | Mở rộng / Thu gọn |

## Core concepts

| 中文 | English | Tiếng Việt | Note |
|---|---|---|---|
| 文档 | document | tài liệu | |
| 笔记 | note (quick-note window, notes column) | ghi chú | |
| 快速笔记 / 随手记 | quick note | ghi chú nhanh | |
| 文件夹 / 子文件夹 / 顶层文件夹 | folder | thư mục / thư mục con / thư mục cấp cao nhất | |
| 文档库 | library | thư viện | Settings tab: *Thư viện*. Never *thư viện tài liệu*. |
| 我的文档 | My documents | Tài liệu của tôi | |
| 主页 | Home | Trang chủ | |
| 数据库 / 数据表 / 多维表格 | database | cơ sở dữ liệu | The old name *data table* is gone; all three keys use this. |
| 画板 | board / whiteboard | bảng vẽ | |
| 置顶 / 取消置顶 | pin / unpin | ghim / bỏ ghim | Section heading: *Đã ghim* |
| 收藏 | favorites | yêu thích | |
| 回收站 | Trash | Thùng rác | Capitalized as on macOS. *Dọn sạch Thùng rác*, *Chuyển vào Thùng rác*. |
| 彻底删除 / 永久删除 | delete permanently | xóa vĩnh viễn | |
| 快捷键 / 全局快捷键 / 组合键 | shortcut | phím tắt / phím tắt toàn cục / tổ hợp phím | |
| 侧栏 | sidebar | thanh bên | |
| 目录 / 文档大纲 | outline (table of contents) | mục lục / mục lục tài liệu | |
| 标题 | heading / title | tiêu đề | *Tiêu đề 1…9* |
| 正文 | body text | nội dung chính; block type *Văn bản* | |
| 块 / 内容块 | block | khối / khối nội dung | |
| 高亮块 | callout | khối nổi bật | |
| 分栏 / 列 | columns | chia cột / cột | |
| 子页面 / 子文档 | child page | trang con | *Trang con mới* |
| 提及 | mention | nhắc đến | |
| 日期提醒 / 提醒 | date reminder / reminder | nhắc ngày / lời nhắc | |
| 倒计时 | countdown | đếm ngược | |
| 模板 / 主题 | template / theme | mẫu / chủ đề | Never *theme* |
| 导入 / 导出 | import / export | nhập / xuất | |
| 版本历史 / 历史版本 | version history | lịch sử phiên bản / phiên bản lịch sử | |
| 反向引用 / 引用列表 | backlinks / references | tham chiếu ngược / danh sách tham chiếu | |
| 链接 / 超链接 | link | liên kết / siêu liên kết | |
| 网页搜索 | Web search | Tìm kiếm trên web | |
| 阅读模式 / 编辑模式 | reading / editing mode | chế độ đọc / chế độ chỉnh sửa | Mode switcher labels: *Đọc* / *Sửa* |
| 专注模式 / 打字机模式 / 段落聚焦 | Focus / Typewriter / Paragraph focus | Chế độ tập trung / Chế độ máy đánh chữ / Tập trung đoạn văn | |
| 窗口保持在最前 | Keep Window on Top | Giữ cửa sổ luôn ở trên cùng | |
| 原位打开 / 单独打开的文件 | open in place / file opened on its own | mở tại chỗ / tệp mở riêng lẻ | |
| 转换为 | convert / turn into | chuyển thành / chuyển đổi | |
| 资源 (.assets) | assets | tài nguyên | |
| 字体 / 界面字体 / 文档字体 | font | phông chữ / Phông chữ giao diện / Phông chữ tài liệu | *phông* alone in running text |
| 图表 (Mermaid) | diagram | sơ đồ | Charts in import reports: *biểu đồ* |
| 库 (Obsidian) | vault | kho | |

## Editing and formatting

| 中文 | English | Tiếng Việt |
|---|---|---|
| 加粗 / 粗体 / 斜体 / 下划线 / 删除线 | Bold / Italic / Underline / Strikethrough | Đậm / Chữ đậm / Nghiêng / Gạch chân / Gạch ngang |
| 行内代码 / 代码块 | Inline code / Code block | Mã nội tuyến / Khối mã |
| 无序列表 / 有序列表 / 待办事项·任务列表 / 任务 | Bulleted / Numbered / To-do list / Task | Danh sách dấu đầu dòng / Danh sách đánh số / Danh sách việc cần làm / Công việc |
| 引用 / 分割线 / 公式 | Quote / Divider / Equation | Trích dẫn / Đường phân cách / Công thức |
| 图片 / 描述 (caption) / 封面 / 图标 | Image / caption / cover / icon | Ảnh / chú thích / ảnh bìa / biểu tượng |
| 表格 / 单元格 / 行 / 列 / 标题行 | Table / cell / row / column / header row | Bảng / ô / hàng / cột / hàng tiêu đề |
| 缩进 / 增加·减少缩进 / 对齐 | Indent / Increase · Decrease / Align | Thụt lề / Tăng · Giảm thụt lề / Căn lề, Căn trái / phải / giữa |
| 自动换行 | Wrap lines | Tự động xuống dòng |
| 查找 / 替换 / 正则表达式 / 区分大小写 / 全词匹配 | Find / Replace / Regex / Match case / Whole word | Tìm / Thay thế / Biểu thức chính quy / Phân biệt chữ hoa/thường / Khớp toàn bộ từ |
| 斜杠菜单 | Slash menu | Menu gạch chéo |
| 中英文之间自动加空格 | CJK–Latin spacing | khoảng trắng giữa chữ Hán và chữ Latin |

## Database

| 中文 | English | Tiếng Việt |
|---|---|---|
| 字段 / 记录 / 视图 | field / record / view | trường / bản ghi / chế độ xem |
| 表格视图 / 看板 / 日历 / 甘特 / 表单 | Grid / Kanban / Calendar / Gantt / Form view | Chế độ xem bảng / Kanban / lịch / Gantt / biểu mẫu |
| 宫格视图 (document gallery) | Grid view | Chế độ xem lưới |
| 筛选 / 排序 / 分组 / 填色 | Filter / Sort / Group / Color | Lọc / Sắp xếp / Nhóm / Tô màu |
| 升序·顺序 / 降序·倒序 | Ascending / Descending | Tăng dần / Giảm dần |
| 单选 / 多选 / 人员 / 关联 / 查找引用 | Single / Multiple select / Person / Link / Lookup | Chọn một / Chọn nhiều / Người / Liên kết / Tra cứu |
| 选项 / 默认值 / 主字段 | option / default value / primary field | tùy chọn / giá trị mặc định / trường chính |
| 冻结 | freeze | đóng băng |
| 符合以下 {所有/任一} 条件 | Match all/any of the following | Khớp {tất cả/bất kỳ} điều kiện sau |

## Vim

| 中文 | English | Tiếng Việt |
|---|---|---|
| Vim 编辑模式 | Vim mode | Chế độ Vim |
| 普通 / 插入 / 可视模式 | Normal / Insert / Visual | chế độ Thường / Chèn / Trực quan |
| 删除 / 修改 / 复制 (yank) / 粘贴 | Delete / Change / Yank / Paste | Xóa / Thay đổi / Sao chép / Dán |
| 文本对象 / 内部 / 连同边界 | Text object / Inner / Around | Đối tượng văn bản / Bên trong / Bao gồm biên |
| 词 / 整行 / 行首 / 行尾 | word / whole line / line start / end | từ / cả dòng / đầu dòng / cuối dòng |
| Flash 跳转 / 标签 | Flash jump / label | Nhảy Flash / nhãn |
| 光标 | caret | con trỏ |

## Updates, sync, import / export

| 中文 | English | Tiếng Việt |
|---|---|---|
| 检查更新 / 自动检查更新 | Check for updates | Kiểm tra cập nhật / Tự động kiểm tra cập nhật |
| 下载更新 / 重启以更新 | Download / Restart to Update | Tải xuống / Khởi động lại để cập nhật |
| 已是最新版本 | up to date | Quiet đã là phiên bản mới nhất |
| 同步 | sync | đồng bộ |
| 导入为文档 / 从其他应用导入 | Import as Document / from Another App | Nhập thành tài liệu / Nhập từ ứng dụng khác |
| 导出为 CSV / 下载为 | Export as CSV / Download as | Xuất dưới dạng CSV / Tải xuống dưới dạng |
| 副本 / 另存副本 / 创建副本 | copy / save a copy / duplicate | bản sao / Lưu thành bản sao / Tạo bản sao (board), Nhân bản (database) |
| 原文件保持原样 | originals untouched | các tệp gốc giữ nguyên |
| 命令行工具 | command line tool | công cụ dòng lệnh |

# Korean (ko) glossary

This glossary fixes how Quiet's interface is translated into Korean (`src/l10n/ko.rs`). Follow it for every new entry. References, in order of priority: Korean macOS system UI (menu bar, Finder, alerts), Korean Windows for Windows-only strings, then the Korean editions of Notion and Obsidian, and Excalidraw's Korean locale for the board. The Chinese key is the source; the English string is a reference. When they disagree, follow what the UI actually does.

## Tone and form

| Kind of text | Rule | Example |
|---|---|---|
| Menu items, buttons, tooltips, list labels | Noun phrase or a verb in noun form (`~기`). No final period | 새 문서, 이름 바꾸기, 휴지통으로 이동 |
| Statements, results, errors | Formal polite style (합니다체): `~습니다`, `~했습니다`, `~할 수 없습니다` | 저장할 수 없습니다: {} |
| Instructions to the user | `~하세요` (polite imperative), never `~해 줘` or `~하십시오` | 다시 시도하세요 |
| Confirmation questions | `~하시겠습니까?` (not `~할까요?`) | 휴지통을 비우시겠습니까? |
| Short status / toasts | `~했습니다` for done actions, `~하는 중…` for progress, noun + `됨` / `실패` where the source is terse | 복사했습니다, 가져오는 중…, 설치 실패 |
| Release notes (changelog lines) | Terse noun-ending phrases (`~ 지원`, `~ 추가`, `~ 수정`) or `~습니다` | 찾기 및 바꾸기에서 정규식 지원 |
| Addressing the user | Avoid pronouns. Where needed, use 사용자 (not 당신/너) | 언제 설치할지는 사용자가 정합니다 |

## Punctuation and spacing

- Final period: mirror the Chinese source. If the key ends with `。`, end with `.`; if it does not, end without one. Sentences inside a multi-sentence string always end with `.`.
- Colon: ASCII `: ` (no space before). Chinese `：` becomes `: `.
- Quotation marks for UI names, folder or document names and placeholders: single curly quotes `‘…’` (never `「」`, `“”` or ASCII `'`). Example: `‘{}’ 폴더 안`. The typography sample sentence keeps its own “ ” and 《》 on purpose.
- Particles after a placeholder: write both forms, `을(를)`, `이(가)`, `은(는)`, `(으)로`.
- Ellipsis is the single character `…`, as in the source. Menu items that open a dialog keep a trailing `…`.
- Slashes in shortcut lists keep the source spacing (`복사하기 / 오려두기 / 붙여넣기`).
- Keep as-is: placeholders, `#`, ⌘⇧⌥⌃, `Ctrl+Shift+J`, file names, `quiet`, `.quiet`, `.gitignore`, Markdown, CSV, DocxXML, YAML front matter, Mermaid, LaTeX.
- Key names stay in Latin script: Enter, Esc, Space, Backspace, Tab.
- Numbers with counters have no space: `{}개`, `{}일`, `{}분 전`, `{n}열`.

## Product name

| 中文 | English | 한국어 | Note |
|---|---|---|---|
| Quiet | Quiet | Quiet | Never "Quiet.md". Pronounced 콰이어트, so vowel-final particles: Quiet는 / Quiet가 / Quiet를 / Quiet로 / Quiet와 |
| quiet（命令行） | quiet | quiet | CLI name stays lowercase; 명령줄 도구 quiet |

## Core concepts

| 中文 | English | 한국어 | Note |
|---|---|---|---|
| 文档 | document | 문서 | |
| 笔记 | note | 메모 | Quick-note window and the database note column. Obsidian/SiYuan "notebook" stays 노트북 |
| 快速笔记 | quick note | 빠른 메모 | |
| 新建笔记窗口 | New Note Window | 새 메모 창 | |
| 文件夹 / 子文件夹 | folder / subfolder | 폴더 / 하위 폴더 | |
| 文档库 | library | 라이브러리 | Obsidian vault = 보관함 |
| 主页 | Home | 홈 | |
| 我的文档 | My documents | 내 문서 | |
| 数据库（旧名 数据表 / 多维表格） | database | 데이터베이스 | Also for the key 数据表 |
| 画板 | board | 보드 | 新建画板 = 새 보드 |
| 置顶 / 取消置顶 | pin / unpin | 고정 / 고정 해제 | Section title 고정됨 |
| 收藏 | favorites | 즐겨찾기 | |
| 回收站 | Trash | 휴지통 | 移到回收站 = 휴지통으로 이동; 清空 = 비우기 |
| 彻底删除 / 永久删除 | delete permanently | 영구 삭제 | |
| 快捷键 / 全局快捷键 | shortcut / global shortcut | 단축키 / 전역 단축키 | 组合键 = 키 조합 |
| 侧栏 | sidebar | 사이드바 | 展开/收起侧栏 = 사이드바 보기/숨기기 |
| 目录 / 文档大纲 | outline / table of contents | 목차 / 문서 목차 | |
| 标题 | title / heading | 제목 | 一级标题 = 제목 1 |
| 正文 | body text | 본문 | |
| 段落 | paragraph | 단락 | Not 문단 |
| 块 | block | 블록 | |
| 高亮块 | callout | 콜아웃 | |
| 分栏 / 栏 | columns | 다단 / 단 | Word's term; table columns are 열 |
| 子页面 / 子文档 | child page | 하위 페이지 | |
| 提及 | mention | 멘션 | |
| 日期提醒 / 提醒 | date reminder / reminder | 날짜 리마인더 / 리마인더 | 气泡提醒 (notification) = 알림 |
| 倒计时 | countdown | 카운트다운 | |
| 模板 | template | 템플릿 | |
| 导入 / 导出 | import / export | 가져오기 / 내보내기 | |
| 版本历史 / 历史版本 | version history | 버전 기록 | |
| 资源 | assets | 리소스 | |
| 封面 | cover | 커버 | |
| 图标 | icon | 아이콘 | |
| 描述（图片） | caption | 캡션 | |
| 链接 / 反向引用 / 引用列表 | link / backlinks / references | 링크 / 백링크 / 참조 목록 | |
| 阅读模式 / 编辑模式 | reading / editing mode | 읽기 모드 / 편집 모드 | |
| 专注模式 / 打字机模式 / 段落聚焦 | Focus / Typewriter / Paragraph focus | 집중 모드 / 타자기 모드 / 단락 집중 | |
| 原位打开 / 单独打开的文件 | open in place / file opened on its own | 원래 위치에서 열기 / 따로 연 파일 | |
| 真实文件夹 | real folders | 실제 폴더 | |
| 中英文自动空格 | CJK–Latin spacing | 한자와 영문 사이 자동 띄어쓰기 | 整理本文空格 = 한자와 영문 사이 띄어쓰기 정리 |
| Agent / Skill | agent / skill | 에이전트 / Skill | |

## Menus and system terms (Korean macOS)

| 中文 | English | 한국어 |
|---|---|---|
| 关于 Quiet | About Quiet | Quiet에 관하여 |
| 设置… | Settings… | 설정… |
| 服务 | Services | 서비스 |
| 隐藏 Quiet / 隐藏其他 / 全部显示 | Hide / Hide Others / Show All | Quiet 가리기 / 기타 가리기 / 모두 보기 |
| 退出 Quiet | Quit Quiet | Quiet 종료 |
| 文件 / 编辑 / 显示（菜单）/ 窗口 / 帮助 | File / Edit / View / Window / Help | 파일 / 편집 / 보기 / 윈도우 / 도움말 |
| 撤销 / 重做 | Undo / Redo | 실행 취소 / 실행 복귀 |
| 剪切 / 拷贝（复制）/ 粘贴 | Cut / Copy / Paste | 오려두기 / 복사하기 / 붙여넣기 |
| 粘贴为纯文本 | Paste as plain text | 일반 텍스트로 붙여넣기 |
| 全选 | Select All | 모두 선택 |
| 最小化 / 缩放 / 最大化 / 还原 | Minimize / Zoom / Maximize / Restore | 최소화 / 확대/축소 / 최대화 / 이전 크기로 복원 |
| 进入 / 退出全屏幕 | Enter / Exit Full Screen | 전체 화면 시작/종료 |
| 窗口（菜单名以外） | window | 창 (only the menu-bar title is 윈도우) |
| 访达 / 在访达中显示 | Finder / Show in Finder | Finder / Finder에서 보기 |
| 文件资源管理器 | File Explorer | 파일 탐색기 |
| 文件管理器 | file manager | 파일 관리자 |
| 应用程序（文件夹） | Applications | 응용 프로그램 |
| 文稿 / 桌面 | Documents / Desktop | 문서 / 데스크탑 |
| iCloud 云盘 | iCloud Drive | iCloud Drive |
| 浅色 / 深色 / 跟随系统 | Light / Dark / System | 라이트 / 다크 / 시스템 |
| 重启 | restart | 재시작 |
| 双击 / 单击 / 拖动 | double-click / click / drag | 두 번 클릭 / 클릭 / 드래그 |

## Editing and formatting

| 中文 | English | 한국어 |
|---|---|---|
| 新建 | New | 새로 만들기 (menu) / 새 … (with a noun) |
| 重命名 | Rename | 이름 바꾸기 |
| 创建副本 / 副本 | Duplicate / copy | 사본 만들기 / 사본 |
| 移动到 | Move to | 이동 |
| 恢复（回收站/版本） | Restore | 복원 |
| 恢复默认 | Reset to default | 기본값으로 복원 |
| 查找 / 替换 / 全部替换 / 正则表达式 | Find / Replace / Replace all / Regex | 찾기 / 바꾸기 / 모두 바꾸기 / 정규식 |
| 加粗 / 斜体 / 下划线 / 删除线 | Bold / Italic / Underline / Strikethrough | 굵게 / 기울임꼴 / 밑줄 / 취소선 |
| 行内代码 / 代码块 | inline code / code block | 인라인 코드 / 코드 블록 |
| 无序 / 有序 / 任务列表 | bulleted / numbered / to-do list | 글머리 기호 목록 / 번호 목록 / 할 일 목록 |
| 引用 / 分割线 / 公式 | quote / divider / equation | 인용 / 구분선 / 수식 |
| 表格 / 行 / 列 / 单元格 | table / row / column / cell | 표 / 행 / 열 / 셀 |
| 增加 / 减少缩进 | indent / outdent | 들여쓰기 / 내어쓰기 |
| 自动换行 / 段内换行 | wrap / line break | 자동 줄 바꿈 / 줄 바꿈 |
| 转换为（块） | Turn into | 전환 |
| 转换（Markdown ↔ Quiet） | Convert | 변환 |
| 文字颜色 / 背景颜色 | text / background color | 글자 색 / 배경색 |
| 字体 / 字号 | font / size | 글꼴 / 글자 크기 |
| 图表（Mermaid） | diagram | 다이어그램 |

## Database

| 中文 | English | 한국어 |
|---|---|---|
| 字段（字段/列） | field | 필드 |
| 记录 | record | 레코드 |
| 视图 / 表格视图 / 看板 / 日历 / 甘特图 / 表单 | view / grid / kanban / calendar / Gantt / form | 보기 / 표 보기 / 칸반 / 캘린더 / 간트 차트 / 양식 |
| 筛选 / 排序 / 分组 / 填色 | filter / sort / group / color | 필터 / 정렬 / 그룹화 / 색상 |
| 单选 / 多选 / 复选框 | single / multiple select / checkbox | 단일 선택 / 다중 선택 / 체크박스 |
| 关联 / 双向关联 / 查找引用 | link / two-way link / lookup | 연결 / 양방향 연결 / 조회 |
| 选项 | option | 옵션 |
| 人员 / 成员 | person / members | 사람 / 구성원 |
| 附件 | attachment | 첨부 파일 |
| 冻结 | freeze | 고정 |
| 升序 / 降序 | ascending / descending | 오름차순 / 내림차순 |
| 等于 / 不等于 / 包含 / 为空 | is / is not / contains / is empty | 같음 / 같지 않음 / 포함 / 비어 있음 |
| 所有 / 任一（条件） | all / any | 모두 / 하나라도 |

## Board (follows Excalidraw ko)

| 中文 | English | 한국어 |
|---|---|---|
| 画布 / 画框 / 元素 | canvas / frame / element | 캔버스 / 프레임 / 요소 |
| 描边 / 填充 / 透明度 | stroke / fill / opacity | 선 / 채우기 / 불투명도 |
| 编组 / 解除编组 / 锁定 | group / ungroup / lock | 그룹으로 묶기 / 그룹 해제 / 잠금 |
| 置于顶层 / 底层 | bring to front / send to back | 맨 앞으로 가져오기 / 맨 뒤로 보내기 |
| 吸附 | snap | 맞추기 |
| 基数 | cardinality | 카디널리티 |
| 便签 | sticky note | 스티커 메모 |
| 手写（字体） | hand-drawn | 손글씨 |

## Vim mode

| 中文 | English | 한국어 |
|---|---|---|
| Vim 编辑模式 | Vim mode | Vim 모드 |
| 普通 / 插入 / 可视 模式 | Normal / Insert / Visual | 노멀 / 삽입 / 비주얼 모드 |
| 整行可视 | Visual line | 줄 단위 비주얼 |
| 复制（yank） | yank | 복사(yank) |
| 文本对象 / 内部 / 连同边界 | text object / inner / around | 텍스트 객체 / 안쪽 / 경계 포함 |
| Flash 跳转 / 标签 | Flash jump / label | Flash 이동 / 레이블 |
| 自动切换输入法 | switch input method | 입력 소스 자동 전환 |

## Updates, sync, errors

| 中文 | English | 한국어 |
|---|---|---|
| 检查更新 | check for updates | 업데이트 확인 |
| 下载 | download | 다운로드 (not 내려받기) |
| 重启以更新 | restart to update | 재시작하여 업데이트 |
| 同步 | sync | 동기화 |
| X 失败：{} | X failed: {} | X할 수 없습니다: {} (sentence) / X 실패 (short title) |
| 请稍后重试 | try again later | 잠시 후 다시 시도하세요 |
| 找不到… | … not found | …을(를) 찾을 수 없습니다 |
| 不支持 | not supported | 지원하지 않습니다 / 아직 지원되지 않습니다 |
| 保持原样 | stays as it was | 그대로입니다 |

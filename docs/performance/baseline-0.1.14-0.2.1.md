# Performance baseline: 0.1.14 and 0.2.1

The standing performance lane's first measurement: the same harness, the same machine and the same synthetic libraries for v0.1.14 and v0.2.1, so later changes can be measured against both. The harness and how to run it: [tools/perf/launch/README.md](../../tools/perf/launch/README.md).

## Setup

| Item | Value |
|---|---|
| Date | 2026-12-01 |
| Machine | Apple M5 Pro (Mac17,9; 15 cores), 48 GiB, macOS 27.2.1, APFS |
| Display | The built-in display, 1800 × 1169 pt at 2× (120 Hz). Four displays were attached; test windows sat at the outer (left) edge of the leftmost one. |
| Window | 1280 × 800 pt, light theme, English interface, the app not activated |
| v0.2.1 | The shipped arm64 binary from `quiet-md-0.2.1-macos-arm64.zip` (tag `v0.2.1` = `a3a866c4`) |
| v0.1.14 | Built from tag `v0.1.14` (`6c262388`) with the shipped profile, `MACOSX_DEPLOYMENT_TARGET=13.0 cargo build --profile dist --locked`, as `scripts/release.sh` does (no 0.1.14 package was on this machine). A v0.2.1 built the same way launched within 1% of the shipped binary: median first frame 469 ms against 473 ms, six warm runs each. |
| Bundles | Both binaries in copies of the shipped 0.2.1 bundle, each with its own bundle id and an ad-hoc signature (`mkbundle.sh`) |
| Runs | 5 per scenario (3 for the 100 MB file). Warm scenarios add one launch before them that is not counted. All of 0.1.14's runs first, then all of 0.2.1's. |
| Load | The machine was in normal use (load average 2–8: other sessions, the user's apps). Medians are reported with the range of the runs. Repeated batches of the same scenario moved by up to about 10% (0.2.1 on 1,000 notes: medians 437–544 ms across three batches). |

Every run starts the app with its own copy of a library under `$TMPDIR` (`QUIET_MD_HOME`), lets it run for the scenario's seconds, then sends SIGTERM. Times are in ms from the process's exec, as the kernel records it, to:

A launch is counted from exec, not from a click in the Finder, which adds the system's own launch work.

- **Window**: the window server first lists an on-screen window for the process.
- **First frame**: the first frame reaches the display.
- **Content**: the first frame from which nothing visible changes any more. The clock stops here, not at the window.

Frame and input times are read from inside the app by an injected library, the same for both builds (README, "What the numbers mean").

During every measurement the harness also:
- pins the window's frame to the outer screen edge, floating over the windows there;
- runs a guard process that reads the window server every 2 ms to check the window stays there.

That overhead is part of the setup, the same for both builds.

The baseline ran with the whole window against the edge. Later runs park it past the edge with 24 pt showing, as devtools does. Seven interleaved runs of each placement on 0.2.1 gave the same launch-to-content within noise: +3, −8 and 0 ms on the guides, 1,000 notes and a note. Typing and scrolling also matched. The OS file cache is warm throughout: a cold launch (after `sudo purge`) was not measured.

Raw results, one JSON line per run: [data/2026-12-01/](data/2026-12-01/) (`baseline.jsonl`; `scroll.jsonl` for the repeated scroll runs, whose discarded first versions are in `baseline.jsonl`; `park-*.jsonl` for the placement comparison; `memory.jsonl` for memory without read-back; `fix-*.jsonl` for the changes since). Tables: `python3 tools/perf/launch/summarize.py <file>`.

## Results

### Launch and opening

Median (range) of the runs. Memory is in its own table below: it was measured without frame read-back.

| Scenario | Build | Window (ms) | First frame (ms) | Content (ms) | Idle CPU, last 3 s |
|---|---|---:|---:|---:|---:|
| First launch, empty library (guides written) | 0.1.14 | 274 (238–530) | 415 (376–670) | 415 (376–670) | 0.19% |
| | 0.2.1 | 255 (234–258) | 404 (385–411) | 404 (385–411) | 0.09% |
| Launch, the guides (small library) | 0.1.14 | 266 (243–276) | 413 (394–425) | 413 (394–425) | 0.19% |
| | 0.2.1 | 254 (231–260) | 390 (367–401) | 390 (367–401) | 0.19% |
| Launch, 1,000 notes | 0.1.14 | 335 (327–362) | 488 (478–534) | 488 (478–534) | 0.93% |
| | 0.2.1 | 380 (287–403) | 544 (419–557) | 544 (419–557) | 0.92% |
| Open 10,000 notes, first time | 0.1.14 | 1513 (1455–1657) | 1674 (1656–1845) | **1674** (1656–1845) | 0.67% |
| | 0.2.1 | 386 (371–508) | 531 (516–650) | **2169** (2152–2592) | 0.14% |
| Open 10,000 notes again | 0.1.14 | 579 (558–586) | 762 (753–772) | 762 (753–772) | 0.85% |
| | 0.2.1 | 434 (426–468) | 566 (522–638) | 566 (522–638) | 1.73% |
| Launch, one folder of 10,000 notes | 0.1.14 | 732 (714–744) | 900 (878–914) | 900 (878–914) | 6.31% |
| | 0.2.1 | 399 (379–483) | 546 (515–672) | 546 (515–672) | 0.81% |
| Open a 3,000-word note | 0.1.14 | 299 (273–364) | 467 (435–524) | 467 (435–524) | 1.17% |
| | 0.2.1 | 289 (282–305) | 439 (426–449) | 439 (426–449) | 1.67% |
| Open a 100 MB Markdown file | 0.1.14 | 1689 (1684–1718) | 1879 (1867–1918) | **1879** (1867–1918) | 1.24% |
| | 0.2.1 | 2354 (2288–2425) | 2558 (2489–2665) | **2558** (2489–2665) | 2.33% |

What the screens showed (the harness keeps the first, the content and the last frame of each first run):

- **First launch on an empty library.** Both builds write the guides and show them in the first frame. The first such launch after the bundle was signed took 1,063 ms (0.1.14) in a separate check: the system's first look at a new binary. Every later one took about 400 ms.
- **Launch on 1,000 notes.** Not the same view: 0.1.14 starts on the Inbox folder page (cards), 0.2.1 on the note opened last. Most of the memory difference comes from that (Memory, below).
- **First open of 10,000 notes.** 0.2.1 shows a window with "Loading the library" at 531 ms and the library's home page (folder cards) at 2.17 s. 0.1.14 shows no window until 1.5 s and the Inbox page at 1.67 s. 0.2.1's window comes 1.1 s sooner, its content 0.5 s later.
- **A folder of 10,000 notes.** Both open the note last opened, with the folder's 10,000 rows in the sidebar. 0.2.1 is faster (546 against 900 ms) and smaller (276 against 530 MiB): only the rows on screen are built now.
- **The 100 MB file.** Both show the start of the text in the first frame, after the main thread has read and parsed the whole file before the window shows. 0.2.1 takes 0.68 s longer. Both hold about 1.5 GiB, 15 times the file.

### Typing

40 keystrokes per run, 120 ms apart, in the 3,000-word note; key queued on the main thread to the first changed frame on the display.

| Build | Keys | p50 | p95 | Max | Main-thread wait p95 |
|---|---:|---:|---:|---:|---:|
| 0.1.14 | 200 | 46.9 ms | 57.0 ms | 73.6 ms | 0.05 ms |
| 0.2.1 | 200 | 46.8 ms | 57.6 ms | 75.1 ms | 0.06 ms |

The same in both builds. The main thread takes the key at once. Most of the 47 ms is the display pipeline:
- the frame goes to a display-link drawable that is due two refreshes ahead;
- Metal reports it on the display about a refresh after that.

The in-app frame work, measured with `bench` in [PERFORMANCE.md](../PERFORMANCE.md), is about 5 ms.

### Scrolling

Four seconds of wheel events at 250 Hz, 6 pt each, sent to the view under the point. Counts are of the display's refreshes over those 4 s (120 Hz), five runs each, medians (range):
- *frames shown*: frames with a Metal `presentedTime`;
- *missed*: refreshes in which no new frame appeared;
- *never shown*: frames the app drew that Metal never put on the display.

| Scenario | Build | Refreshes | Frames shown | Missed | Never shown | Longest gap |
|---|---|---:|---:|---:|---:|---:|
| The 3,000-word note | 0.1.14 | 475 | 454 (448–463) | 19 (11–25) | 10 (8–16) | 29.2 ms |
| | 0.2.1 | 475 | 467 (444–473) | 8 (1–31) | 3 (0–16) | 25.0 ms |
| The sidebar, 10,000 rows | 0.1.14 | 475 | 236 (218–238) | **238** (232–254) | 1 (0–2) | 33.3 ms |
| | 0.2.1 | 475 | 469 (465–472) | 3 (0–10) | 1 (0–6) | 33.3 ms |

0.1.14 drew the 10,000-row sidebar at half the display's rate. 0.2.1 keeps up there, and misses fewer refreshes in a note.

**The 100 MB file, from launch.** A scroll was sent every 250 ms from 0.5 s after exec, three runs each:

| Build | Text shown (open-100mb) | First scroll on the display within 100 ms | Longest main-thread wait for a scroll |
|---|---:|---:|---:|
| 0.1.14 | 1879 ms | 1751 ms (queued) | 1108 ms |
| 0.2.1 | 2558 ms | 2502 ms (queued) | 1841 ms |

Scrolling responds as soon as the text shows: the first scroll that reaches the display within 100 ms is the one queued just before the first frame. The long waits all fall before the window shows, while the main thread reads and parses the file. Nothing blocks once the text is visible.

These scroll runs were repeated after the main batch, with the same builds and placement. The first batch's scroll events never reached the page: an event built from a `CGEvent` reports its screen point as its `locationInWindow`, which here was outside the window. Its scroll and 100 MB response numbers were discarded.

### Memory

Physical footprint at the end of the run and its lifetime peak (`proc_pid_rusage`), measured separately with frame read-back off (`--capture 0`), three interleaved runs each. The three runs of each scenario agreed within 3 MiB. By category from macOS `footprint`, the end state of the first run:

| Scenario | 0.1.14 footprint / peak | 0.2.1 footprint / peak | Where 0.2.1's difference is |
|---|---:|---:|---|
| Launch, the guides | 76 / 150 | 76 / 151 | — |
| Launch, 1,000 notes | 106 / 180 | **199** / 199 | +75 MB graphics, a note open (0.1.14: a folder page); malloc 52 against 37 MB |
| 10,000 notes, first open | 208 / 291 | 237 / 334 | — |
| 10,000 notes again | 202 / 281 | **281** / 298 | malloc 128 against 60 MB (0.1.14: 89 MB untagged); +75 MB graphics |
| One folder of 10,000 notes | 530 / 538 | 276 / 339 | 0.2.1 builds only the sidebar rows on screen |
| A 3,000-word note | 151 / 151 | 153 / 155 | — |
| 100 MB file | 1465 / 1565 | 1472 / 1672 | — |

- **75 MB of graphics memory comes with an open document, in both builds.** The guides and folder pages have only 2.7 MB of it; a note, the 100 MB file and the 10,000-row sidebar with a note have 75 MB. Quiet's own Metal allocations account for none of it: logged with `run.py --allocs`, they are a 1 MB glyph atlas, a 2 MB instance buffer and the layer's three 15.6 MB drawables (counted under IOSurface). It is something set up for the open document outside the renderer; not yet identified.
- The first baseline batch's footprints came from runs with frame read-back. Metal kept the read-back buffers' memory in 0.2.1's graphics footprint: 1,000 notes read 267 MiB with read-back against 199 without. Those columns were dropped. Read-back runs now record memory under separate fields.
- The large-library breakdown by owner is in [MEMORY.md](../MEMORY.md#large-libraries-大库内存).

## Targets

Ordered by what a user meets first and by how far 0.2.1 is behind 0.1.14.

1. **Opening a large Markdown file: 0.68 s slower than 0.1.14, and 1.5 GiB for 100 MB.**
   - The 100 MB file's text shows at 2.56 s against 1.88 s (+36%).
   - The window itself appears only at 2.35 s: the file is read and parsed on the main thread before the window opens.
   - Both builds then hold 15 times the file in memory.
   - Goals: back under 0.1.14's time; then a window at once, with text before the whole file is parsed; then less memory per byte of Markdown.
2. **Memory on large libraries: 0.2.1's store takes about twice 0.1.14's malloc.**
   - 10,000 notes opened again: 281 against 202 MiB. Malloc's small blocks are 128 against 60 MB, and idle CPU is a third higher (1.15% against 0.84%).
   - The 1,000-note launch (199 against 106 MiB) is mostly not that: 75 MB of it is the graphics memory any open document brings in both builds (0.2.1 starts on a note there, 0.1.14 on a folder page).
   - Two things to work on: the store's per-note data, by owner as in [MEMORY.md](../MEMORY.md#large-libraries-大库内存); and what the 75 MB per open document is.
3. **The first open of a large library: the content comes 0.5 s later than in 0.1.14.**
   - 10,000 notes seen for the first time: the home page shows at 2.17 s against 1.67 s, peak footprint 334 against 291 MiB.
   - 0.2.1 already shows a window ("Loading the library") at 0.53 s, 1.1 s before 0.1.14's.
   - What remains is the indexing behind it.

Not targets now:
- **Launch on small libraries** is already slightly faster in 0.2.1: 390–415 ms to content, against 413 ms.
- **The 10,000-row sidebar** improved: 546 against 900 ms to content, scrolling at full rate.
- **Typing** is unchanged and dominated by the display pipeline.

## Changes since the baseline

Each change was measured with the same harness, the shipped 0.2.1 binary interleaved run by run with a dist build of the change.

### Markdown files parse at 0.1.14's speed again (target 1, first step)

- **Cause.** 0.2.1 reads Obsidian callouts (`> [!note]`) in Markdown files, so every quote in a file now goes through `md_callout`. 0.1.14 skipped it for files. For a quote that is not `[!…]`, `md_callout` checks whether the first word is an emoji (the `> 💡 body` our export writes) by scanning the 1,578-line emoji table line by line.
- **Fix.** A set built once, `emoji::is_emoji`, answers that instead. Two per-line costs both versions had are also gone: `divider` built a string for every line, and `tabs` rebuilt every text that had no tab.
- **Parsing the 100 MB file** (`markdown::parse_file`, `crates/core/examples/md_parse_bench.rs`, three passes, two rounds): 0.1.14 817–859 ms, 0.2.1 1408–1436 ms, now 795–827 ms.

| Scenario | 0.2.1 | With the change |
|---|---:|---:|
| 100 MB file, window | 2218 (2193–2243) ms | 1563 (1537–1584) ms |
| 100 MB file, content | 2415 (2390–2442) ms | **1758** (1732–1777) ms |
| 3,000-word note, content | 448 (404–449) ms | 418 (404–437) ms |

Four runs each for the 100 MB file, five for the note. The 100 MB file now opens 0.66 s sooner, ahead of 0.1.14's 1879 ms. The note is unchanged within noise. Memory did not change.

### Big Markdown files are read and parsed off the main thread (target 1, second step)

- **Before.** Opening a page read and parsed the whole file on the main thread (`try_open → load_for_edit`). A 100 MB file held the window back until it was parsed, and a click on it froze the window for as long.
- **Change.** A Markdown page of 1 MB or more (`store::OFF_THREAD_BYTES`) is read and parsed on a background thread (`Store::markdown_load`, `MarkdownLoad::run`). The window meanwhile shows the page it had, or a quiet "Opening …" line in place of the editor. The page opens when the parse ends, unless another page was chosen meanwhile. What the page takes from the library (column widths, image paths) and the baseline it was read at are set on the main thread (`finish_markdown_load`). Smaller pages, boards, tables and iCloud placeholders open as before.
- **Checked** with `tools/harness/big_open.py`, a 40 MB page in a devtools build:
  - keys typed while it is read go to the page on screen;
  - a page chosen meanwhile stays;
  - the page open in two windows saves one edit once;
  - a write by another program during the read is kept, and an edit after it saves without a conflict;
  - quitting during the read leaves both files as they were.

| 100 MB file | 0.2.1 | Parser fix | Off the main thread |
|---|---:|---:|---:|
| Window | 2243 (2218–2279) ms | 1604 (1583–1608) ms | **261** (241–265) ms |
| First frame | 2455 (2416–2505) ms | 1817 (1805–1823) ms | **414** (397–429) ms |
| Text shown | 2455 (2416–2505) ms | 1817 (1805–1823) ms | 1692 (1664–1694) ms |
| Scrolls within 100 ms from | 2502 ms | 1752 ms | 1752 ms |
| Longest main-thread wait for a scroll | 1795 (1739–1819) ms | 1142 (1064–1189) ms | **65** (53–70) ms |

Interleaved, five runs each (scrolling three), 2026-12-02, data in `data/2026-12-02/async-open.jsonl`. The window now shows at once, and the app answers throughout. The text arrives at about the same time as with the parser fix alone: the parse is the same work, moved. Pages under 1 MB take the old path. Their launch and open times matched 0.2.1 in the window column (note 300 vs 316 ms, 1k notes 304 vs 302 ms). Their frame columns could not be retaken that night, because the screen had locked (see the harness notes below).

What is left of target 1: the file still takes 15 times its size in memory.

### A page's libraries are looked up only when it has a source to resolve (target 3, first step)

Every parsed note looked up the libraries above it (`library_tops`, a `stat` per parent folder up to `/`) and the assets folder, even a note with no images or links to resolve. Both are now looked up the first time a note needs them (`sources_here`). On the first open of 10,000 notes, interleaved: text shown in 2097 (2066–2110) ms before, 1966 (1954–1989) ms after (`data/2026-12-01/ab-10k.jsonl`, builds `base` and `lazy`). Each build has three runs; the first run of each, a cold file cache at 1.1–1.7 s to the window, is left out.

### Metadata shards are ordered, not each flushed to the disk (target 3, second step)

- **Before.** Every metadata shard was written with `sync_all`, which on macOS is `F_FULLFSYNC`. That waits for the drive to empty its cache. A first open of 10,000 notes writes 64 shards and their folder: about 0.5 s in all in the 2026-12-01 A/B.
- **Change.** A shard is synced with `F_BARRIERFSYNC` before it replaces the old one (`Flush::Ordered`). After a power cut each shard is old or new, never torn, without waiting for the cache.
  - A write of more than two shards (a first open, an import, a migration) ends with one `F_FULLFSYNC` of their folder. On Apple storage that flushes the whole device's cache, so every shard ordered before it is on the disk when it returns.
  - A pin, a move or a rename (one or two shards) stays ordered only.
  - The FORMAT 5 to 6 migration's temporary folder is ordered too; the folder that receives it is still fully flushed after the rename.
- **What it guarantees.** Each shard is old or new. A write of several stopped part way can leave some shards new and others old: it is not the whole write or nothing. The merged view reads that as it reads another device's half-arrived files. Test: `a_shard_write_stopped_part_way_leaves_each_shard_old_or_new`.
- **Unchanged.** Documents, the 回收站, history, the FORMAT marker and migration plans keep `F_FULLFSYNC`. They are what a user would lose, and a library would be misread without them.

| First open of 10,000 notes | Before | After |
|---|---:|---:|
| Window | 375 (365–382) ms | 371 (363–398) ms |
| Last metadata write (`meta_written`) | 1360 (1338–1373) ms | **943** (924–965) ms |

Interleaved, five runs each after a cold first one, 2026-12-02, data in `data/2026-12-02/durability.jsonl`. The screen was locked, so the time is from the files, not the frames; the text shows after the last shard is written. The 2026-12-01 A/B, with frames, had the same step, no sync at all: text shown at 1966 → 1461 ms.

### Harness notes (2026-12-02)

- **A locked screen covers every window**, and macOS then draws none of them. So a run behind the lock screen has window, CPU and memory numbers but no frame timings. qperf logs the window's occlusion state, and run.py flags such runs (`occluded`) and warns.
- **No window animation.** On some opens macOS animates the window in, from a scaled stand-in about 0.9 to 1 times its size. The window server counts the stand-in as another window, further inside the screen edge, and winguard killed the app for it. Pinned windows now report `NSWindowAnimationBehaviorNone`.
- **`meta_written`**: the time of the run's last metadata write, from the files' times. A first open ends by writing every note's shard, so this times the first open behind a lock screen too.

## Not measured yet

- **Cold launch** (empty file cache): needs `sudo purge` before each run.
- **The folder page's list with 10,000 items**: reaching it needs a click that the two builds place differently. It goes with the devtools-driven scenarios.
- **Switching documents, search, opening a folder**: also devtools scripts, `bench` frame times, both tags built with `--features devtools` (`builds/<tag>/devtools`).

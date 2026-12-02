#!/usr/bin/env python3
"""Launch, open and input-response timing for Quiet builds (README.md).

    python3 tools/perf/launch/run.py --fixtures <dir> --out <dir> \
        --app 0.1.14=<bundle.app> --app 0.2.1=<bundle.app> [--runs 5] [--capture 400] scenario ...

Each run starts the app with qperf.dylib injected, its own library copy under $TMPDIR
(QUIET_MD_HOME) and its own log folder, waits the scenario's seconds and quits it. Builds
alternate run by run. Output: <out>/runs.jsonl (one line per run) and a summary table.
Times are ms since the process's exec (the kernel's start time).
"""
import argparse, json, os, re, shutil, signal, statistics, struct, subprocess, sys, tempfile, threading, time, zlib, ctypes
from pathlib import Path

HERE = Path(__file__).resolve().parent

# mode: 'first' copies the template for every run (the library seen for the first time by this
# build: index, migration, the guides on an empty one); 'warm' keeps one copy, opened once
# before the measured runs. open: a file in the library named on the command line.
SCENARIOS = {
    'launch-empty-first': dict(fixture='empty', mode='first', seconds=5),
    'launch-guides': dict(fixture='empty', mode='warm', seconds=5),
    'launch-1k': dict(fixture='notes-1k', mode='warm', seconds=5),
    'open-10k-first': dict(fixture='notes-10k', mode='first', seconds=15),
    'open-10k': dict(fixture='notes-10k', mode='warm', seconds=8),
    'open-normal': dict(fixture='normal', mode='warm', open='Normal.md', seconds=5),
    'open-100mb': dict(fixture='md-100mb', mode='warm', open='Big.md', seconds=45),
    # Input probes start this many ms after exec, then every interval.
    'type-normal': dict(fixture='normal', mode='warm', open='Normal.md', seconds=9,
                        probe=dict(QPERF_PROBE='type', QPERF_PROBE_START_MS=3000, QPERF_PROBE_INTERVAL_MS=120, QPERF_PROBE_COUNT=40)),
    'scroll-normal': dict(fixture='normal', mode='warm', open='Normal.md', seconds=9, capture=0,
                          probe=dict(QPERF_PROBE='scroll', QPERF_PROBE_START_MS=3000, QPERF_PROBE_INTERVAL_MS=4, QPERF_PROBE_COUNT=1000,
                                     QPERF_PROBE_DELTA=-6)),
    'launch-flat-10k': dict(fixture='flat-10k', mode='warm', seconds=8),
    # The sidebar's list: All notes (10,000 rows) expanded, wheel at 250 Hz.
    'scroll-list-sidebar': dict(fixture='flat-10k', mode='warm', seconds=10, capture=0,
                                probe=dict(QPERF_PROBE='scroll', QPERF_PROBE_START_MS=4000, QPERF_PROBE_INTERVAL_MS=4, QPERF_PROBE_COUNT=1000,
                                           QPERF_PROBE_DELTA=-6, QPERF_PROBE_X=0.08)),
    'respond-100mb': dict(fixture='md-100mb', mode='warm', open='Big.md', seconds=40,
                          probe=dict(QPERF_PROBE='scroll', QPERF_PROBE_START_MS=500, QPERF_PROBE_INTERVAL_MS=250, QPERF_PROBE_COUNT=140,
                                     QPERF_PROBE_DELTA=-40, QPERF_PROBE_ALTERNATE=1)),
}


class Violation(Exception):
    pass


class Usage:
    """proc_pid_rusage (rusage_info_v4): CPU, footprint and its lifetime peak."""
    def __init__(self):
        self.proc = ctypes.CDLL('/usr/lib/libproc.dylib')
        tb = (ctypes.c_uint32 * 2)()
        ctypes.CDLL('/usr/lib/libSystem.B.dylib').mach_timebase_info(ctypes.byref(tb))
        self.tick = tb[0] / tb[1] / 1e9

    def read(self, pid):
        v = (ctypes.c_uint64 * 64)()
        if self.proc.proc_pid_rusage(pid, 4, ctypes.byref(v)):
            return None
        return dict(at=time.monotonic(), cpu=(v[2] + v[3]) * self.tick, footprint=v[9] / 2**20, peak=v[30] / 2**20)


def tool(out, name, src, flags):
    exe = out / 'bin' / name
    if not exe.exists() or exe.stat().st_mtime < (HERE / src).stat().st_mtime:
        exe.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(['clang', '-O2', *flags, str(HERE / src), '-o', str(exe)], check=True)
    return exe


def png(path, w, h, rgb):
    rows = b''.join(b'\0' + rgb[y * w * 3:(y + 1) * w * 3] for y in range(h))
    chunk = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0))
                     + chunk(b'IDAT', zlib.compress(rows, 6)) + chunk(b'IEND', b''))


def parse(log):
    ev = dict(frames={}, probes=[])
    for line in log.read_text(errors='replace').splitlines():
        if not line.startswith('qperf '):
            continue
        kind, *kv = line[6:].split()
        d = dict(x.split('=', 1) for x in kv if '=' in x)
        if kind == 'start':
            ev['load'] = float(d['load'])
        elif kind == 'occlusion':
            ev['visible'] = d['visible'] == '1'
        elif kind == 'order':
            ev['order'] = float(d['t']); ev['fps'] = int(d['fps']); ev['scale'] = float(d['scale'])
        elif kind == 'commit':
            ev['frames'][int(d['n'])] = dict(commit=float(d['t']), layer=d['layer'])
        elif kind == 'presented':
            ev['frames'].setdefault(int(d['n']), {})['presented'] = float(d['t'])
        elif kind == 'done':
            f = ev['frames'].setdefault(int(d['n']), {})
            f['done'] = float(d['t'])
            if float(d['target']) >= 0: f['target'] = float(d['target'])
        elif kind == 'thumb':
            ev['frames'].setdefault(int(d['n']), {})['thumb'] = (int(d['w']), int(d['h']))
        elif kind == 'probe':
            ev['probes'].append(dict(i=int(d['i']), queued=float(d.get('queued', d['t'])), ran=float(d['t']), done=float(d.get('done', d['t']))))
    return ev


def shown_at(f, period):
    """When a frame reached the display: Metal's presentedTime when it gives one (it does for
    frames shown while the display link runs steadily, e.g. scrolling). Otherwise the display
    link's target time for it, or the first refresh after the GPU finished if that was later;
    while scrolling, presentedTime was 0-2 refreshes after that target (mostly one: 7 ms at
    144 Hz). A frame without a target: when the GPU finished it."""
    if 'presented' in f:
        return f['presented']
    if 'done' not in f:
        return None
    if 'target' not in f:
        return f['done']
    late = f['done'] - f['target']
    return f['target'] if late <= 0 else f['target'] + period * -(-late // period)


def on_glass(frames, ns, i, period=1000 / 60):
    for n in ns[i:]:
        t = shown_at(frames[n], period)
        if t is not None:
            return t
    return None


def analyse(ev, work, diff_exe, keep_png):
    fr = ev['frames']
    res = dict(load=ev.get('load'), order=ev.get('order'), fps=ev.get('fps'), frames=len(fr))
    if not fr:
        return res
    ns = sorted(n for n in fr if 'commit' in fr[n])
    main_layer = fr[ns[-1]]['layer']
    ns = [n for n in ns if fr[n]['layer'] == main_layer]
    res['first_commit'] = fr[ns[0]]['commit']
    period = 1000 / (ev.get('fps') or 60)
    res['first_present'] = on_glass(fr, ns, 0, period)
    thumbs = [n for n in ns if 'thumb' in fr[n] and (work / f'f{n:05d}.rgb').exists()]
    if thumbs:
        w, h = fr[thumbs[-1]]['thumb']
        thumbs = [n for n in thumbs if fr[n]['thumb'] == (w, h)]
        out = subprocess.run([diff_exe, str(w), str(h), str(work / f'f{thumbs[-1]:05d}.rgb'),
                              *[str(work / f'f{n:05d}.rgb') for n in thumbs]], capture_output=True, text=True, check=True).stdout.split('\n')
        rows = [tuple(map(float, l.split())) for l in out if l.strip()]
        to_ref = {n: r[0] for n, r in zip(thumbs, rows)}
        to_prev = {n: r[1] for n, r in zip(thumbs, rows)}
        # Content: the first frame from which every later frame looks like the last one
        # (under 0.3% of pixels differ: a caret blink, a counter).
        content = thumbs[-1]
        for n in reversed(thumbs):
            if to_ref[n] < 0.003:
                content = n
            else:
                break
        res['content'] = on_glass(fr, ns, ns.index(content), period)
        res['content_frame'] = content
        res['captured'] = len(thumbs)
        if keep_png:
            for label, n in (('first', thumbs[0]), ('content', content), ('last', thumbs[-1])):
                png(work / f'{label}.png', w, h, (work / f'f{n:05d}.rgb').read_bytes())
        # Input probes: the first frame after the event ran that changed (4+ pixels at 1/4 scale).
        if ev['probes'] and thumbs:
            lat = []
            for p in ev['probes']:
                hit = next((n for n in thumbs if fr[n]['commit'] >= p['ran'] and to_prev[n] * w * h >= 4), None)
                g = on_glass(fr, ns, ns.index(hit), period) if hit else None
                lat.append(dict(i=p['i'], queued=p['queued'], wait=round(p['ran'] - p['queued'], 2),
                                to_glass=round(g - p['queued'], 2) if g else None))
            res['probe_latency'] = lat
    if ev['probes'] and not thumbs:
        # Continuous scrolling: frames on glass while the events came, against the display's rate.
        p0, p1 = ev['probes'][0]['queued'], ev['probes'][-1]['queued']
        period = 1000 / (ev.get('fps') or 60)
        # Only frames Metal says were on the display; one it rendered but never showed is dropped.
        shown = sorted(fr[n]['presented'] for n in ns if 'presented' in fr[n] and p0 + 30 <= fr[n]['presented'] <= p1)
        unshown = [n for n in ns if 'presented' not in fr[n] and 'done' in fr[n] and p0 + 30 <= fr[n]['done'] <= p1]
        gaps = [b - a for a, b in zip(shown, shown[1:])]
        late = [n for n in ns if 'target' in fr[n] and fr[n]['done'] > fr[n]['target'] and p0 + 30 <= fr[n]['done'] <= p1]
        res['scroll'] = dict(seconds=round((p1 - p0 - 30) / 1000, 3), presented=len(shown), refresh_hz=ev.get('fps'),
                             expected=int((p1 - p0 - 30) / period),
                             missed=sum(max(0, round(g / period) - 1) for g in gaps),
                             gap_p50=round(statistics.median(gaps), 2) if gaps else None,
                             gap_max=round(max(gaps), 2) if gaps else None,
                             late=len(late), unshown=len(unshown),
                             wait_p50=round(statistics.median(p['ran'] - p['queued'] for p in ev['probes']), 2),
                             wait_max=round(max(p['ran'] - p['queued'] for p in ev['probes']), 2))
    return res


def prefs(lib, version):
    q = lib / '.quiet'
    q.mkdir(parents=True, exist_ok=True)
    p = q / 'preferences.json'
    d = json.loads(p.read_text()) if p.exists() else {}
    d.update(english=True, auto_update=False, seen_version=version)
    p.write_text(json.dumps(d))


def one(args, label, app, name, sc, lib, work, tools, usage, keep_png):
    work.mkdir(parents=True, exist_ok=True)
    exe = Path(app.rsplit('@', 1)[0]) / 'Contents/MacOS/quiet_md'
    env = {k: v for k, v in os.environ.items() if not k.startswith(('FDL_', 'QPERF_', 'QUIET_'))}
    capture = sc.get('capture', args.capture)
    env.update(QUIET_MD_HOME=str(lib), QUIET_NO_TELEMETRY='1', DO_NOT_TRACK='1', QUIET_MD_LOG_DIR=str(work / 'logs'),
               QPERF_LOG=str(work / 'qperf.log'), QPERF_DIR=str(work), QPERF_CAPTURE=str(capture),
               DYLD_INSERT_LIBRARIES=str(tools['dylib']), QPERF_FRONT='1')
    park = app.rsplit('@', 1)[1] if '@' in app else args.park
    if park != 'edge':
        env['QPERF_PARK'] = park
    env.update({k: str(v) for k, v in sc.get('probe', {}).items()})
    if args.allocs:
        env['QPERF_ALLOCS'] = '1'
    if args.malloc_stacks:
        env['MallocStackLogging'] = '1'
    argv = [str(exe), '-ApplePersistenceIgnoreState', 'YES', *args.arg] + ([str(lib / sc['open'])] if sc.get('open') else [])
    with (work / 'app.out').open('w') as out:
        p = subprocess.Popen(argv, env=env, stdout=out, stderr=out)
    seen = {}
    guard = subprocess.Popen([tools['winguard'], str(p.pid), str((args.seconds or sc['seconds']) + 15)], stdout=subprocess.PIPE, text=True)
    def watch():
        for line in guard.stdout:
            word, *v = line.split()
            if word == 'window':
                seen['window_epoch'] = float(v[0]); seen['bounds'] = [float(x) for x in v[1:]]
            elif word == 'violation':
                seen['violation'] = [float(x) for x in v]
    t = threading.Thread(target=watch); t.start()
    sampler = None
    if args.sample:
        # A call-stack profile (macOS `sample`, 1 ms interval) from launch or from --sample-at seconds
        # after it: use a build with symbols.
        def start_sampler():
            nonlocal sampler
            if args.sample_at: time.sleep(args.sample_at)
            if p.poll() is None:
                sampler = subprocess.Popen(['sample', str(p.pid), str(args.sample), '1', '-mayDie', '-file', str(work / 'sample.txt')],
                                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        threading.Thread(target=start_sampler, daemon=True).start()
    samples = []
    end = time.monotonic() + (args.seconds or sc['seconds'])
    while time.monotonic() < end and p.poll() is None:
        u = usage.read(p.pid)
        if u: samples.append(u)
        time.sleep(0.25)
    final = usage.read(p.pid)
    if args.malloc_stacks and p.poll() is None:
        # Live heap by allocating stack (MallocStackLogging): what holds the memory, by code path.
        with (work / 'malloc_history.txt').open('w') as f:
            subprocess.run(['malloc_history', str(p.pid), '-allBySize'], stdout=f, stderr=subprocess.DEVNULL)
    if args.footprint and p.poll() is None:
        # The memory by category (macOS `footprint`) just before the app quits.
        with (work / 'footprint.txt').open('w') as f:
            subprocess.run(['footprint', '-p', str(p.pid)], stdout=f, stderr=subprocess.DEVNULL)
    p.send_signal(signal.SIGTERM)
    try: p.wait(timeout=10)
    except subprocess.TimeoutExpired: p.kill(); p.wait()
    guard.wait(); t.join()
    if sampler: sampler.wait()
    if 'violation' in seen:
        raise Violation(f'{label} {name}: a window showed at {seen["violation"]} (x y w h), outside the outer screen edges; app killed')
    ev = parse(work / 'qperf.log')
    res = dict(build=label, scenario=name, **analyse(ev, work, tools['thumbdiff'], keep_png))
    start = None
    for line in (work / 'qperf.log').read_text().splitlines():
        if line.startswith('qperf start'):
            start = float(re.search(r'epoch=([\d.]+)', line).group(1))
    if ev.get('visible') is False:
        # Covered when the run ended (the screen locked, most often): nothing was drawn to time.
        res['occluded'] = True
        print(f'warning: {label} {name}: the window was covered (screen locked?): no frame timings', file=sys.stderr)
    meta = [f.stat().st_mtime for f in (lib / '.quiet' / 'meta').rglob('*') if f.is_file()] if (lib / '.quiet' / 'meta').is_dir() else []
    if start and meta and max(meta) > start:
        # The last metadata write of the run (a first open ends by writing every note's shard):
        # timed from the files, so it holds behind a lock screen too.
        res['meta_written'] = round((max(meta) - start) * 1e3, 2)
    if start and 'window_epoch' in seen:
        res['window'] = round((seen['window_epoch'] - start) * 1e3, 2)
        res['bounds'] = seen['bounds']
    if final:
        # Read-back buffers stay in the app's graphics footprint (Metal keeps what was freed), and more
        # of them in a build that draws more frames: memory counts only from runs without them.
        suffix = '' if capture == 0 else '_with_readback'
        res['footprint_mib' + suffix] = round(final['footprint'], 1)
        res['peak_mib' + suffix] = round(final['peak'], 1)
        idle = [s for s in samples if s['at'] >= final['at'] - args.idle_seconds]
        if idle and final['at'] > idle[0]['at']:
            res['idle_cpu_pct'] = round(100 * (final['cpu'] - idle[0]['cpu']) / (final['at'] - idle[0]['at']), 2)
        res['cpu_s'] = round(final['cpu'], 3)
    for f in work.glob('f*.rgb'):
        f.unlink()
    return res


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--app', action='append', required=True, help='label=path/to/bundle.app[@edge|@sliver] (a placement per build, for comparing them)')
    ap.add_argument('--fixtures', type=Path, required=True)
    ap.add_argument('--out', type=Path, required=True)
    ap.add_argument('--runs', type=int, default=5)
    ap.add_argument('--capture', type=int, default=400, help='frames to read back per run (0: timing only)')
    ap.add_argument('--idle-seconds', type=float, default=3, help='CPU is averaged over the last seconds of each run')
    ap.add_argument('--pause', type=float, default=1.5, help='seconds between runs')
    ap.add_argument('--park', choices=['edge', 'sliver'], default='sliver', help='sliver (default): past the outer edge, 24 pt showing; edge: the whole window against it')
    ap.add_argument('--sample', type=int, default=0, help='seconds of `sample` profile, to <run>/sample.txt')
    ap.add_argument('--sample-at', type=float, default=0, help='start the profile this many seconds after launch')
    ap.add_argument('--seconds', type=float, default=0, help='run each scenario this long instead of its own time')
    ap.add_argument('--footprint', action='store_true', help='save `footprint -p` at the end of each run to <run>/footprint.txt')
    ap.add_argument('--allocs', action='store_true', help='log Metal textures and buffers of 1 MB or more with their stacks (qperf alloc lines)')
    ap.add_argument('--malloc-stacks', action='store_true', help='MallocStackLogging, and `malloc_history -allBySize` at the end to <run>/malloc_history.txt')
    ap.add_argument('--arg', action='append', default=[], help='an extra argument for the app (repeatable), e.g. a -Default value for this process only')
    ap.add_argument('--check', action='store_true', help='launch the first build once on an empty library and print where its window is')
    ap.add_argument('scenarios', nargs='*', choices=sorted(SCENARIOS))
    args = ap.parse_args()
    apps = [a.split('=', 1) for a in args.app]
    args.out.mkdir(parents=True, exist_ok=True)
    tools = dict(dylib=tool(args.out, 'qperf.dylib', 'qperf.m', ['-dynamiclib', '-fobjc-arc', '-framework', 'Cocoa', '-framework', 'Metal', '-framework', 'QuartzCore', '-framework', 'IOSurface']),
                 winguard=tool(args.out, 'winguard', 'winguard.m', ['-fobjc-arc', '-framework', 'Cocoa']),
                 thumbdiff=tool(args.out, 'thumbdiff', 'thumbdiff.c', []))
    usage = Usage()
    results = args.out / 'runs.jsonl'
    scratch = Path(tempfile.mkdtemp(prefix='quiet-perf-'))  # under $TMPDIR: the apps keep their local data in it too
    try:
        if args.check or not args.scenarios:
            label, app = apps[0]
            lib = scratch / 'check' / 'lib'; lib.mkdir(parents=True); prefs(lib, label)
            r = one(args, label, app, 'check', dict(fixture='empty', mode='first', seconds=4, capture=0), lib, args.out / 'check', tools, usage, False)
            print('check', label, 'window server bounds (x y w h):', r.get('bounds'), 'shown at', r.get('window'), 'ms')
            return
        for name in args.scenarios:
            sc = SCENARIOS[name]
            template = args.fixtures / sc['fixture']
            libs = {}
            for label, app in apps:
                if sc['mode'] == 'warm':
                    lib = scratch / f'{name}-{label}' / 'lib'
                    shutil.copytree(template, lib, symlinks=True)
                    prefs(lib, label)
                    libs[label] = lib
                    one(args, label, app, name, sc, lib, args.out / name / label / 'warmup', tools, usage, True)
                    time.sleep(args.pause)
            for i in range(args.runs):
                for label, app in apps:
                    if sc['mode'] == 'first':
                        lib = scratch / f'{name}-{label}-{i}' / 'lib'
                        shutil.copytree(template, lib, symlinks=True)
                        prefs(lib, label)
                    else:
                        lib = libs[label]
                    r = one(args, label, app, name, sc, lib, args.out / name / label / str(i), tools, usage, i == 0)
                    r['run'] = i
                    with results.open('a') as f:
                        f.write(json.dumps(r) + '\n')
                    brief = {k: r.get(k) for k in ('window', 'first_present', 'content', 'meta_written', 'footprint_mib', 'idle_cpu_pct')}
                    print(name, label, i, json.dumps(brief), flush=True)
                    if sc['mode'] == 'first':
                        shutil.rmtree(lib.parent, ignore_errors=True)
                    time.sleep(args.pause)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


if __name__ == '__main__':
    main()

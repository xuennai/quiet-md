// qperf: frame and input timing injected into any Quiet build (DYLD_INSERT_LIBRARIES), so
// release builds of every version are measured the same way without devtools. See README.md.
//
// Times are milliseconds since the process started (the kernel's exec time), written as
// lines `qperf <event> t=<ms> ...` to $QPERF_LOG:
//   order      the first window ordered on screen
//   commit     a frame handed to the GPU (presentDrawable:)
//   presented  that frame's presentedTime: when it reached the display (Metal's own clock)
//   thumb      a downscaled copy of that frame, written to $QPERF_DIR (with QPERF_CAPTURE=<max frames>)
//   probe      an input event sent (QPERF_PROBE=scroll|type), when it was queued and when the
//              main thread ran it: a busy main thread delays it as it would the user's input.
// Build: clang -dynamiclib -fobjc-arc -framework Cocoa -framework Metal -framework QuartzCore qperf.m -o qperf.dylib
#import <Cocoa/Cocoa.h>
#import <Metal/Metal.h>
#import <QuartzCore/QuartzCore.h>
#import <objc/runtime.h>
#import <mach/mach_time.h>
#import <sys/sysctl.h>
#import <fcntl.h>
#import <unistd.h>

static int logfd = -1;
static double start_epoch, mach_to_epoch, tick_s;
static int capture_max, captured, scale = 4;
static NSString *dir;
static dispatch_queue_t writer;
static long frames;

static double epoch_now(void) { struct timeval tv; gettimeofday(&tv, NULL); return tv.tv_sec + tv.tv_usec / 1e6; }
static double mach_s(void) { return mach_absolute_time() * tick_s; }
/// ms since exec for a mach-clock time in seconds (CACurrentMediaTime, presentedTime).
static double rel(double m) { return (m + mach_to_epoch - start_epoch) * 1e3; }
static double now_rel(void) { return rel(mach_s()); }

static void emit(NSString *line) {
    if (logfd < 0) return;
    NSData *d = [[line stringByAppendingString:@"\n"] dataUsingEncoding:NSUTF8StringEncoding];
    write(logfd, d.bytes, d.length);
}

static NSWindow *main_window(void) {
    NSWindow *best = nil;
    for (NSWindow *w in NSApp.windows)
        if (w.isVisible && w.frame.size.width > 300 && (!best || w.frame.size.width * w.frame.size.height > best.frame.size.width * best.frame.size.height)) best = w;
    return best;
}

// MARK: frames

static void capture(id<MTLCommandBuffer> cb, id<CAMetalDrawable> drawable, long n) {
    id<MTLTexture> tex = drawable.texture;
    if (tex.framebufferOnly || tex.pixelFormat != MTLPixelFormatBGRA8Unorm) {
        emit([NSString stringWithFormat:@"qperf nocapture n=%ld fbonly=%d fmt=%lu", n, tex.framebufferOnly, (unsigned long)tex.pixelFormat]);
        return;
    }
    NSUInteger w = tex.width, h = tex.height;
    id<MTLBuffer> buf = [cb.device newBufferWithLength:w * h * 4 options:MTLResourceStorageModeShared];
    id<MTLBlitCommandEncoder> blit = [cb blitCommandEncoder];
    [blit copyFromTexture:tex sourceSlice:0 sourceLevel:0 sourceOrigin:MTLOriginMake(0, 0, 0) sourceSize:MTLSizeMake(w, h, 1)
                 toBuffer:buf destinationOffset:0 destinationBytesPerRow:w * 4 destinationBytesPerImage:w * h * 4];
    [blit endEncoding];
    [cb addCompletedHandler:^(id<MTLCommandBuffer> _) {
        dispatch_async(writer, ^{
            NSUInteger ow = w / scale, oh = h / scale;
            NSMutableData *out = [NSMutableData dataWithLength:ow * oh * 3];
            const uint8_t *src = buf.contents; uint8_t *dst = out.mutableBytes;
            for (NSUInteger y = 0; y < oh; y++)
                for (NSUInteger x = 0; x < ow; x++) {
                    const uint8_t *p = src + ((y * scale) * w + x * scale) * 4;
                    uint8_t *q = dst + (y * ow + x) * 3;
                    q[0] = p[2]; q[1] = p[1]; q[2] = p[0];
                }
            NSString *file = [dir stringByAppendingPathComponent:[NSString stringWithFormat:@"f%05ld.rgb", n]];
            [out writeToFile:file atomically:NO];
            emit([NSString stringWithFormat:@"qperf thumb n=%ld w=%lu h=%lu", n, (unsigned long)ow, (unsigned long)oh]);
        });
    }];
}

static char target_key;

/// Remembers each display-link drawable's target presentation time.
static void hook_display_link(void) {
    Class cls = NSClassFromString(@"CAMetalDisplayLinkUpdate");
    SEL sel = @selector(drawable);
    Method m = cls ? class_getInstanceMethod(cls, sel) : NULL;
    if (!m) return;
    typedef id (*Fn)(id, SEL);
    Fn orig = (Fn)method_getImplementation(m);
    method_setImplementation(m, imp_implementationWithBlock(^id(id self) {
        id d = orig(self, sel);
        if (d) objc_setAssociatedObject(d, &target_key, @([self targetPresentationTimestamp]), OBJC_ASSOCIATION_RETAIN);
        return d;
    }));
}

static void on_present(id<MTLCommandBuffer> cb, id<CAMetalDrawable> drawable) {
    long n = ++frames;
    id<MTLTexture> tex = drawable.texture;
    emit([NSString stringWithFormat:@"qperf commit n=%ld t=%.2f w=%lu h=%lu layer=%p", n, now_rel(), (unsigned long)tex.width, (unsigned long)tex.height, drawable.layer]);
    // Drawables a CAMetalDisplayLink hands out report no presentedTime (always 0 here), so the
    // frame's time is when the GPU finished it (`done`), and the display link's target time for it
    // (`target`) when it came from one: it is on the display at the first refresh after both.
    NSNumber *target = objc_getAssociatedObject(drawable, &target_key);
    [cb addCompletedHandler:^(id<MTLCommandBuffer> c) {
        emit([NSString stringWithFormat:@"qperf done n=%ld t=%.2f target=%.2f", n, rel(c.GPUEndTime), target ? rel(target.doubleValue) : -1]);
    }];
    [drawable addPresentedHandler:^(id<MTLDrawable> d) {
        double p = d.presentedTime;
        emit(p > 0 ? [NSString stringWithFormat:@"qperf presented n=%ld t=%.2f", n, rel(p)]
                   : [NSString stringWithFormat:@"qperf unpresented n=%ld", n]);
    }];
    if (captured < capture_max) { captured++; capture(cb, drawable, n); }
}

static NSMutableSet *hooked;
static void hook_command_buffer(Class cls) {
    if (!cls || [hooked containsObject:cls]) return;
    [hooked addObject:cls];
    SEL sel = @selector(presentDrawable:);
    Method m = class_getInstanceMethod(cls, sel);
    if (!m) return;
    typedef void (*Fn)(id, SEL, id);
    Fn orig = (Fn)method_getImplementation(m);
    IMP imp = imp_implementationWithBlock(^(id self, id drawable) {
        if ([drawable conformsToProtocol:@protocol(CAMetalDrawable)]) on_present(self, drawable);
        orig(self, sel, drawable);
    });
    class_replaceMethod(cls, sel, imp, method_getTypeEncoding(m));
}

/// QPERF_ALLOCS: logs every texture and buffer of 1 MB or more the app makes on its Metal device,
/// with the caller's stack (`alloc`), to see what the graphics footprint is made of.
static void log_alloc(NSString *what, double mb) {
    if (mb < 1) return;
    NSArray *stack = [NSThread callStackSymbols];
    NSMutableArray *frames = [NSMutableArray array];
    for (NSUInteger i = 2; i < MIN(stack.count, 14); i++) {
        NSString *f = stack[i];
        NSRange r = [f rangeOfString:@"0x"]; NSString *sym = r.location == NSNotFound ? f : [f substringFromIndex:r.location];
        NSRange sp = [sym rangeOfString:@" "]; if (sp.location != NSNotFound) sym = [sym substringFromIndex:sp.location + 1];
        [frames addObject:sym];
    }
    emit([NSString stringWithFormat:@"qperf alloc t=%.2f mb=%.1f %@ stack=%@", now_rel(), mb, what, [frames componentsJoinedByString:@" | "]]);
}
/// QPERF_ALLOCS also logs every IOSurface made in the process, whoever makes it (window
/// backing stores, layers the system draws for views), by interposing IOSurfaceCreate.
#import <IOSurface/IOSurface.h>
static IOSurfaceRef qperf_IOSurfaceCreate(CFDictionaryRef props) {
    IOSurfaceRef s = IOSurfaceCreate(props);
    if (s && getenv("QPERF_ALLOCS"))
        log_alloc([NSString stringWithFormat:@"iosurface %zux%zu fmt=%x", IOSurfaceGetWidth(s), IOSurfaceGetHeight(s), (unsigned)IOSurfaceGetPixelFormat(s)],
                  IOSurfaceGetAllocSize(s) / 1048576.0);
    return s;
}
__attribute__((used, section("__DATA,__interpose"))) static struct { const void *replacement, *original; } qperf_interpose[] = {
    {(const void *)qperf_IOSurfaceCreate, (const void *)IOSurfaceCreate},
};

static void hook_device(id<MTLDevice> dev) {
    static BOOL done; if (done || !getenv("QPERF_ALLOCS")) return; done = YES;
    Class cls = [(NSObject *)dev class];
    { SEL sel = @selector(newTextureWithDescriptor:); Method m = class_getInstanceMethod(cls, sel);
      typedef id (*Fn)(id, SEL, MTLTextureDescriptor *); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^id(id self, MTLTextureDescriptor *d) {
          id t = orig(self, sel, d);
          if (d.storageMode != MTLStorageModeMemoryless)
              log_alloc([NSString stringWithFormat:@"texture %lux%lu fmt=%lu samples=%lu storage=%lu", (unsigned long)d.width, (unsigned long)d.height,
                         (unsigned long)d.pixelFormat, (unsigned long)d.sampleCount, (unsigned long)d.storageMode], [t allocatedSize] / 1048576.0);
          return t; })); }
    { SEL sel = @selector(newBufferWithLength:options:); Method m = class_getInstanceMethod(cls, sel);
      typedef id (*Fn)(id, SEL, NSUInteger, MTLResourceOptions); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^id(id self, NSUInteger len, MTLResourceOptions o) {
          id b = orig(self, sel, len, o);
          log_alloc([NSString stringWithFormat:@"buffer options=%lu", (unsigned long)o], len / 1048576.0);
          return b; })); }
    { SEL sel = @selector(newBufferWithBytes:length:options:); Method m = class_getInstanceMethod(cls, sel);
      typedef id (*Fn)(id, SEL, const void *, NSUInteger, MTLResourceOptions); Fn orig = (Fn)method_getImplementation(m);
      if (m) method_setImplementation(m, imp_implementationWithBlock(^id(id self, const void *p, NSUInteger len, MTLResourceOptions o) {
          log_alloc(@"buffer with bytes", len / 1048576.0);
          return orig(self, sel, p, len, o); })); }
    { SEL sel = @selector(newTextureWithDescriptor:iosurface:plane:); Method m = class_getInstanceMethod(cls, sel);
      typedef id (*Fn)(id, SEL, MTLTextureDescriptor *, IOSurfaceRef, NSUInteger); Fn orig = (Fn)method_getImplementation(m);
      if (m) method_setImplementation(m, imp_implementationWithBlock(^id(id self, MTLTextureDescriptor *d, IOSurfaceRef io, NSUInteger pl) {
          log_alloc([NSString stringWithFormat:@"iosurface texture %lux%lu", (unsigned long)d.width, (unsigned long)d.height], d.width * d.height * 4 / 1048576.0);
          return orig(self, sel, d, io, pl); })); }
    { SEL sel = @selector(newHeapWithDescriptor:); Method m = class_getInstanceMethod(cls, sel);
      typedef id (*Fn)(id, SEL, MTLHeapDescriptor *); Fn orig = (Fn)method_getImplementation(m);
      if (m) method_setImplementation(m, imp_implementationWithBlock(^id(id self, MTLHeapDescriptor *d) {
          log_alloc(@"heap", d.size / 1048576.0);
          return orig(self, sel, d); })); }
}

/// GPUI sets a layer's pixel format when it makes it: the moment to make its frames readable
/// and to hook the command buffer classes this device hands out.
static void hook_layer(void) {
    SEL sel = @selector(setPixelFormat:);
    Method m = class_getInstanceMethod([CAMetalLayer class], sel);
    typedef void (*Fn)(id, SEL, MTLPixelFormat);
    Fn orig = (Fn)method_getImplementation(m);
    method_setImplementation(m, imp_implementationWithBlock(^(CAMetalLayer *self, MTLPixelFormat f) {
        orig(self, sel, f);
        if (capture_max > 0) self.framebufferOnly = NO;
        id<MTLDevice> dev = self.device ?: MTLCreateSystemDefaultDevice();
        hook_device(dev);
        id<MTLCommandQueue> q = [dev newCommandQueue];
        hook_command_buffer([[q commandBuffer] class]);
        hook_command_buffer([[q commandBufferWithUnretainedReferences] class]);
    }));
}

/// QPERF_FRONT: a test window never shows in the middle of the user's screens. Its frame is
/// pinned, whatever the app asks for (placing, restoring, centring, resizing), to the outer edge:
/// the top right of the rightmost display, or the top left of the leftmost if it fits only there.
/// It floats over the windows there without the app being activated: a covered window's frames
/// never reach the display, and it takes no keys from the user. The harness (winguard) checks the
/// window server's own bounds and kills the app if a window is anywhere else.
static BOOL pinning;
static BOOL pinned_kind(NSWindow *w) { return pinning && (w.styleMask & NSWindowStyleMaskTitled) && ![w isKindOfClass:[NSPanel class]]; }
static NSRect slot(NSSize size) {
    NSScreen *right = nil, *left = nil;
    for (NSScreen *s in NSScreen.screens) {
        if (!right || NSMaxX(s.frame) > NSMaxX(right.frame)) right = s;
        if (!left || NSMinX(s.frame) < NSMinX(left.frame)) left = s;
    }
    // QPERF_PARK=sliver: as devtools parks scripted windows (src/devtools.rs, park_candidates):
    // past the leftmost display's left edge with 24 pt showing, centred vertically. Enough of it
    // is on screen that it is not occluded and keeps drawing.
    if (getenv("QPERF_PARK") && !strcmp(getenv("QPERF_PARK"), "sliver")) {
        NSRect f = left.frame;
        return NSMakeRect(NSMinX(f) - size.width + 24, NSMinY(f) + (f.size.height - size.height) / 2, size.width, size.height);
    }
    NSRect r = right.visibleFrame, l = left.visibleFrame;
    if (r.size.width >= size.width && r.size.height >= size.height)
        return NSMakeRect(NSMaxX(r) - size.width, NSMaxY(r) - size.height, size.width, size.height);
    if (l.size.width >= size.width && l.size.height >= size.height)
        return NSMakeRect(NSMinX(l), NSMaxY(l) - size.height, size.width, size.height);
    size.width = MIN(size.width, l.size.width); size.height = MIN(size.height, l.size.height);
    return NSMakeRect(NSMinX(l), NSMaxY(l) - size.height, size.width, size.height);
}

static void hook_frames(void) {
    Class W = [NSWindow class];
    { SEL sel = @selector(constrainFrameRect:toScreen:); Method m = class_getInstanceMethod(W, sel);
      typedef NSRect (*Fn)(id, SEL, NSRect, NSScreen *); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^NSRect(NSWindow *self, NSRect f, NSScreen *s) {
          return pinned_kind(self) ? slot(f.size) : orig(self, sel, f, s); })); }
    { SEL sel = @selector(setFrame:display:); Method m = class_getInstanceMethod(W, sel);
      typedef void (*Fn)(id, SEL, NSRect, BOOL); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^(NSWindow *self, NSRect f, BOOL d) {
          orig(self, sel, pinned_kind(self) ? slot(f.size) : f, d); })); }
    { SEL sel = @selector(setFrame:display:animate:); Method m = class_getInstanceMethod(W, sel);
      typedef void (*Fn)(id, SEL, NSRect, BOOL, BOOL); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^(NSWindow *self, NSRect f, BOOL d, BOOL a) {
          orig(self, sel, pinned_kind(self) ? slot(f.size) : f, d, NO); })); }
    { SEL sel = @selector(setFrameOrigin:); Method m = class_getInstanceMethod(W, sel);
      typedef void (*Fn)(id, SEL, NSPoint); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^(NSWindow *self, NSPoint p) {
          orig(self, sel, pinned_kind(self) ? slot(self.frame.size).origin : p); })); }
    { SEL sel = @selector(setFrameTopLeftPoint:); Method m = class_getInstanceMethod(W, sel);
      typedef void (*Fn)(id, SEL, NSPoint); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^(NSWindow *self, NSPoint p) {
          if (pinned_kind(self)) { NSRect s = slot(self.frame.size); p = NSMakePoint(s.origin.x, NSMaxY(s)); }
          orig(self, sel, p); })); }
    // No open or close animation: its scaled stand-in (0.9 to 1 of the size) is another window
    // to the window server, and further inside the screen edge than the window.
    { SEL sel = @selector(animationBehavior); Method m = class_getInstanceMethod(W, sel);
      typedef NSWindowAnimationBehavior (*Fn)(id, SEL); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^NSWindowAnimationBehavior(NSWindow *self) {
          return pinned_kind(self) ? NSWindowAnimationBehaviorNone : orig(self, sel); })); }
    { SEL sel = @selector(center); Method m = class_getInstanceMethod(W, sel);
      typedef void (*Fn)(id, SEL); Fn orig = (Fn)method_getImplementation(m);
      method_setImplementation(m, imp_implementationWithBlock(^(NSWindow *self) {
          if (pinned_kind(self)) [self setFrame:slot(self.frame.size) display:NO]; else orig(self, sel); })); }
}

static void hook_order(void) {
    SEL sel = @selector(orderWindow:relativeTo:);
    Method m = class_getInstanceMethod([NSWindow class], sel);
    typedef void (*Fn)(id, SEL, NSWindowOrderingMode, NSInteger);
    Fn orig = (Fn)method_getImplementation(m);
    static BOOL seen;
    method_setImplementation(m, imp_implementationWithBlock(^(NSWindow *self, NSWindowOrderingMode mode, NSInteger other) {
        if (mode != NSWindowOut && pinned_kind(self)) {
            [self setFrame:self.frame display:NO];  // pinned by the hook above
            self.level = NSFloatingWindowLevel;
        }
        orig(self, sel, mode, other);
        if (!seen && mode != NSWindowOut && self.frame.size.width > 300) {
            seen = YES;
            NSScreen *s = self.screen;
            // A window macOS counts as covered (behind the lock screen, say) is not drawn: no
            // frames to time. Logged at the start and on every change, for run.py to flag the run.
            NSWindow *w = self;
            void (^log)(void) = ^{ emit([NSString stringWithFormat:@"qperf occlusion t=%.2f visible=%d", now_rel(),
                                         (int)!!(w.occlusionState & NSWindowOcclusionStateVisible)]); };
            [NSNotificationCenter.defaultCenter addObserverForName:NSWindowDidChangeOcclusionStateNotification object:w queue:nil
                                                        usingBlock:^(NSNotification *n) { log(); }];
            dispatch_async(dispatch_get_main_queue(), log);
            emit([NSString stringWithFormat:@"qperf order t=%.2f w=%.0f h=%.0f x=%.0f y=%.0f scale=%.1f fps=%ld", now_rel(), self.frame.size.width,
                  self.frame.size.height, self.frame.origin.x, self.frame.origin.y, s.backingScaleFactor, (long)s.maximumFramesPerSecond]);
        }
    }));
}

// MARK: input probes

static double env_num(const char *k, double d) { const char *v = getenv(k); return v ? atof(v) : d; }

static void send_probe(NSString *kind, long i, double queued) {
    NSWindow *w = main_window();
    double ran = now_rel();
    if (!w) { emit([NSString stringWithFormat:@"qperf probe i=%ld kind=%@ nowindow=1 t=%.2f", i, kind, ran]); return; }
    NSRect f = w.frame;
    double fx = env_num("QPERF_PROBE_X", 0.6), fy = env_num("QPERF_PROBE_Y", 0.5);
    CGFloat top = NSMaxY(NSScreen.screens.firstObject.frame);
    if ([kind isEqualToString:@"type"]) {
        NSPoint loc = NSMakePoint(f.size.width * fx, f.size.height * (1 - fy));
        for (NSNumber *t in @[@(NSEventTypeKeyDown), @(NSEventTypeKeyUp)]) {
            NSEvent *e = [NSEvent keyEventWithType:t.unsignedIntegerValue location:loc modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime
                                      windowNumber:w.windowNumber context:nil characters:@"x" charactersIgnoringModifiers:@"x" isARepeat:NO keyCode:7];
            [w sendEvent:e];
        }
    } else {
        // GPUI scrolls what is under the pointer as it last saw it: move it there first, as a
        // real pointer resting over the window would be.
        // Mouse events go straight to the view under the point, as devtools sends them:
        // -[NSWindow sendEvent:] drops them unless the window is key, and it must not take focus.
        NSPoint loc = NSMakePoint(f.size.width * fx, f.size.height * (1 - fy));
        NSView *root = w.contentView, *view = [root hitTest:[root.superview convertPoint:loc fromView:nil]] ?: root;
        [view mouseMoved:[NSEvent mouseEventWithType:NSEventTypeMouseMoved location:loc modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime
                                        windowNumber:w.windowNumber context:nil eventNumber:0 clickCount:0 pressure:0]];
        int32_t dy = (int32_t)env_num("QPERF_PROBE_DELTA", -40);
        if (getenv("QPERF_PROBE_ALTERNATE") && i % 2) dy = -dy;
        CGEventRef ce = CGEventCreateScrollWheelEvent2(NULL, kCGScrollEventUnitPixel, 1, dy, 0, 0);
        // An NSEvent made from a CGEvent has no window, and reports the CGEvent's location
        // (flipped) as its locationInWindow: give it the point in the window's coordinates.
        CGEventSetLocation(ce, CGPointMake(loc.x, top - loc.y));
        if (getenv("QPERF_PROBE_CONTINUOUS")) CGEventSetIntegerValueField(ce, kCGScrollWheelEventIsContinuous, 1);
        CGEventSetIntegerValueField(ce, kCGMouseEventWindowUnderMousePointer, w.windowNumber);
        CGEventSetIntegerValueField(ce, kCGMouseEventWindowUnderMousePointerThatCanHandleThisEvent, w.windowNumber);
        NSEvent *e = [NSEvent eventWithCGEvent:ce];
        CFRelease(ce);
        [view scrollWheel:e];
    }
    emit([NSString stringWithFormat:@"qperf probe i=%ld kind=%@ queued=%.2f t=%.2f done=%.2f", i, kind, queued, ran, now_rel()]);
}

/// Sends QPERF_PROBE_COUNT events every QPERF_PROBE_INTERVAL_MS, the first at
/// QPERF_PROBE_START_MS after exec. Each is queued on the main thread at its time.
static void start_probes(void) {
    const char *k = getenv("QPERF_PROBE");
    if (!k || !*k) return;
    NSString *kind = @(k);
    double at = env_num("QPERF_PROBE_START_MS", 2000), every = env_num("QPERF_PROBE_INTERVAL_MS", 200);
    long count = (long)env_num("QPERF_PROBE_COUNT", 10);
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INTERACTIVE, 0), ^{
        for (long i = 0; i < count; i++) {
            double due = at + i * every, wait = due - now_rel();
            if (wait > 0) mach_wait_until(mach_absolute_time() + (uint64_t)(wait / 1e3 / tick_s));
            double queued = now_rel();
            dispatch_async(dispatch_get_main_queue(), ^{ send_probe(kind, i, queued); });
        }
    });
}

__attribute__((constructor)) static void qperf_init(void) {
    const char *path = getenv("QPERF_LOG");
    if (!path) return;
    mach_timebase_info_data_t tb; mach_timebase_info(&tb);
    tick_s = (double)tb.numer / tb.denom / 1e9;
    mach_to_epoch = epoch_now() - mach_s();
    struct kinfo_proc kp; size_t len = sizeof kp; int mib[4] = {CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid()};
    sysctl(mib, 4, &kp, &len, NULL, 0);
    start_epoch = kp.kp_proc.p_starttime.tv_sec + kp.kp_proc.p_starttime.tv_usec / 1e6;
    logfd = open(path, O_WRONLY | O_CREAT | O_APPEND, 0644);
    // The library is loaded into children too (the CLI, a relaunch): only the first process logs.
    unsetenv("DYLD_INSERT_LIBRARIES");
    capture_max = (int)env_num("QPERF_CAPTURE", 0);
    scale = (int)env_num("QPERF_SCALE", 4);
    if (getenv("QPERF_DIR")) dir = @(getenv("QPERF_DIR"));
    if (!dir) capture_max = 0;
    writer = dispatch_queue_create("qperf.writer", DISPATCH_QUEUE_SERIAL);
    hooked = [NSMutableSet set];
    emit([NSString stringWithFormat:@"qperf start epoch=%.6f pid=%d load=%.2f", start_epoch, getpid(), now_rel()]);
    hook_layer();
    pinning = getenv("QPERF_FRONT") != NULL;
    if (pinning) hook_frames();
    hook_order();
    hook_display_link();
    start_probes();
}

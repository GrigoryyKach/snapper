#import <QuartzCore/QuartzCore.h>
#import <AppKit/AppKit.h>
#import <Vision/Vision.h>

// Input bytes belong to Rust only during the call. Return a malloc-owned string.
char *snap_read(const void *png, size_t count, const char *language) {
    @autoreleasepool {
        NSData *data = [NSData dataWithBytes:png length:count];
        VNRecognizeTextRequest *request = [VNRecognizeTextRequest new];
        request.recognitionLevel = VNRequestTextRecognitionLevelAccurate;
        request.usesLanguageCorrection = YES;
        if (@available(macOS 13, *)) {
            NSArray *supported = [request supportedRecognitionLanguagesAndReturnError:nil];
            NSMutableOrderedSet *langs = [NSMutableOrderedSet orderedSet];
            for (NSString *code in @[@(language), @"en-US", @"ru-RU", @"uk-UA"]) {
                if ([supported containsObject:code]) [langs addObject:code];
            }
            if (langs.count) request.recognitionLanguages = langs.array;
            request.automaticallyDetectsLanguage = YES;
        }
        VNImageRequestHandler *handler = [[VNImageRequestHandler alloc] initWithData:data options:@{}];
        if (![handler performRequests:@[request] error:nil]) return NULL;
        NSMutableArray *lines = [NSMutableArray array];
        for (VNRecognizedTextObservation *obs in request.results) {
            NSString *line = [obs topCandidates:1].firstObject.string;
            if (line.length) [lines addObject:line];
        }
        return strdup([lines componentsJoinedByString:@"\n"].UTF8String);
    }
}

// AppKit and the Rust resident poll these on the same main thread.
static NSMutableSet *pins;
static NSMutableArray<NSData *> *pending;
@interface SnapPin : NSPanel
@property(strong) NSData *png;
@property(strong) NSView *controls;
@end
@implementation SnapPin
- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
- (void)mouseEntered:(NSEvent *)event { self.controls.hidden = NO; }
- (void)mouseExited:(NSEvent *)event { self.controls.hidden = YES; }
- (void)savePin:(id)sender {
    if (!pending) pending = [NSMutableArray array];
    [pending addObject:self.png];
}
- (void)unpin:(id)sender {
    [self close];
    [pins removeObject:self];
}
@end

// Rust copies the bytes before popping the queue.
const void *snap_pending(size_t *length) {
    NSData *item = pending.firstObject;
    *length = item.length;
    return item.bytes;
}
void snap_pop(void) { [pending removeObjectAtIndex:0]; }

void snap_pin(const void *png, size_t count, const double *r, const char *save, const char *close) {
    NSData *data = [NSData dataWithBytes:png length:count];
    NSImage *image = [[NSImage alloc] initWithData:data];
    CGFloat width = MAX(60, r[2]), height = MAX(30, r[3]);
    NSRect frame = NSMakeRect(r[0], NSMaxY(NSScreen.screens.firstObject.frame)-r[1]-height, width, height);
    SnapPin *pin = [[SnapPin alloc] initWithContentRect:frame
        styleMask:NSWindowStyleMaskBorderless|NSWindowStyleMaskNonactivatingPanel
        backing:NSBackingStoreBuffered defer:NO];
    pin.png = data;
    pin.releasedWhenClosed = NO;
    pin.level = NSFloatingWindowLevel;
    pin.hidesOnDeactivate = NO;
    pin.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces|NSWindowCollectionBehaviorFullScreenAuxiliary;
    pin.movableByWindowBackground = YES;
    pin.hasShadow = YES;
    NSView *view = pin.contentView;
    view.wantsLayer = YES;
    view.layer.contents = (__bridge id)[image CGImageForProposedRect:NULL context:nil hints:nil];
    view.layer.contentsGravity = kCAGravityResizeAspect;
    NSView *bar = [[NSView alloc] initWithFrame:NSMakeRect(width-60,height-30,60,30)];
    bar.wantsLayer = YES;
    bar.layer.backgroundColor = [NSColor colorWithWhite:0.1 alpha:0.92].CGColor;
    bar.layer.cornerRadius = 5;
    for (int i=0; i<2; ++i) {
        NSString *title = i ? @(close) : @(save);
        NSButton *btn = [NSButton buttonWithTitle:i ? @"×" : @"↓" target:pin action:i ? @selector(unpin:) : @selector(savePin:)];
        btn.frame = NSMakeRect(i*30,0,30,30);
        btn.bordered = NO;
        btn.toolTip = title;
        btn.contentTintColor = NSColor.whiteColor;
        if (@available(macOS 11, *)) {
            btn.image = [NSImage imageWithSystemSymbolName:i ? @"xmark" : @"square.and.arrow.down" accessibilityDescription:title];
            btn.imagePosition = NSImageOnly;
        }
        [bar addSubview:btn];
    }
    pin.controls = bar;
    [view addSubview:bar];
    bar.hidden = !NSPointInRect(NSEvent.mouseLocation,frame);
    [view addTrackingArea:[[NSTrackingArea alloc] initWithRect:view.bounds
        options:NSTrackingMouseEnteredAndExited|NSTrackingActiveAlways|NSTrackingInVisibleRect owner:pin userInfo:nil]];
    if (!pins) pins = [NSMutableSet set];
    [pins addObject:pin];
    [pin orderFrontRegardless];
}

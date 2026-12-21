#import "../src/native.m"
#include <assert.h>

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        NSImage *img = [[NSImage alloc] initWithSize:NSMakeSize(660,140)];
        [img lockFocus];
        [NSColor.whiteColor setFill];
        NSRectFill(NSMakeRect(0,0,660,140));
        NSDictionary *attrs = @{NSFontAttributeName:[NSFont systemFontOfSize:42],
                                NSForegroundColorAttributeName:NSColor.blackColor};
        [@"Проверка текста 123" drawAtPoint:NSMakePoint(20,75) withAttributes:attrs];
        [@"Snapper test 456" drawAtPoint:NSMakePoint(20,10) withAttributes:attrs];
        [img unlockFocus];
        NSData *png = [[[NSBitmapImageRep alloc] initWithData:img.TIFFRepresentation]
            representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
        char *raw = snap_read(png.bytes,png.length,"ru-RU");
        assert(raw);
        NSString *text = @(raw);
        NSLog(@"%@",text);
        free(raw);
        assert([text containsString:@"Проверка текста"] && [text containsString:@"Snapper test"]);
        double r[] = {100,120,330,70};
        snap_pin(png.bytes,png.length,r,"Save","Unpin");
        SnapPin *pin = pins.anyObject;
        assert(pin.contentView.layer.contents != nil);
        assert(pin.visible && !pin.canBecomeKeyWindow && pin.level>NSNormalWindowLevel);
        assert(pin.movableByWindowBackground && pin.frame.size.width == 330);
        [pin.controls.subviews.firstObject performClick:nil];
        size_t len=0;
        const void *bytes=snap_pending(&len);
        assert(len==png.length && !memcmp(bytes,png.bytes,len));
        snap_pop();
        [pin.controls.subviews.lastObject performClick:nil];
        assert(!pin.visible && !pins.count);
        NSLog(@"Pin, save, unpin OK");
    }
}

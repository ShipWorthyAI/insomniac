#include "insomniac_cg.h"

#include <CoreFoundation/CoreFoundation.h>
#include <CoreGraphics/CGDirectDisplay.h>
#include <CoreGraphics/CoreGraphics.h>

static CGDirectDisplayID insomniac_display_for_point(CGPoint point) {
    CGDirectDisplayID displays[16];
    uint32_t count = 0;
    CGError err = CGGetDisplaysWithPoint(point, 16, displays, &count);
    if (err != kCGErrorSuccess || count == 0) {
        return CGMainDisplayID();
    }
    return displays[0];
}

// Canonical cursor-read path: NULL-source CGEventCreate.
InsomniacCGEventRef insomniac_cg_event_create(void) {
    return CGEventCreate(NULL);
}

void insomniac_cg_release(InsomniacCGEventRef event) {
    CFRelease(event);
}

InsomniacCGPoint insomniac_cg_event_get_location(InsomniacCGEventRef event) {
    CGPoint location = CGEventGetLocation((CGEventRef)event);
    return (InsomniacCGPoint){ .x = location.x, .y = location.y };
}

int insomniac_cg_display_move_cursor(InsomniacCGPoint point) {
    CGPoint cg_point = CGPointMake(point.x, point.y);
    CGDirectDisplayID display = insomniac_display_for_point(cg_point);
    CGRect bounds = CGDisplayBounds(display);
    CGPoint local = CGPointMake(
        cg_point.x - bounds.origin.x,
        cg_point.y - bounds.origin.y
    );
    return (int)CGDisplayMoveCursorToPoint(display, local);
}

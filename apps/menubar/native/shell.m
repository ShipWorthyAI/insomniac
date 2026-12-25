#import "shell.h"

#import <AppKit/AppKit.h>
#import <IOKit/IOMessage.h>
#import <IOKit/pwr_mgt/IOPMLib.h>
#include <errno.h>
#include <sys/socket.h>
#include <unistd.h>

// The menu bar allows images up to 22 points tall. The files are twice that, for Retina displays.
static const CGFloat kIconPoints = 22.0;

@interface InsomniacShell : NSObject <NSApplicationDelegate>
@end

static InsomniacShellCallback g_on_event;
static uint64_t g_app;
static BOOL g_delivering;

static InsomniacShell *g_shell;
static NSStatusItem *g_status_item;
static NSDictionary<NSNumber *, NSImage *> *g_icons;
static NSMutableDictionary<NSNumber *, NSMenuItem *> *g_rows;
static NSTimer *g_ticker;

static io_connect_t g_power_root;
static IONotificationPortRef g_power_port;
static io_object_t g_power_notifier;

static NSString *text(const uint8_t *bytes, size_t len) {
    if (len == 0) return @"";
    return [[NSString alloc] initWithBytes:bytes length:len encoding:NSUTF8StringEncoding] ?: @"";
}

// Main thread only. The app holds its state for the whole of a call, so calls must not nest.
static void deliver(uint32_t kind, uint64_t value) {
    if (g_on_event == NULL) return;
    if (g_delivering) {
        dispatch_async(dispatch_get_main_queue(), ^{
          deliver(kind, value);
        });
        return;
    }
    g_delivering = YES;
    @autoreleasepool {
        g_on_event(g_app, kind, value);
    }
    g_delivering = NO;
}

// Any thread. The main queue also runs while a menu is open.
static void post(uint32_t kind) {
    dispatch_async(dispatch_get_main_queue(), ^{
      deliver(kind, 0);
    });
}

#pragma mark - Power

_Static_assert(kIOMessageCanSystemSleep == 0xE0000270, "idle sleep permission request");
_Static_assert(kIOMessageSystemWillSleep == 0xE0000280, "sleep is beginning");
_Static_assert(kIOMessageSystemHasPoweredOn == 0xE0000300, "system and devices have woken");

static void power_changed(void *context, io_service_t service, natural_t message, void *argument) {
    (void)context;
    (void)service;
    switch (message) {
        case kIOMessageCanSystemSleep:
            // Idle sleep, which another process can still refuse, so the session goes on.
            IOAllowPowerChange(g_power_root, (intptr_t)argument);
            break;
        case kIOMessageSystemWillSleep:
            // Sleep waits up to 30 seconds for this, so it can't depend on stopping the engine.
            IOAllowPowerChange(g_power_root, (intptr_t)argument);
            post(INSOMNIAC_EVENT_WILL_SLEEP);
            break;
        case kIOMessageSystemHasPoweredOn:
            post(INSOMNIAC_EVENT_DID_WAKE);
            break;
        default:
            break;
    }
}

int32_t insomniac_shell_watch_power(void) {
    if (g_power_root != MACH_PORT_NULL) return 0;
    g_power_root = IORegisterForSystemPower(NULL, &g_power_port, power_changed, &g_power_notifier);
    if (g_power_root == MACH_PORT_NULL) return -1;
    CFRunLoopAddSource(CFRunLoopGetMain(), IONotificationPortGetRunLoopSource(g_power_port),
                       kCFRunLoopCommonModes);
    return 0;
}

static void stop_watching_power(void) {
    if (g_power_root == MACH_PORT_NULL) return;
    IODeregisterForSystemPower(&g_power_notifier);
    IONotificationPortDestroy(g_power_port);
    IOServiceClose(g_power_root);
    g_power_root = MACH_PORT_NULL;
}

int32_t insomniac_shell_acquire_assertion(const uint8_t *kind, size_t kind_len, const uint8_t *name,
                                          size_t name_len, InsomniacAssertion *out) {
    IOPMAssertionID assertion = kIOPMNullAssertionID;
    IOReturn result = IOPMAssertionCreateWithName((__bridge CFStringRef)text(kind, kind_len),
                                                  kIOPMAssertionLevelOn,
                                                  (__bridge CFStringRef)text(name, name_len), &assertion);
    out->id = assertion;
    return result;
}

int32_t insomniac_shell_release_assertion(uint32_t id) { return IOPMAssertionRelease(id); }

#pragma mark - Status item

static NSImage *load_icon(NSString *name) {
    NSString *path = [NSBundle.mainBundle pathForResource:name ofType:@"png"];
    if (path == nil) return nil;
    NSImage *image = [[NSImage alloc] initWithContentsOfFile:path];
    image.size = NSMakeSize(kIconPoints, kIconPoints);
    // Lets the system draw it in the menu bar's colour.
    image.template = YES;
    return image;
}

static NSMenu *new_menu(void) {
    NSMenu *menu = [NSMenu new];
    // Otherwise AppKit decides which rows are enabled.
    menu.autoenablesItems = NO;
    return menu;
}

int32_t insomniac_shell_show_tray(uint32_t icon, const uint8_t *tooltip, size_t tooltip_len) {
    NSDictionary<NSNumber *, NSString *> *names = @{
        @(INSOMNIAC_ICON_INACTIVE) : @"tray-inactive",
        @(INSOMNIAC_ICON_ACTIVE) : @"tray-active",
        @(INSOMNIAC_ICON_BLINK_CLOSING) : @"tray-blink-01",
        @(INSOMNIAC_ICON_BLINK_CLOSED) : @"tray-blink-02",
        @(INSOMNIAC_ICON_BLINK_OPENING) : @"tray-blink-03",
    };
    NSMutableDictionary<NSNumber *, NSImage *> *icons = [NSMutableDictionary new];
    for (NSNumber *key in names) {
        NSImage *image = load_icon(names[key]);
        if (image == nil) return -1;
        icons[key] = image;
    }
    g_icons = icons;
    g_rows = [NSMutableDictionary new];
    g_status_item = [NSStatusBar.systemStatusBar statusItemWithLength:NSVariableStatusItemLength];
    g_status_item.button.toolTip = text(tooltip, tooltip_len);
    g_status_item.menu = new_menu();
    insomniac_shell_set_icon(icon);
    return 0;
}

void insomniac_shell_set_icon(uint32_t icon) {
    NSImage *image = g_icons[@(icon)];
    if (image != nil && g_status_item.button.image != image) g_status_item.button.image = image;
}

static NSMenuItem *new_row(uint64_t item, uint32_t kind, NSString *title) {
    if (kind == INSOMNIAC_ROW_SEPARATOR) return [NSMenuItem separatorItem];
    NSMenuItem *row = [[NSMenuItem alloc] initWithTitle:title action:NULL keyEquivalent:@""];
    row.tag = (NSInteger)item;
    switch (kind) {
        case INSOMNIAC_ROW_ACTION:
            row.action = @selector(choose:);
            row.target = g_shell;
            break;
        case INSOMNIAC_ROW_SUBMENU:
            row.submenu = new_menu();
            break;
        case INSOMNIAC_ROW_QUIT:
            row.action = @selector(terminate:);
            row.target = NSApp;
            row.keyEquivalent = @"q";
            break;
        default:
            row.enabled = NO;
            break;
    }
    return row;
}

void insomniac_shell_add_row(uint64_t parent, uint64_t item, uint32_t kind, const uint8_t *title,
                             size_t title_len) {
    NSMenu *menu = parent == 0 ? g_status_item.menu : g_rows[@(parent)].submenu;
    if (menu == nil || g_rows[@(item)] != nil) return;
    NSMenuItem *row = new_row(item, kind, text(title, title_len));
    [menu addItem:row];
    g_rows[@(item)] = row;
}

void insomniac_shell_insert_row(uint64_t index, uint64_t item, uint32_t kind, const uint8_t *title,
                                size_t title_len) {
    NSMenu *menu = g_status_item.menu;
    if (menu == nil || g_rows[@(item)] != nil || index > (uint64_t)menu.numberOfItems) return;
    NSMenuItem *row = new_row(item, kind, text(title, title_len));
    [menu insertItem:row atIndex:(NSInteger)index];
    g_rows[@(item)] = row;
}

void insomniac_shell_remove_row(uint64_t item) {
    NSMenuItem *row = g_rows[@(item)];
    if (row == nil) return;
    [row.menu removeItem:row];
    [g_rows removeObjectForKey:@(item)];
}

void insomniac_shell_set_title(uint64_t item, const uint8_t *title, size_t title_len) {
    g_rows[@(item)].title = text(title, title_len);
}

void insomniac_shell_set_checked(uint64_t item, uint32_t checked) {
    g_rows[@(item)].state = checked != 0 ? NSControlStateValueOn : NSControlStateValueOff;
}

#pragma mark - Run loop

@implementation InsomniacShell

- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    (void)notification;
    deliver(INSOMNIAC_EVENT_LAUNCHED, 0);
}

- (void)applicationWillTerminate:(NSNotification *)notification {
    (void)notification;
    // Too late to wait for a call that is still running, and the system releases what it holds.
    if (!g_delivering) deliver(INSOMNIAC_EVENT_QUITTING, 0);
    stop_watching_power();
}

- (void)choose:(NSMenuItem *)row {
    deliver(INSOMNIAC_EVENT_CHOSEN, (uint64_t)row.tag);
}

- (void)tick:(NSTimer *)timer {
    (void)timer;
    deliver(INSOMNIAC_EVENT_TICK, 0);
}

@end

void insomniac_shell_run(InsomniacShellCallback on_event, uint64_t app) {
    @autoreleasepool {
        g_on_event = on_event;
        g_app = app;
        g_shell = [InsomniacShell new];
        NSApplication *application = NSApplication.sharedApplication;
        application.delegate = g_shell;
        // No Dock icon and no menu bar of its own, also when run outside the app bundle.
        [application setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [application run];
    }
}

void insomniac_shell_core_ready(void) { post(INSOMNIAC_EVENT_CORE_READY); }

void insomniac_shell_quit(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
      [NSApp terminate:nil];
    });
}

void insomniac_shell_set_ticking(uint32_t on) {
    [g_ticker invalidate];
    g_ticker = nil;
    if (on == 0) return;
    g_ticker = [NSTimer timerWithTimeInterval:1.0
                                       target:g_shell
                                     selector:@selector(tick:)
                                     userInfo:nil
                                      repeats:YES];
    // The common modes include the one the run loop is in while a menu is open.
    [NSRunLoop.mainRunLoop addTimer:g_ticker forMode:NSRunLoopCommonModes];
}

void insomniac_shell_after(uint64_t delay_ms, uint64_t token) {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(delay_ms * NSEC_PER_MSEC)),
                   dispatch_get_main_queue(), ^{
                     deliver(INSOMNIAC_EVENT_ELAPSED, token);
                   });
}

// Reads until the other copy closes its end. Releases up to 0.1.1 send their arguments, and start
// a second copy of the app if they can't.
static void drain(int client) {
    char buffer[512];
    ssize_t count;
    do {
        count = read(client, buffer, sizeof buffer);
    } while (count > 0 || (count < 0 && errno == EINTR));
}

void insomniac_shell_accept_launches(int32_t listener) {
    dispatch_queue_t queue =
        dispatch_queue_create("ai.shipworthy.insomniac.launches", DISPATCH_QUEUE_SERIAL);
    dispatch_async(queue, ^{
      for (;;) {
          int client = accept(listener, NULL, NULL);
          if (client < 0) {
              if (errno == EINTR || errno == ECONNABORTED) continue;
              break;
          }
          drain(client);
          close(client);
          post(INSOMNIAC_EVENT_SECOND_LAUNCH);
      }
      close(listener);
    });
}

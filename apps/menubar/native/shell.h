/* The parts of macOS the menubar app needs: a status item with a menu, the run loop, power
 * assertions and sleep notifications. `src/shell.blood` is the only caller.
 *
 * Threads: call everything on the main thread, except `insomniac_shell_core_ready`, which any
 * thread may call. Events are delivered on the main thread, one at a time, and none is delivered
 * from inside a call to this file.
 *
 * Memory: text is UTF-8 with an explicit length and no terminator, and is copied before the call
 * returns. The shell keeps no pointer the caller owns.
 *
 * Rows: a call about a row that isn't in the menu does nothing.
 */
#ifndef INSOMNIAC_SHELL_H
#define INSOMNIAC_SHELL_H

#include <stddef.h>
#include <stdint.h>

/* `src/shell.blood` repeats these numbers. */
enum {
    INSOMNIAC_EVENT_LAUNCHED = 1,
    INSOMNIAC_EVENT_CHOSEN = 2, /* value: the row's item */
    INSOMNIAC_EVENT_TICK = 3,
    INSOMNIAC_EVENT_ELAPSED = 4, /* value: the token */
    INSOMNIAC_EVENT_CORE_READY = 5,
    INSOMNIAC_EVENT_WILL_SLEEP = 6,
    INSOMNIAC_EVENT_DID_WAKE = 7,
    INSOMNIAC_EVENT_SECOND_LAUNCH = 8,
    INSOMNIAC_EVENT_QUITTING = 9,
};

enum {
    INSOMNIAC_ROW_LABEL = 1,
    INSOMNIAC_ROW_ACTION = 2,
    INSOMNIAC_ROW_SUBMENU = 3,
    INSOMNIAC_ROW_SEPARATOR = 4,
    INSOMNIAC_ROW_QUIT = 5,
};

enum {
    INSOMNIAC_ICON_INACTIVE = 1,
    INSOMNIAC_ICON_ACTIVE = 2,
    INSOMNIAC_ICON_BLINK_CLOSING = 3,
    INSOMNIAC_ICON_BLINK_CLOSED = 4,
    INSOMNIAC_ICON_BLINK_OPENING = 5,
};

typedef void (*InsomniacShellCallback)(uint64_t app, uint32_t kind, uint64_t value);

typedef struct {
    uint32_t id;
} InsomniacAssertion;

/* Runs the app, calling `on_event(app, kind, value)` for every event. Doesn't return: AppKit exits
 * the process once `INSOMNIAC_EVENT_QUITTING` has been handled. */
void insomniac_shell_run(InsomniacShellCallback on_event, uint64_t app);

/* Queues `INSOMNIAC_EVENT_CORE_READY`. Never blocks. */
void insomniac_shell_core_ready(void);

/* Quits after the current event. */
void insomniac_shell_quit(void);

/* Adds the status item. Returns 0, or -1 if an icon is missing from the app bundle. */
int32_t insomniac_shell_show_tray(uint32_t icon, const uint8_t *tooltip, size_t tooltip_len);
void insomniac_shell_set_icon(uint32_t icon);

/* `item` names the row in later calls. `parent` 0 is the menu itself. */
void insomniac_shell_add_row(uint64_t parent, uint64_t item, uint32_t kind, const uint8_t *title,
                             size_t title_len);
void insomniac_shell_insert_row(uint64_t index, uint64_t item, uint32_t kind, const uint8_t *title,
                                size_t title_len);
void insomniac_shell_remove_row(uint64_t item);
void insomniac_shell_set_title(uint64_t item, const uint8_t *title, size_t title_len);
void insomniac_shell_set_checked(uint64_t item, uint32_t checked);

/* `INSOMNIAC_EVENT_TICK` every second while on, also while the menu is open. */
void insomniac_shell_set_ticking(uint32_t on);
/* `INSOMNIAC_EVENT_ELAPSED` once, also while the menu is open. */
void insomniac_shell_after(uint64_t delay_ms, uint64_t token);

/* Starts sleep and wake events. The shell acknowledges every sleep message itself, before the
 * app hears of it, so the app can't delay sleep. Returns 0, or -1 if registering failed. */
int32_t insomniac_shell_watch_power(void);

/* Both return an `IOReturn`: 0 for success. */
int32_t insomniac_shell_acquire_assertion(const uint8_t *kind, size_t kind_len, const uint8_t *name,
                                          size_t name_len, InsomniacAssertion *out);
int32_t insomniac_shell_release_assertion(uint32_t id);

/* Takes ownership of `listener`, a listening Unix socket, and sends
 * `INSOMNIAC_EVENT_SECOND_LAUNCH` for every connection. */
void insomniac_shell_accept_launches(int32_t listener);

#endif

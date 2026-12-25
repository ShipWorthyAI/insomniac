/* Stands in for shell.m on Linux, so that tests link. They use a fake shell and never get here. */
#include <stdlib.h>

#define MISSING(name) \
    void name(void) { abort(); }

MISSING(insomniac_shell_run)
MISSING(insomniac_shell_core_ready)
MISSING(insomniac_shell_quit)
MISSING(insomniac_shell_show_tray)
MISSING(insomniac_shell_set_icon)
MISSING(insomniac_shell_add_row)
MISSING(insomniac_shell_insert_row)
MISSING(insomniac_shell_remove_row)
MISSING(insomniac_shell_set_title)
MISSING(insomniac_shell_set_checked)
MISSING(insomniac_shell_set_ticking)
MISSING(insomniac_shell_after)
MISSING(insomniac_shell_watch_power)
MISSING(insomniac_shell_acquire_assertion)
MISSING(insomniac_shell_release_assertion)
MISSING(insomniac_shell_accept_launches)

#ifndef INSOMNIAC_CG_H
#define INSOMNIAC_CG_H

#include <stddef.h>

typedef struct {
    double x;
    double y;
} InsomniacCGPoint;

typedef void *InsomniacCGEventRef;

#define INSOMNIAC_CG_ERROR_SUCCESS 0

InsomniacCGEventRef insomniac_cg_event_create(void);
void insomniac_cg_release(InsomniacCGEventRef event);
InsomniacCGPoint insomniac_cg_event_get_location(InsomniacCGEventRef event);
int insomniac_cg_display_move_cursor(InsomniacCGPoint point);

#endif

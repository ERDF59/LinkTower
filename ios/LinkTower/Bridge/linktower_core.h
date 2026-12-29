#ifndef LINKTOWER_CORE_H
#define LINKTOWER_CORE_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef char *(*LtHttpCallback)(
    void *ctx,
    const char *method,
    const char *url,
    const char *content_type,
    const char *body,
    uint64_t timeout_ms
);

typedef void (*LtFreeCallback)(char *ptr);

char *lt_version(void);
void lt_string_free(char *ptr);

char *lt_connect(
    void *ctx,
    LtHttpCallback cb,
    LtFreeCallback free_cb,
    const char *host,
    const char *user,
    const char *pass,
    const char *preferred
);

char *lt_sample(
    uint64_t handle,
    void *ctx,
    LtHttpCallback cb,
    LtFreeCallback free_cb,
    bool force_full
);

char *lt_speed(
    uint64_t handle,
    void *ctx,
    LtHttpCallback cb,
    LtFreeCallback free_cb
);

char *lt_execute(
    uint64_t handle,
    void *ctx,
    LtHttpCallback cb,
    LtFreeCallback free_cb,
    const char *action,
    const char *payload_json
);

void lt_disconnect(uint64_t handle);

#ifdef __cplusplus
}
#endif

#endif

// SPDX-License-Identifier: GPL-2.0-only
#ifndef OBLIKOVATI_THUMBNAILER_H
#define OBLIKOVATI_THUMBNAILER_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define OBK_THUMB_OK 0
#define OBK_THUMB_NONE 1
#define OBK_THUMB_ERR (-1)

typedef struct ObkThumbnailBuffer {
    uint32_t width;
    uint32_t height;
    uint8_t *data;
    size_t len;
} ObkThumbnailBuffer;

int32_t obk_thumbnail_render_path(
    const char *path_utf8,
    uint32_t max_size,
    ObkThumbnailBuffer *out
);

void obk_thumbnail_free(ObkThumbnailBuffer buf);

#ifdef __cplusplus
}
#endif

#endif

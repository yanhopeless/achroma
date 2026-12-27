#ifndef ACHROMA_FFI_H
#define ACHROMA_FFI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct AchromaHandle AchromaHandle;

AchromaHandle *achroma_create(void);
AchromaHandle *achroma_create_with_data_dir(const char *data_dir);
void achroma_destroy(AchromaHandle *handle);

char *achroma_snapshot_json(AchromaHandle *handle);
char *achroma_dispatch_json(AchromaHandle *handle, const char *cmd_json);
char *achroma_poll_job_json(AchromaHandle *handle);
char *achroma_chart_json(AchromaHandle *handle, const char *chart_kind, float width, float height);

uint8_t *achroma_scanner_rgba(AchromaHandle *handle, uint32_t width, uint32_t height, size_t *out_len);
uint8_t *achroma_scanner_loupe_rgba(AchromaHandle *handle, uint32_t size, size_t *out_len);

void achroma_free_string(char *ptr);
void achroma_free_bytes(uint8_t *ptr, size_t len);

#ifdef __cplusplus
}
#endif

#endif /* ACHROMA_FFI_H */

#ifndef CYT_TOOL_COMPRESSOR_H
#define CYT_TOOL_COMPRESSOR_H

#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

int cyt_tc_transform(const char *protocol, const char *request_json,
                     const char *options_json, char **out_body, char **out_report);
void cyt_tc_free_string(char *s);
int cyt_tc_get_version(char **out);
const char *cyt_tc_get_last_error(void);
void cyt_tc_clear_error(void);

#ifdef __cplusplus
}
#endif

#endif /* CYT_TOOL_COMPRESSOR_H */

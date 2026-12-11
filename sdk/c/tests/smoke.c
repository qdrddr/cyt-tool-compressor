#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "cyt_tool_compressor.h"

int main(void) {
    char *version = NULL;
    if (cyt_tc_get_version(&version) != 0 || version == NULL) {
        fprintf(stderr, "version failed\n");
        return 1;
    }
    cyt_tc_free_string(version);

    const char *body =
        "{\"messages\":[{\"role\":\"user\",\"content\":[{\"type\":\"tool_result\",\"content\":"
        "\"x\"}]}],\"tools\":[{\"name\":\"mcp__a__b\",\"input_schema\":{}}]}";
    char *out_body = NULL;
    char *out_report = NULL;
    int code = cyt_tc_transform("anthropic/message", body, NULL, &out_body, &out_report);
    if (code != 0) {
        const char *err = cyt_tc_get_last_error();
        fprintf(stderr, "transform failed: %s\n", err ? err : "unknown");
        return 1;
    }
    if (strstr(out_report, "\"skipped\"") == NULL) {
        fprintf(stderr, "expected skipped status in report: %s\n", out_report);
        cyt_tc_free_string(out_body);
        cyt_tc_free_string(out_report);
        return 1;
    }
    cyt_tc_free_string(out_body);
    cyt_tc_free_string(out_report);
    return 0;
}

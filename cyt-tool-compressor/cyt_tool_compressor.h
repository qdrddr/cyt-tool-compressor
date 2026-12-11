#ifndef CYT_TOOL_COMPRESSOR_H
#define CYT_TOOL_COMPRESSOR_H

#pragma once

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

#define CYT_TC_OK 0

#define CYT_TC_ERR_NULL_PTR -1

#define CYT_TC_ERR_INVALID_UTF8 -2

#define CYT_TC_ERR_JSON -3

#define CYT_TC_ERR_ALLOC -4

#define CYT_TC_ERR_PANIC -7

#define CYT_TC_ERR_INVALID_ARG -8

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

int cyt_tc_transform(const char *protocol,
                     const char *request_json,
                     const char *options_json,
                     char **out_body,
                     char **out_report);

void cyt_tc_free_string(char *s);

int cyt_tc_get_version(char **out);

const char *cyt_tc_get_last_error(void);

void cyt_tc_clear_error(void);

/**
 * # Safety
 *
 * No pointer arguments.
 */
const char *cyt_tc_get_last_error(void);

/**
 * # Safety
 *
 * No pointer arguments.
 */
void cyt_tc_clear_error(void);

/**
 * # Safety
 *
 * `s` must be null or a pointer previously returned by a `cyt_tc_*` out-parameter.
 */
void cyt_tc_free_string(char *s);

/**
 * # Safety
 *
 * `out` must be a valid pointer to a `char*` that receives an allocated string.
 */
int cyt_tc_get_version(char **out);

/**
 * Transform an LLM request JSON body. Fills `out_body` and `out_report` with allocated JSON strings.
 *
 * # Safety
 *
 * String out-parameters must be freed with [`crate::ffi::cyt_tc_free_string`].
 */
int cyt_tc_transform(const char *protocol,
                     const char *request_json,
                     const char *options_json,
                     char **out_body,
                     char **out_report);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* CYT_TOOL_COMPRESSOR_H */

/* SPDX-License-Identifier: AGPL-3.0-only */
#ifndef CORVUS_LLAMA_H
#define CORVUS_LLAMA_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define CORVUS_LLAMA_ABI_VERSION 1u

typedef enum corvus_llama_status {
    CORVUS_LLAMA_OK = 0,
    CORVUS_LLAMA_INVALID_ARGUMENT = 1,
    CORVUS_LLAMA_INVALID_MODEL = 2,
    CORVUS_LLAMA_LOAD_FAILED = 3,
    CORVUS_LLAMA_CONTEXT_LIMIT = 4,
    CORVUS_LLAMA_DECODE_FAILED = 5,
    CORVUS_LLAMA_CANCELLED = 6,
    CORVUS_LLAMA_OUTPUT_LIMIT = 7,
    CORVUS_LLAMA_BUSY = 8,
    CORVUS_LLAMA_INTERNAL = 9
} corvus_llama_status;

/* Return nonzero to stop. Bytes may split UTF-8 code points. Copy during call.
 * The cancellation callback must be thread-safe; callbacks must not throw,
 * block indefinitely or re-enter the engine. All inputs are caller-owned.
 */
typedef int32_t (*corvus_llama_emit)(const uint8_t *, size_t, void *);
typedef int32_t (*corvus_llama_stop)(void *);

uint32_t corvus_llama_abi_version(void);

/* Synchronous CPU-only raw text completion; call on a worker thread.
 * model_path must be a trusted, absolute local path. No URL or download.
 * prompt is length-delimited UTF-8; options are bounded by the engine.
 * Exactly one generation at a time; model/context freed before return.
 * OK = end-of-generation; OUTPUT_LIMIT = token or byte ceiling reached.
 */
int32_t corvus_llama_generate(
    const char *model_path,
    const uint8_t *prompt,
    size_t prompt_length,
    uint32_t context_tokens,
    uint32_t max_new_tokens,
    uint32_t threads,
    corvus_llama_emit emit,
    corvus_llama_stop stop,
    void *user_data
);

#ifdef __cplusplus
}
#endif
#endif

/* SPDX-License-Identifier: AGPL-3.0-only */
#include "corvus_llama.h"
#include <stdio.h>
#include <string.h>

#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "check failed at line %d: %s\n", __LINE__, #condition); \
        return 1; \
    } \
} while (0)

struct capture {
    size_t bytes;
    int cancel;
};

static int32_t emit(const uint8_t *data, size_t length, void *user_data) {
    struct capture *capture = user_data;
    if (data == NULL || length == 0) {
        return 1;
    }
    capture->bytes += length;
    return capture->cancel;
}

static int32_t stop(void *user_data) {
    const struct capture *capture = user_data;
    return capture->cancel && capture->bytes > 0;
}

static int32_t always_stop(void *user_data) {
    (void)user_data;
    return 1;
}

static int32_t run(const char *path, uint32_t tokens, struct capture *capture) {
    const uint8_t prompt[] = "Once upon a time";
    return corvus_llama_generate(path, prompt, sizeof(prompt) - 1, 128,
                                 tokens, 1, emit, stop, capture);
}

static int contract(void) {
    struct capture capture = {0, 0};
    const uint8_t prompt[] = "hello";
    CHECK(corvus_llama_abi_version() == CORVUS_LLAMA_ABI_VERSION);
    CHECK(run(NULL, 4, &capture) == CORVUS_LLAMA_INVALID_ARGUMENT);
    CHECK(run("relative.gguf", 4, &capture) == CORVUS_LLAMA_INVALID_MODEL);
    CHECK(run("/missing-corvus-model.gguf", 4, &capture) == CORVUS_LLAMA_INVALID_MODEL);
    CHECK(run("/missing-corvus-model.gguf", 0, &capture) == CORVUS_LLAMA_INVALID_ARGUMENT);
    CHECK(corvus_llama_generate("/missing-corvus-model.gguf", prompt, 5, 128,
          4, 1, emit, always_stop, &capture) == CORVUS_LLAMA_CANCELLED);
    CHECK(capture.bytes == 0);
    puts("C ABI contract passed");
    return 0;
}

static int inference(const char *path) {
    struct capture capture = {0, 0};
    const int32_t status = run(path, 8, &capture);
    CHECK(status == CORVUS_LLAMA_OK || status == CORVUS_LLAMA_OUTPUT_LIMIT);
    CHECK(capture.bytes > 0);
    CHECK(capture.bytes <= 256 * 1024);
    capture.bytes = 0;
    capture.cancel = 1;
    CHECK(run(path, 8, &capture) == CORVUS_LLAMA_CANCELLED);
    CHECK(capture.bytes > 0);
    puts("GGUF CPU inference and callback cancellation passed");
    return 0;
}

int main(int argc, char **argv) {
    if (argc == 1) {
        return contract();
    }
    if (argc == 2) {
        return inference(argv[1]);
    }
    return 1;
}

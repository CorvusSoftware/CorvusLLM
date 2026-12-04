// SPDX-License-Identifier: AGPL-3.0-only
#include "corvus_llama.h"
#include "decode.h"
#include "model_file.h"

#include <memory>
#include <mutex>

namespace {
std::mutex engine_mutex;
std::once_flag backend_once;

void quiet_log(enum ggml_log_level, const char *, void *) {}

bool valid_options(const DecodeRequest &request) {
    return request.prompt != nullptr && request.prompt_length > 0 &&
           request.prompt_length <= 64 * 1024 && request.emit != nullptr &&
           request.context_tokens >= 32 && request.context_tokens <= 4096 &&
           request.max_new_tokens > 0 && request.max_new_tokens <= 1024 &&
           request.max_new_tokens < request.context_tokens &&
           request.threads > 0 && request.threads <= 16;
}

int32_t generate(const char *path, const DecodeRequest &request) {
    if (path == nullptr || !valid_options(request)) {
        return CORVUS_LLAMA_INVALID_ARGUMENT;
    }
    if (request.cancelled()) {
        return CORVUS_LLAMA_CANCELLED;
    }
    std::unique_lock<std::mutex> lock(engine_mutex, std::try_to_lock);
    if (!lock.owns_lock()) {
        return CORVUS_LLAMA_BUSY;
    }
    if (!valid_model_file(path)) {
        return CORVUS_LLAMA_INVALID_MODEL;
    }
    std::call_once(backend_once, [] {
        llama_log_set(quiet_log, nullptr);
        llama_backend_init();
    });
    auto params = llama_model_default_params();
    params.n_gpu_layers = 0;
    std::unique_ptr<llama_model, decltype(&llama_model_free)> model(
        llama_model_load_from_file(path, params), llama_model_free);
    if (!model) {
        return CORVUS_LLAMA_LOAD_FAILED;
    }
    if (request.cancelled()) {
        return CORVUS_LLAMA_CANCELLED;
    }
    if (llama_model_has_encoder(model.get()) ||
        !llama_model_has_decoder(model.get()) ||
        llama_model_is_recurrent(model.get())) {
        return CORVUS_LLAMA_INVALID_MODEL;
    }
    return decode_completion(model.get(), request);
}
} // namespace

extern "C" uint32_t corvus_llama_abi_version(void) {
    return CORVUS_LLAMA_ABI_VERSION;
}

extern "C" int32_t corvus_llama_generate(
    const char *model_path, const uint8_t *prompt, size_t prompt_length,
    uint32_t context_tokens, uint32_t max_new_tokens, uint32_t threads,
    corvus_llama_emit emit, corvus_llama_stop stop, void *user_data) {
    try {
        return generate(model_path, DecodeRequest{
            prompt, prompt_length, context_tokens, max_new_tokens, threads,
            emit, stop, user_data
        });
    } catch (...) {
        return CORVUS_LLAMA_INTERNAL;
    }
}

// SPDX-License-Identifier: AGPL-3.0-only
#include "decode.h"

#include <algorithm>
#include <limits>
#include <memory>
#include <vector>

namespace {
constexpr size_t max_output_bytes = 256 * 1024;

bool abort_decode(void *data) {
    return static_cast<const DecodeRequest *>(data)->cancelled();
}

int32_t tokenize(const llama_vocab *vocab, const DecodeRequest &request,
                 std::vector<llama_token> &tokens) {
    const auto *text = reinterpret_cast<const char *>(request.prompt);
    const auto length = static_cast<int32_t>(request.prompt_length);
    const auto count = llama_tokenize(vocab, text, length, nullptr, 0, true, false);
    if (count >= 0 || count == std::numeric_limits<int32_t>::min()) {
        return CORVUS_LLAMA_INVALID_ARGUMENT;
    }
    const auto required = static_cast<uint32_t>(-count);
    if (required > request.context_tokens - request.max_new_tokens) {
        return CORVUS_LLAMA_CONTEXT_LIMIT;
    }
    tokens.resize(required);
    if (llama_tokenize(vocab, text, length, tokens.data(),
                       static_cast<int32_t>(tokens.size()), true, false) !=
        static_cast<int32_t>(tokens.size())) {
        return CORVUS_LLAMA_INVALID_ARGUMENT;
    }
    return CORVUS_LLAMA_OK;
}

int32_t emit_token(const llama_vocab *vocab, llama_token token,
                   const DecodeRequest &request, size_t &output_bytes) {
    char piece[4096];
    const int32_t length = llama_token_to_piece(vocab, token, piece, sizeof(piece), 0, false);
    if (length < 0 || static_cast<size_t>(length) > max_output_bytes - output_bytes) {
        return CORVUS_LLAMA_OUTPUT_LIMIT;
    }
    output_bytes += static_cast<size_t>(length);
    if (length != 0 && request.emit(reinterpret_cast<const uint8_t *>(piece),
                                    static_cast<size_t>(length), request.user_data) != 0) {
        return CORVUS_LLAMA_CANCELLED;
    }
    return CORVUS_LLAMA_OK;
}

int32_t run_loop(llama_context *context, const llama_vocab *vocab,
                 std::vector<llama_token> &tokens, const DecodeRequest &request) {
    std::unique_ptr<llama_sampler, decltype(&llama_sampler_free)> sampler(
        llama_sampler_init_greedy(), llama_sampler_free);
    if (!sampler) {
        return CORVUS_LLAMA_INTERNAL;
    }
    auto batch = llama_batch_get_one(tokens.data(), static_cast<int32_t>(tokens.size()));
    size_t output_bytes = 0;
    llama_token next{};
    for (uint32_t i = 0; i < request.max_new_tokens; ++i) {
        if (request.cancelled()) {
            return CORVUS_LLAMA_CANCELLED;
        }
        if (llama_decode(context, batch) != 0) {
            return request.cancelled() ? CORVUS_LLAMA_CANCELLED : CORVUS_LLAMA_DECODE_FAILED;
        }
        if (request.cancelled()) {
            return CORVUS_LLAMA_CANCELLED;
        }
        next = llama_sampler_sample(sampler.get(), context, -1);
        if (llama_vocab_is_eog(vocab, next)) {
            return CORVUS_LLAMA_OK;
        }
        const auto status = emit_token(vocab, next, request, output_bytes);
        if (status != CORVUS_LLAMA_OK) {
            return status;
        }
        batch = llama_batch_get_one(&next, 1);
    }
    return CORVUS_LLAMA_OUTPUT_LIMIT;
}
} // namespace

int32_t decode_completion(llama_model *model, const DecodeRequest &request) {
    const auto *vocab = llama_model_get_vocab(model);
    std::vector<llama_token> tokens;
    const auto status = tokenize(vocab, request, tokens);
    if (status != CORVUS_LLAMA_OK) {
        return status;
    }
    auto params = llama_context_default_params();
    params.n_ctx = request.context_tokens;
    params.n_batch = static_cast<uint32_t>(tokens.size());
    params.n_threads = static_cast<int32_t>(request.threads);
    params.n_threads_batch = static_cast<int32_t>(request.threads);
    params.abort_callback = abort_decode;
    params.abort_callback_data = const_cast<DecodeRequest *>(&request);
    std::unique_ptr<llama_context, decltype(&llama_free)> context(
        llama_init_from_model(model, params), llama_free);
    if (!context) {
        return CORVUS_LLAMA_LOAD_FAILED;
    }
    if (tokens.size() + request.max_new_tokens > llama_n_ctx(context.get())) {
        return CORVUS_LLAMA_CONTEXT_LIMIT;
    }
    return run_loop(context.get(), vocab, tokens, request);
}

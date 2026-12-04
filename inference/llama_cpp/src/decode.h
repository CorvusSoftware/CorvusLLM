// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "corvus_llama.h"
#include "llama.h"

struct DecodeRequest {
    const uint8_t *prompt;
    size_t prompt_length;
    uint32_t context_tokens;
    uint32_t max_new_tokens;
    uint32_t threads;
    corvus_llama_emit emit;
    corvus_llama_stop stop;
    void *user_data;

    bool cancelled() const {
        return stop != nullptr && stop(user_data) != 0;
    }
};

int32_t decode_completion(llama_model *model, const DecodeRequest &request);

// SPDX-License-Identifier: AGPL-3.0-only
#include "model_file.h"

#include <array>
#include <filesystem>
#include <fstream>

bool valid_model_file(const char *path) {
    namespace fs = std::filesystem;
    constexpr uintmax_t max_file_bytes = 8ULL * 1024 * 1024 * 1024;
    const fs::path file(path);
    std::error_code error;
    if (!file.is_absolute() || file.extension() != ".gguf" ||
        !fs::is_regular_file(file, error) || error) {
        return false;
    }
    const auto size = fs::file_size(file, error);
    if (error || size < 24 || size > max_file_bytes) {
        return false;
    }
    std::ifstream input(file, std::ios::binary);
    std::array<char, 4> magic{};
    return input.read(magic.data(), magic.size()) &&
           magic == std::array<char, 4>{'G', 'G', 'U', 'F'};
}

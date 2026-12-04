# SPDX-License-Identifier: AGPL-3.0-only
cmake_minimum_required(VERSION 3.16)
project(corvus_llama LANGUAGES C CXX)

set(CORVUS_LLAMA_SOURCE_DIR "" CACHE PATH "Pinned llama.cpp checkout")
set(CORVUS_TEST_MODEL "" CACHE FILEPATH "Optional trusted GGUF fixture")
option(CORVUS_BUILD_SHARED "Build the wrapper as a shared library for FFI" OFF)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)
if(NOT EXISTS "${CORVUS_LLAMA_SOURCE_DIR}/include/llama.h")
    message(FATAL_ERROR "Set CORVUS_LLAMA_SOURCE_DIR to the pinned llama.cpp checkout")
endif()

find_package(Git REQUIRED)
execute_process(
    COMMAND "${GIT_EXECUTABLE}" rev-parse HEAD
    WORKING_DIRECTORY "${CORVUS_LLAMA_SOURCE_DIR}"
    OUTPUT_VARIABLE LLAMA_REVISION
    OUTPUT_STRIP_TRAILING_WHITESPACE
    RESULT_VARIABLE LLAMA_REVISION_RESULT
)
if(NOT LLAMA_REVISION_RESULT EQUAL 0 OR NOT LLAMA_REVISION STREQUAL "74d4f5b041ad837153b0e90fc864b8290e01d8d5")
    message(FATAL_ERROR "Unsupported llama.cpp revision; see docs/development/GGUF_NATIVE.md")
endif()
set(BUILD_SHARED_LIBS OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_COMMON OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_TESTS OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_EXAMPLES OFF CACHE BOOL "" FORCE)
set(LLAMA_BUILD_SERVER OFF CACHE BOOL "" FORCE)
set(LLAMA_CURL OFF CACHE BOOL "" FORCE)
set(GGML_NATIVE OFF CACHE BOOL "" FORCE)
set(GGML_OPENMP OFF CACHE BOOL "" FORCE)
set(GGML_BLAS OFF CACHE BOOL "" FORCE)
set(GGML_RPC OFF CACHE BOOL "" FORCE)
set(GGML_CUDA OFF CACHE BOOL "" FORCE)
set(GGML_METAL OFF CACHE BOOL "" FORCE)
set(GGML_VULKAN OFF CACHE BOOL "" FORCE)
add_subdirectory("${CORVUS_LLAMA_SOURCE_DIR}" "${CMAKE_CURRENT_BINARY_DIR}/llama-upstream" EXCLUDE_FROM_ALL)

if(CORVUS_BUILD_SHARED)
    set(CORVUS_LIBRARY_TYPE SHARED)
else()
    set(CORVUS_LIBRARY_TYPE STATIC)
endif()
add_library(corvus_llama ${CORVUS_LIBRARY_TYPE} src/engine.cpp src/model_file.cpp src/decode.cpp)
target_compile_features(corvus_llama PRIVATE cxx_std_17)
target_include_directories(corvus_llama PUBLIC include)
target_link_libraries(corvus_llama PRIVATE llama)

enable_testing()
add_executable(corvus_llama_test tests/native_test.c)
target_link_libraries(corvus_llama_test PRIVATE corvus_llama)
set_target_properties(corvus_llama_test PROPERTIES LINKER_LANGUAGE CXX)
add_test(NAME gguf_contract COMMAND corvus_llama_test)
if(CORVUS_TEST_MODEL)
    add_test(NAME gguf_inference COMMAND corvus_llama_test "${CORVUS_TEST_MODEL}")
endif()

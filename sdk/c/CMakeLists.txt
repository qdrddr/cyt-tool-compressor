cmake_minimum_required(VERSION 3.16)
project(cyt-tool-compressor-c VERSION 2.18.4 LANGUAGES C)

set(CYT_TC_REPO_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../..")
set(CYT_TC_INCLUDE "${CMAKE_CURRENT_SOURCE_DIR}/include")

if(NOT DEFINED CYT_TC_TARGET_DIR)
    if(DEFINED ENV{CARGO_TARGET_DIR} AND NOT "$ENV{CARGO_TARGET_DIR}" STREQUAL "")
        set(CYT_TC_TARGET_DIR "$ENV{CARGO_TARGET_DIR}")
    else()
        set(CYT_TC_TARGET_DIR "${CYT_TC_REPO_ROOT}/target")
    endif()
endif()

set(CYT_TC_ARTIFACT "${CYT_TC_TARGET_DIR}/debug")

if(APPLE)
    set(CYT_TC_STATIC "${CYT_TC_ARTIFACT}/libcyt_tool_compressor.a")
elseif(WIN32)
    set(CYT_TC_STATIC "${CYT_TC_ARTIFACT}/cyt_tool_compressor.lib")
else()
    set(CYT_TC_STATIC "${CYT_TC_ARTIFACT}/libcyt_tool_compressor.a")
endif()

add_custom_target(
    cyt_tc_rust_build
    COMMAND cargo build -p cyt-tool-compressor --features ffi
    WORKING_DIRECTORY "${CYT_TC_REPO_ROOT}"
    COMMENT "Building cyt-tool-compressor (ffi)"
)

add_executable(cyt_tc_smoke tests/smoke.c)
target_include_directories(cyt_tc_smoke PRIVATE "${CYT_TC_INCLUDE}")
add_dependencies(cyt_tc_smoke cyt_tc_rust_build)
target_link_libraries(cyt_tc_smoke PRIVATE "${CYT_TC_STATIC}")
if(APPLE)
    target_link_libraries(cyt_tc_smoke PRIVATE c++ resolv)
elseif(UNIX)
    target_link_libraries(cyt_tc_smoke PRIVATE stdc++ pthread dl m)
endif()

enable_testing()
add_test(NAME cyt_tc_smoke COMMAND cyt_tc_smoke)

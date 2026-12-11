cmake_minimum_required(VERSION 3.16)
project(cyt-tool-compressor VERSION 2.18.12 LANGUAGES C)

set(CYT_TC_REPO_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../..")
set(CYT_TC_INCLUDE "${CMAKE_CURRENT_SOURCE_DIR}/include")
set(CYT_TC_BUILD_SCRIPT "${CMAKE_CURRENT_SOURCE_DIR}/scripts/build-c-lib.sh")

if(NOT DEFINED CYT_TC_RUST_TARGET)
    execute_process(
        COMMAND rustc -vV
        OUTPUT_VARIABLE _cyt_tc_rustc_vv
        OUTPUT_STRIP_TRAILING_WHITESPACE
    )
    string(REGEX MATCH "host: ([^\n]+)" _cyt_tc_host_match "${_cyt_tc_rustc_vv}")
    set(CYT_TC_RUST_TARGET "${CMAKE_MATCH_1}")
endif()

if(CMAKE_BUILD_TYPE STREQUAL "Debug")
    set(CYT_TC_LIB_PROFILE debug)
else()
    set(CYT_TC_LIB_PROFILE release)
endif()

if(DEFINED ENV{CARGO_TARGET_DIR} AND NOT "$ENV{CARGO_TARGET_DIR}" STREQUAL "")
    set(CYT_TC_TARGET_DIR "$ENV{CARGO_TARGET_DIR}")
else()
    set(CYT_TC_TARGET_DIR "${CYT_TC_REPO_ROOT}/target")
endif()

set(CYT_TC_ARTIFACT "${CYT_TC_TARGET_DIR}/${CYT_TC_RUST_TARGET}/${CYT_TC_LIB_PROFILE}")

if(APPLE)
    set(CYT_TC_LINK_LIB "${CYT_TC_ARTIFACT}/libcyt_tool_compressor.a")
elseif(WIN32)
    # Link the cdylib (not staticlib .lib) — static archive omits Windows API deps (LNK2019).
    set(CYT_TC_IMPORT_LIB "${CYT_TC_ARTIFACT}/cyt_tool_compressor.dll.lib")
    set(CYT_TC_DLL "${CYT_TC_ARTIFACT}/cyt_tool_compressor.dll")
else()
    set(CYT_TC_LINK_LIB "${CYT_TC_ARTIFACT}/libcyt_tool_compressor.a")
endif()

add_custom_target(
    cyt_tc_rust_build
    COMMAND bash "${CYT_TC_BUILD_SCRIPT}" --target "${CYT_TC_RUST_TARGET}"
        $<IF:$<CONFIG:Debug>,--debug,--release>
    WORKING_DIRECTORY "${CYT_TC_REPO_ROOT}"
    COMMENT "Building cyt-tool-compressor (ffi) for ${CYT_TC_RUST_TARGET}"
)

add_executable(cyt_tc_smoke tests/smoke.c)
target_include_directories(cyt_tc_smoke PRIVATE "${CYT_TC_INCLUDE}")
add_dependencies(cyt_tc_smoke cyt_tc_rust_build)
if(WIN32)
    add_library(cyt_tool_compressor_ffi SHARED IMPORTED GLOBAL)
    add_dependencies(cyt_tool_compressor_ffi cyt_tc_rust_build)
    set_target_properties(
        cyt_tool_compressor_ffi
        PROPERTIES
            IMPORTED_LOCATION "${CYT_TC_DLL}"
            IMPORTED_IMPLIB "${CYT_TC_IMPORT_LIB}"
    )
    target_link_libraries(cyt_tc_smoke PRIVATE cyt_tool_compressor_ffi)
else()
    target_link_libraries(cyt_tc_smoke PRIVATE "${CYT_TC_LINK_LIB}")
endif()
if(APPLE)
    target_link_libraries(cyt_tc_smoke PRIVATE c++ resolv)
elseif(UNIX AND NOT WIN32)
    target_link_libraries(cyt_tc_smoke PRIVATE stdc++ pthread dl m)
endif()

if(WIN32)
    add_custom_command(
        TARGET cyt_tc_smoke
        POST_BUILD
        COMMAND ${CMAKE_COMMAND} -E copy_if_different
            "${CYT_TC_DLL}"
            $<TARGET_FILE_DIR:cyt_tc_smoke>
        COMMENT "Copy cyt_tool_compressor.dll beside smoke test"
    )
endif()

enable_testing()
add_test(NAME cyt_tc_smoke COMMAND cyt_tc_smoke)

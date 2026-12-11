# c-example - the positive dlopen fixture for the C band (onboarding
# plan E2, ruling A1: the C twin of the cpp-example template, D23
# template standing). Pure C: the kernel-facing surface is exactly the v1
# handshake (contracts/modukit_bundle.h) plus ONE service registration -
# no generated shelf, no C++ runtime, nothing but this one source file.
add_library(c-example SHARED src/hello.c)
set_target_properties(c-example PROPERTIES
    C_STANDARD 11 C_STANDARD_REQUIRED ON
    FOLDER "test-bundles/c/c-example")
set_target_properties(c-example PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/c-example")
target_include_directories(c-example PRIVATE
    "${CMAKE_SOURCE_DIR}/contracts")

# W3/R2: the id lives here ONCE; the descriptor header is generated from it.
set_target_properties(c-example PROPERTIES
    MODUKIT_BUNDLE_ID "com.modukit.demo.hello"
    MODUKIT_BUNDLE_VERSION "${PROJECT_VERSION}")
modukit_bundle_identity(c-example)
modukit_pack_bundle(c-example)

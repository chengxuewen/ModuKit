# t1 - the minimal bundle (see t1.cpp for the lesson).
add_library(t1-hello SHARED t1.cpp)
set_target_properties(t1-hello PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "${MODUKIT_IDE_ROOT}examples/cpp/tutorial")
set_target_properties(t1-hello PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/t1-hello")
target_include_directories(t1-hello PRIVATE
    "${CMAKE_SOURCE_DIR}/contracts")

# W3/R2: the id lives here ONCE; the descriptor header is generated from it.
set_target_properties(t1-hello PROPERTIES
    MODUKIT_BUNDLE_ID "com.example.t1.hello"
    MODUKIT_BUNDLE_VERSION "${PROJECT_VERSION}")
modukit_bundle_identity(t1-hello)
modukit_pack_bundle(t1-hello)

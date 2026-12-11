add_library(cpp-bad SHARED src/cpp-bad.cc)
set_target_properties(cpp-bad PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "test-bundles/cpp/cpp-bad")
set_target_properties(cpp-bad PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/cpp-bad")
# deliberately no protobuf and no shelf link: the ABI-lie story is the
# descriptor alone (twin of the rs bad)
target_include_directories(cpp-bad PRIVATE "${CMAKE_SOURCE_DIR}/contracts")

# W3/R2: the id lives here ONCE; the ABI lie stays hand-written in the source.
set_target_properties(cpp-bad PROPERTIES
    MODUKIT_BUNDLE_ID "com.example.modukit.cppbad"
    MODUKIT_BUNDLE_VERSION "${PROJECT_VERSION}")
modukit_bundle_identity(cpp-bad)

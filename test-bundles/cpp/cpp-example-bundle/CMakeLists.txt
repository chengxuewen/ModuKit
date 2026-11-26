add_library(cpp-example-bundle SHARED src/cpp-example-bundle.cc)
set_target_properties(cpp-example-bundle PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "test-bundles/cpp/cpp-example-bundle")
set_target_properties(cpp-example-bundle PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/cpp-example-bundle")
target_link_libraries(cpp-example-bundle PRIVATE modukit_cpp)

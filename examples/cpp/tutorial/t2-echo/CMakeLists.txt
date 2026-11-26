# t2 - the first service (see t2.cpp for the lesson).
add_library(t2-echo SHARED t2.cpp)
set_target_properties(t2-echo PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "${MODUKIT_IDE_ROOT}examples/cpp/tutorial")
set_target_properties(t2-echo PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/t2-echo")
target_include_directories(t2-echo PRIVATE
    "${CMAKE_SOURCE_DIR}/contracts")

# cpp-busv2 - the D96 v2-door C++ fixture (onboarding deepening D2;
# the C++ twin of the rs busv2, D23 template standing). Declares
# ABI v2: the kernel hands the HostAbiV2 table (the v1 prefix plus the four
# mailbox slots) at start, and the bundle publishes ONE seed value on its
# own topic - the LatestValue snapshot a late-join host then reads. The
# registered echo service proves the v1 prefix still answers calls.
add_library(cpp-busv2 SHARED src/busv2.cc)
set_target_properties(cpp-busv2 PROPERTIES
    CXX_STANDARD 20 CXX_STANDARD_REQUIRED ON
    FOLDER "test-bundles/cpp/cpp-busv2")
set_target_properties(cpp-busv2 PROPERTIES
    # A4 ruling: one bundle one directory - the build-side proto-bundle
    # (add modukit.toml and this directory IS an installable bundle).
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/bundles/cpp-busv2")
target_include_directories(cpp-busv2 PRIVATE
    "${CMAKE_SOURCE_DIR}/contracts")

# W3/R2: the id lives here ONCE; the descriptor header is generated from it.
set_target_properties(cpp-busv2 PROPERTIES
    MODUKIT_BUNDLE_ID "com.example.cpp.busv2"
    MODUKIT_BUNDLE_VERSION "${PROJECT_VERSION}")
modukit_bundle_identity(cpp-busv2)
modukit_pack_bundle(cpp-busv2)

# External consumer (WP3 P1/P2) - an OUT-OF-TREE project whose only input is
# CMAKE_PREFIX_PATH pointing at an installed ModuKit package. It must not
# inherit any parent variable: configure it from a separate build directory.
#
#   cmake -S examples/external-consumer -B <build> -G Ninja \
#         -DCMAKE_PREFIX_PATH=<install-prefix>
#   cmake --build <build>
#   <build>/external-consumer <path-to-a-dl-bundle.so>
cmake_minimum_required(VERSION 3.25)
project(modukit_external_consumer LANGUAGES C CXX)

find_package(ModuKit 0.1 REQUIRED COMPONENTS core cpp)

add_executable(external-consumer main.c)
target_link_libraries(external-consumer PRIVATE ModuKit::core)

add_executable(external-consumer-cpp main.cpp)
target_link_libraries(external-consumer-cpp PRIVATE ModuKit::cpp)
target_compile_features(external-consumer-cpp PRIVATE cxx_std_20)

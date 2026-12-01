cmake_minimum_required(VERSION 3.20)
project(CommandBarCore LANGUAGES CXX)

set(CMAKE_CXX_EXTENSIONS OFF)

add_library(commandBarCore INTERFACE)

target_include_directories(commandBarCore
    INTERFACE
        $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
)

target_compile_features(commandBarCore
    INTERFACE
        cxx_std_20
)
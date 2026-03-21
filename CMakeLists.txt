cmake_minimum_required(VERSION 3.21)

project(null-browser LANGUAGES C CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

# CEF version
set(CEF_VERSION "144.0.17+g0ebc0d5+chromium-144.0.7559.246")

# Determine platform
if(CMAKE_SYSTEM_NAME STREQUAL "Linux")
  if(CMAKE_SYSTEM_PROCESSOR STREQUAL "x86_64")
    set(CEF_PLATFORM "linux64")
  elseif(CMAKE_SYSTEM_PROCESSOR STREQUAL "aarch64")
    set(CEF_PLATFORM "linuxarm64")
  endif()
endif()

# Download CEF binary distribution
set(CMAKE_MODULE_PATH ${CMAKE_MODULE_PATH} "${CMAKE_CURRENT_SOURCE_DIR}/cmake")
include(DownloadCEF)
DownloadCEF("${CEF_PLATFORM}" "" "${CEF_VERSION}" "${CMAKE_SOURCE_DIR}/third_party/cef")

# Add CEF cmake modules
set(CMAKE_MODULE_PATH ${CMAKE_MODULE_PATH} "${CEF_ROOT}/cmake")
find_package(CEF REQUIRED)

# Build the CEF C++ wrapper library
add_subdirectory(${CEF_LIBCEF_DLL_WRAPPER_PATH} libcef_dll_wrapper)

# Logical target for libcef
ADD_LOGICAL_TARGET("libcef_lib" "${CEF_LIB_DEBUG}" "${CEF_LIB_RELEASE}")

# Output directory
SET_CEF_TARGET_OUT_DIR()

# --- Null Browser executable ---
set(NULL_SOURCES
    src/main.cpp
    src/app.h
    src/app.cpp
    src/core/commands.h
    src/core/tab.h
    src/core/session.h
    src/core/space.h
    src/browser/controller.h
    src/browser/handler.h
    src/browser/handler.cpp
    src/browser/window.h
    src/browser/window.cpp
    src/ui/colors.h
    src/ui/overlay_bar.h
    src/ui/overlay_bar.cpp
    src/ui/side_panel.h
    src/ui/side_panel.cpp
)

add_executable(null-browser ${NULL_SOURCES})

SET_EXECUTABLE_TARGET_PROPERTIES(null-browser)

target_include_directories(null-browser PRIVATE
    ${CMAKE_SOURCE_DIR}/src
)

add_dependencies(null-browser libcef_dll_wrapper)
target_link_libraries(null-browser libcef_lib libcef_dll_wrapper ${CEF_STANDARD_LIBS})

# RPATH so libcef.so is found next to the executable
set_target_properties(null-browser PROPERTIES
    INSTALL_RPATH "$ORIGIN"
    BUILD_WITH_INSTALL_RPATH TRUE
    RUNTIME_OUTPUT_DIRECTORY ${CEF_TARGET_OUT_DIR}
)

# Copy CEF binaries and resources to output directory
COPY_FILES("null-browser" "${CEF_BINARY_FILES}" "${CEF_BINARY_DIR}" "${CEF_TARGET_OUT_DIR}")
COPY_FILES("null-browser" "${CEF_RESOURCE_FILES}" "${CEF_RESOURCE_DIR}" "${CEF_TARGET_OUT_DIR}")

# Set SUID on chrome-sandbox
if(OS_LINUX)
  SET_LINUX_SUID_PERMISSIONS("null-browser" "${CEF_TARGET_OUT_DIR}/chrome-sandbox")
endif()

PRINT_CEF_CONFIG()

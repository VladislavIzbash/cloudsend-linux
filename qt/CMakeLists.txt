cmake_minimum_required(VERSION 3.28)

project(cloudsend)

find_package(Qt6 6.5 REQUIRED COMPONENTS Quick QmlIntegration)

qt_standard_project_setup(REQUIRES 6.5)

find_package(ECM 6.0 REQUIRED NO_MODULE)
set(CMAKE_MODULE_PATH ${ECM_MODULE_PATH})
include(KDEInstallDirs)
include(ECMUninstallTarget)

include(ECMFindQmlModule)
ecm_find_qmlmodule(org.kde.kirigami REQUIRED)
find_package(KF6 REQUIRED COMPONENTS I18n QQC2DesktopStyle)

# Drive the Rust/cxx-qt build from CMake and hand it the KI18n paths that
# `find_package` resolved. The include dirs (joined with `|` so CMake's `;`
# list separator doesn't split them) and the full library path are passed as
# environment variables; build.rs consumes them. Generator expressions are
# evaluated here, so nothing is hardcoded.
# Build the cargo invocation as a list so the optional --release is either
# present or absent -- never an empty argument (an inline `$<$<CONFIG:Release>:
# --release>` genex expands to "" off-Release and, under VERBATIM, gets passed
# to cargo as a literal '' which fails arg parsing).
set(cargo_build
    cargo build
        -F devel
        --manifest-path ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml
        --target-dir ${CMAKE_CURRENT_BINARY_DIR}/cargo
)
if(CMAKE_BUILD_TYPE STREQUAL "Release" OR CMAKE_BUILD_TYPE STREQUAL "RelWithDebInfo")
    list(APPEND cargo_build --release)
endif()

set(k18n_includes $<JOIN:$<TARGET_PROPERTY:KF6::I18n,INTERFACE_INCLUDE_DIRECTORIES>,|>)
set(k18n_dir $<TARGET_LINKER_FILE_DIR:KF6::I18n>)
set(k18n_libname $<TARGET_LINKER_FILE_BASE_NAME:KF6::I18n>)
set(k18n_qml_libname $<TARGET_LINKER_FILE_BASE_NAME:KF6::I18nQml>)

set(qml_integration_includes $<JOIN:$<TARGET_PROPERTY:Qt6::QmlIntegration,INTERFACE_INCLUDE_DIRECTORIES>,|>)

add_custom_target(cloudsend_rust ALL
    COMMAND ${CMAKE_COMMAND} -E env
        "KI18N_INCLUDES=${k18n_includes}"
        "QML_INTEGRATION_INCLUDES=${qml_integration_includes}"
        "KI18N_DIR=${k18n_dir}"
        "KI18N_LIBNAME=${k18n_libname}"
        "KI18N_QML_LIBNAME=${k18n_qml_libname}"
        ${cargo_build}
    WORKING_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR}
    USES_TERMINAL
    VERBATIM
)


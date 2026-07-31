add_executable(cloudsend-qt)

ecm_add_qml_module(cloudsend-qt URI ru.vizbash.cloudsend GENERATE_PLUGIN_SOURCE)

ecm_target_qml_sources(cloudsend-qt
    SOURCES
    qml/Main.qml
    qml/SetupDialog.qml
    qml/SendPage.qml
    qml/ReceivePage.qml
)

target_sources(cloudsend-qt
    PRIVATE
    main.cpp
    setupcontroller.h
    setupcontroller.cpp
    util.h
    global.h
    global.cpp
    historymodel.h
    historymodel.cpp
)

ecm_finalize_qml_module(cloudsend-qt)

add_library(cloudsend-shared STATIC IMPORTED)
# target_include_directories(cloudsend-shared INTERFACE ../shared/include)
set_target_properties(cloudsend-shared PROPERTIES
    IMPORTED_LOCATION "${CMAKE_CURRENT_SOURCE_DIR}/../../target/debug/libcloudsend_shared.so"
    INTERFACE_INCLUDE_DIRECTORIES "${CMAKE_CURRENT_SOURCE_DIR}/../../shared/include"
)

target_link_libraries(cloudsend-qt
    PRIVATE
    Qt6::Quick
    Qt6::Qml
    Qt6::Gui
    Qt6::QuickControls2
    Qt6::Widgets
    KF6::I18n
    KF6::CoreAddons
    cloudsend-shared
)

set(cargo_build cargo build -F devel)
if(CMAKE_BUILD_TYPE STREQUAL "Release" OR CMAKE_BUILD_TYPE STREQUAL "RelWithDebInfo")
    list(APPEND cargo_build --release)
endif()

add_custom_target(cloudsend-rust ALL
    COMMAND ${cargo_build}
    WORKING_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR}
    USES_TERMINAL
    VERBATIM
)

add_dependencies(cloudsend-qt cloudsend-rust)
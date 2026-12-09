cmake_minimum_required(VERSION 3.26)
project(CustomTray VERSION 0.1.0 LANGUAGES CXX)

if(CMAKE_INSTALL_PREFIX_INITIALIZED_TO_DEFAULT)
    set(CMAKE_INSTALL_PREFIX "$ENV{HOME}/.local" CACHE PATH "Install prefix" FORCE)
endif()
include(GNUInstallDirs)

find_package(Qt6 6.3 REQUIRED COMPONENTS Core Qml)
include(FetchContent)
FetchContent_Declare(
    CxxQt
    GIT_REPOSITORY https://github.com/KDAB/cxx-qt-cmake.git
    GIT_TAG 64e63f560737b3b7f85ef8267c5918e4b8176d5a
)
FetchContent_MakeAvailable(CxxQt)

set(qml_uri dev.hermar.customtray)
set(qml_import_root "${CMAKE_CURRENT_BINARY_DIR}/qml")
cxx_qt_import_crate(
    MANIFEST_PATH Cargo.toml
    CRATES customtray
    FEATURES qt-plugin
    LOCKED
    QT_MODULES Qt::Core Qt::Qml
)
cxx_qt_import_qml_module(${qml_uri}
    URI "${qml_uri}"
    SOURCE_CRATE customtray
    OUTPUT_DIR "${qml_import_root}"
)

set(qml_install_root "${CMAKE_INSTALL_LIBDIR}/qml")
string(REPLACE "." "/" qml_module_path "${qml_uri}")
install(DIRECTORY plasmoid/ DESTINATION "${CMAKE_INSTALL_DATADIR}/plasma/plasmoids/${qml_uri}")
install(DIRECTORY "${qml_import_root}/${qml_module_path}/"
    DESTINATION "${qml_install_root}/${qml_module_path}"
    PATTERN "plugin_init.o" EXCLUDE)

# Keep the user's session configuration outside the relocatable package install.
cmake_path(ABSOLUTE_PATH qml_install_root BASE_DIRECTORY "${CMAKE_INSTALL_PREFIX}"
    NORMALIZE OUTPUT_VARIABLE local_qml_root)
string(REPLACE "'" [=['"'"']=] local_qml_path_quoted "${local_qml_root}")
configure_file(cmake/customtray-qml.sh.in customtray-qml.sh @ONLY)
add_custom_target(install-local
    COMMAND "${CMAKE_COMMAND}" "-DBUILD_DIR=${CMAKE_CURRENT_BINARY_DIR}" "-DBUILD_CONFIG=$<CONFIG>"
        -P "${CMAKE_CURRENT_SOURCE_DIR}/cmake/InstallLocal.cmake"
    DEPENDS ${qml_uri}
    VERBATIM
)

include(CTest)
if(BUILD_TESTING)
    find_package(Qt6 6.3 REQUIRED COMPONENTS DBus)
    find_program(DBUS_RUN_SESSION dbus-run-session REQUIRED)
    add_executable(dbus-reattach-fixture tests/dbus/services.cpp)
    target_link_libraries(dbus-reattach-fixture PRIVATE Qt6::Core Qt6::DBus)

    add_test(NAME control-tray-ui
        COMMAND Qt6::qmltestrunner -input "${CMAKE_CURRENT_SOURCE_DIR}/tests/ui")
    add_test(NAME compiled-plugin-import
        COMMAND Qt6::qmltestrunner -input "${CMAKE_CURRENT_SOURCE_DIR}/tests/import")
    add_test(NAME dbus-reattachment
        COMMAND "${DBUS_RUN_SESSION}" -- $<TARGET_FILE:dbus-reattach-fixture>
            $<TARGET_FILE:Qt6::qmltestrunner> "${CMAKE_CURRENT_SOURCE_DIR}/tests/dbus/qml")
    set_tests_properties(control-tray-ui PROPERTIES ENVIRONMENT "QT_QPA_PLATFORM=offscreen")
    set_tests_properties(compiled-plugin-import PROPERTIES
        ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QML_IMPORT_PATH=${qml_import_root}")
    set_tests_properties(dbus-reattachment PROPERTIES
        TIMEOUT 20
        ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QML_IMPORT_PATH=${qml_import_root}")
endif()

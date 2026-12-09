if(NOT "$ENV{DESTDIR}" STREQUAL "")
    message(FATAL_ERROR "Use cmake --install for staged packaging.")
endif()

set(config_home "$ENV{XDG_CONFIG_HOME}")
if(NOT IS_ABSOLUTE "${config_home}")
    set(config_home "$ENV{HOME}/.config")
endif()

execute_process(
    COMMAND "${CMAKE_COMMAND}" --install "${BUILD_DIR}" --config "${BUILD_CONFIG}"
    COMMAND_ERROR_IS_FATAL ANY
)
file(INSTALL "${BUILD_DIR}/customtray-qml.sh"
    DESTINATION "${config_home}/plasma-workspace/env")

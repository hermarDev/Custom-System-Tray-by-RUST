pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

GridLayout {
    id: grid

    required property QtObject bluetooth
    required property QtObject network
    required property QtObject nightLight
    required property QtObject dnd
    signal subViewRequested(string subView)
    signal settingsRequested(string kcm)

    objectName: "quickToggleGrid"
    Layout.fillWidth: true
    columns: 2
    columnSpacing: Kirigami.Units.smallSpacing
    rowSpacing: Kirigami.Units.smallSpacing
    visible: grid.network.available || grid.bluetooth.available || grid.nightLight.available || grid.dnd.available || grid.network.airplaneModeAvailable

    RowLayout {
        id: bluetoothTile
        objectName: "bluetoothTile"
        Layout.fillWidth: true
        visible: grid.bluetooth.available
        spacing: 2

        PlasmaComponents.Button {
            id: bluetoothPowerButton
            objectName: "bluetoothPowerButton"
            Layout.fillHeight: true
            checked: grid.bluetooth.powered
            icon.name: grid.bluetooth.powered
                ? "network-bluetooth-activated-symbolic"
                : "network-bluetooth-inactive-symbolic"
            icon.color: checked ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            Accessible.name: qsTr("Toggle Bluetooth")
            Accessible.checkable: true
            Accessible.checked: grid.bluetooth.powered
            onClicked: grid.bluetooth.togglePower()
        }

        PlasmaComponents.Button {
            id: bluetoothSubViewButton
            objectName: "bluetoothSubViewButton"
            Layout.fillWidth: true
            Layout.fillHeight: true
            Accessible.name: qsTr("Bluetooth")
            Accessible.description: bluetoothStatusLabel.text
            onClicked: grid.subViewRequested("bluetooth")

            contentItem: RowLayout {
                spacing: Kirigami.Units.smallSpacing

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    PlasmaComponents.Label {
                        Layout.fillWidth: true
                        text: qsTr("Bluetooth")
                        font.bold: true
                        elide: Text.ElideRight
                    }

                    PlasmaComponents.Label {
                        id: bluetoothStatusLabel
                        objectName: "bluetoothStatus"
                        Layout.fillWidth: true
                        text: {
                            if (!grid.bluetooth.powered)
                                return qsTr("Off")
                            if (grid.bluetooth.connectedCount > 0)
                                return qsTr("%1 connected").arg(grid.bluetooth.connectedCount)
                            return qsTr("On")
                        }
                        color: Kirigami.Theme.disabledTextColor
                        elide: Text.ElideRight
                    }
                }

                Kirigami.Icon {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Layout.preferredWidth
                    source: "go-next-symbolic"
                    isMask: true
                }
            }
        }
    }

    RowLayout {
        id: networkTile
        objectName: "networkTile"
        Layout.fillWidth: true
        spacing: 1
        visible: grid.network.available

        readonly property bool wifiActive: grid.network.wifiEnabled && grid.network.wifiHardwareEnabled

        PlasmaComponents.Button {
            objectName: "networkToggleButton"
            Layout.fillHeight: true
            checked: networkTile.wifiActive
            enabled: grid.network.wifiHardwareEnabled
            icon.name: grid.network.iconName
            icon.color: checked ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            Accessible.name: qsTr("Toggle Wi-Fi")
            Accessible.checkable: true
            Accessible.checked: networkTile.wifiActive
            onClicked: grid.network.toggleWifi()
        }

        PlasmaComponents.Button {
            objectName: "networkSubViewButton"
            Layout.fillWidth: true
            checked: grid.network.connected
            Accessible.name: qsTr("Wi-Fi networks")
            Accessible.description: networkStatusLabel.text
            onClicked: grid.subViewRequested("network")

            contentItem: RowLayout {
                spacing: Kirigami.Units.smallSpacing

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    PlasmaComponents.Label {
                        Layout.fillWidth: true
                        text: qsTr("Wi-Fi")
                        font.bold: true
                        elide: Text.ElideRight
                    }

                    PlasmaComponents.Label {
                        id: networkStatusLabel
                        objectName: "networkStatus"
                        Layout.fillWidth: true
                        text: {
                            if (!grid.network.wifiHardwareEnabled)
                                return qsTr("Hardware off")
                            if (!grid.network.wifiEnabled)
                                return qsTr("Off")
                            if (grid.network.hotspotActive)
                                return qsTr("Hotspot")
                            if (grid.network.connecting)
                                return qsTr("Connecting...")
                            if (grid.network.connected && grid.network.activeSsid.length > 0)
                                return grid.network.activeSsid
                            return qsTr("Disconnected")
                        }
                        color: Kirigami.Theme.disabledTextColor
                        elide: Text.ElideRight
                    }
                }

                Kirigami.Icon {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Layout.preferredWidth
                    source: "go-next-symbolic"
                    isMask: true
                }
            }
        }
    }

    PlasmaComponents.Button {
        id: hotspotTile
        objectName: "hotspotTile"
        Layout.fillWidth: true
        visible: grid.network.available
        checked: grid.network.hotspotActive
        enabled: grid.network.wifiHardwareEnabled
        Accessible.name: qsTr("Hotspot")
        Accessible.description: hotspotStatusLabel.text
        Accessible.checkable: true
        Accessible.checked: grid.network.hotspotActive
        onClicked: {
            if (grid.network.hasHotspotProfile)
                grid.network.toggleHotspot()
            else
                grid.settingsRequested("kcm_networkmanagement")
        }

        contentItem: RowLayout {
            spacing: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Layout.preferredWidth
                source: "network-wireless-hotspot-symbolic"
                fallback: "network-wireless-symbolic"
                isMask: true
                color: grid.network.hotspotActive ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                PlasmaComponents.Label {
                    Layout.fillWidth: true
                    text: qsTr("Hotspot")
                    font.bold: true
                    elide: Text.ElideRight
                }

                PlasmaComponents.Label {
                    id: hotspotStatusLabel
                    objectName: "hotspotStatus"
                    Layout.fillWidth: true
                    text: {
                        if (grid.network.hotspotActive)
                            return qsTr("On")
                        return grid.network.hasHotspotProfile ? qsTr("Off") : qsTr("Setup...")
                    }
                    color: Kirigami.Theme.disabledTextColor
                    elide: Text.ElideRight
                }
            }
        }
    }

    PlasmaComponents.Button {
        id: nightLightTile
        objectName: "nightLightTile"
        Layout.fillWidth: true
        visible: grid.nightLight.available
        checked: grid.nightLight.enabled && !grid.nightLight.inhibited
        Accessible.name: qsTr("Night Light")
        Accessible.description: nightLightStatusLabel.text
        Accessible.checkable: true
        Accessible.checked: grid.nightLight.enabled && !grid.nightLight.inhibited
        onClicked: grid.nightLight.toggleInhibition()

        contentItem: RowLayout {
            spacing: Kirigami.Units.smallSpacing

            NightLightIcon {
                id: nightLightIcon
                objectName: "nightLightPopupIcon"
                nightLight: grid.nightLight
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                PlasmaComponents.Label {
                    Layout.fillWidth: true
                    text: qsTr("Night Light")
                    font.bold: true
                    elide: Text.ElideRight
                }

                PlasmaComponents.Label {
                    id: nightLightStatusLabel
                    objectName: "nightLightStatus"
                    Layout.fillWidth: true
                    text: {
                        if (grid.nightLight.inhibited)
                            return qsTr("Inhibited")
                        if (nightLightIcon.shiftingTemperature)
                            return qsTr("%1 K").arg(grid.nightLight.currentTemperature)
                        return grid.nightLight.enabled ? qsTr("Idle") : qsTr("Off")
                    }
                    color: Kirigami.Theme.disabledTextColor
                    elide: Text.ElideRight
                }
            }
        }
    }

    PlasmaComponents.Button {
        id: dndTile
        objectName: "dndTile"
        Layout.fillWidth: true
        visible: grid.dnd.available
        checked: grid.dnd.inhibited
        Accessible.name: qsTr("Do Not Disturb")
        Accessible.description: dndStatusLabel.text
        Accessible.checkable: true
        Accessible.checked: grid.dnd.inhibited
        onClicked: grid.dnd.toggle()

        contentItem: RowLayout {
            spacing: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Layout.preferredWidth
                source: grid.dnd.inhibited
                    ? "notifications-disabled-symbolic"
                    : "notifications-symbolic"
                isMask: true
                color: grid.dnd.inhibited
                    ? Kirigami.Theme.highlightColor
                    : Kirigami.Theme.textColor
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                PlasmaComponents.Label {
                    Layout.fillWidth: true
                    text: qsTr("Do Not Disturb")
                    font.bold: true
                    elide: Text.ElideRight
                }

                PlasmaComponents.Label {
                    id: dndStatusLabel
                    objectName: "dndStatus"
                    Layout.fillWidth: true
                    text: {
                        if (!grid.dnd.inhibited)
                            return qsTr("Off")
                        return grid.dnd.manual ? qsTr("On") : qsTr("Inhibited")
                    }
                    color: Kirigami.Theme.disabledTextColor
                    elide: Text.ElideRight
                }
            }
        }
    }

    PlasmaComponents.Button {
        id: airplaneModeTile
        objectName: "airplaneModeTile"
        Layout.fillWidth: true
        visible: grid.network.airplaneModeAvailable
        checked: grid.network.airplaneModeActive
        Accessible.name: qsTr("Airplane Mode")
        Accessible.description: airplaneModeStatusLabel.text
        Accessible.checkable: true
        Accessible.checked: grid.network.airplaneModeActive
        onClicked: grid.network.toggleAirplaneMode()

        contentItem: RowLayout {
            spacing: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Layout.preferredWidth
                source: grid.network.airplaneModeActive
                    ? "network-flightmode-on-symbolic"
                    : "network-flightmode-off-symbolic"
                fallback: "network-flightmode-off-symbolic"
                isMask: true
                color: grid.network.airplaneModeActive ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                PlasmaComponents.Label {
                    Layout.fillWidth: true
                    text: qsTr("Airplane Mode")
                    font.bold: true
                    elide: Text.ElideRight
                }

                PlasmaComponents.Label {
                    id: airplaneModeStatusLabel
                    objectName: "airplaneModeStatus"
                    Layout.fillWidth: true
                    text: grid.network.airplaneModeActive ? qsTr("On") : qsTr("Off")
                    color: Kirigami.Theme.disabledTextColor
                    elide: Text.ElideRight
                }
            }
        }
    }
}

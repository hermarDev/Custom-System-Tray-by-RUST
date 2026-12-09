pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

ColumnLayout {
    id: root

    required property QtObject bluetooth
    signal backRequested()
    signal settingsRequested(string kcm)

    objectName: "bluetoothSubView"
    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        PlasmaComponents.ToolButton {
            objectName: "backButton"
            icon.name: "go-previous-symbolic"
            Accessible.name: qsTr("Back")
            onClicked: root.backRequested()
        }

        Kirigami.Heading {
            Layout.fillWidth: true
            level: 3
            text: qsTr("Bluetooth")
        }

        PlasmaComponents.Switch {
            objectName: "bluetoothPowerSwitch"
            checked: root.bluetooth.powered
            Accessible.name: qsTr("Bluetooth power")
            onToggled: root.bluetooth.setPowered(checked)
        }
    }

    PlasmaComponents.Label {
        objectName: "noPairedDevices"
        Layout.fillWidth: true
        visible: root.bluetooth.devices.length === 0
        text: qsTr("No paired devices")
        color: Kirigami.Theme.disabledTextColor
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.bluetooth.devices.length > 0
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            id: deviceRepeater
            objectName: "bluetoothDevices"
            model: root.bluetooth.devices

            PlasmaComponents.Button {
                id: deviceButton
                required property var modelData
                required property int index

                objectName: "bluetoothDevice-" + index
                Layout.fillWidth: true
                Accessible.name: modelData.name
                onClicked: modelData.connected
                    ? root.bluetooth.disconnectDevice(modelData.path)
                    : root.bluetooth.connectDevice(modelData.path)

                contentItem: RowLayout {
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Icon {
                        Layout.preferredWidth: Kirigami.Units.iconSizes.small
                        Layout.preferredHeight: Layout.preferredWidth
                        source: deviceButton.modelData.iconName.length > 0 ? deviceButton.modelData.iconName : "network-bluetooth-symbolic"
                        fallback: "network-bluetooth-symbolic"
                        isMask: true
                        color: deviceButton.modelData.connected ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        PlasmaComponents.Label {
                            objectName: "deviceName"
                            Layout.fillWidth: true
                            text: deviceButton.modelData.name
                            textFormat: Text.PlainText
                            font.bold: deviceButton.modelData.connected
                            elide: Text.ElideRight
                        }

                        PlasmaComponents.Label {
                            objectName: "deviceStatus"
                            Layout.fillWidth: true
                            text: deviceButton.modelData.connected
                                ? (deviceButton.modelData.batteryPercentage >= 0
                                    ? qsTr("Connected · %1%").arg(deviceButton.modelData.batteryPercentage)
                                    : qsTr("Connected"))
                                : qsTr("Disconnected")
                            color: deviceButton.modelData.connected ? Kirigami.Theme.highlightColor : Kirigami.Theme.disabledTextColor
                            elide: Text.ElideRight
                        }
                    }

                    PlasmaComponents.Label {
                        objectName: "deviceAction"
                        text: deviceButton.modelData.connected ? qsTr("Disconnect") : qsTr("Connect")
                        color: Kirigami.Theme.disabledTextColor
                    }
                }
            }
        }
    }

    PlasmaComponents.Button {
        objectName: "bluetoothSettingsButton"
        Layout.fillWidth: true
        flat: true
        icon.name: "configure-symbolic"
        text: qsTr("Bluetooth Settings...")
        onClicked: root.settingsRequested("kcm_bluetooth")
    }
}

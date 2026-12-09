pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

ColumnLayout {
    id: root

    required property QtObject network
    property string expandedApPath: ""
    signal backRequested()
    signal settingsRequested(string kcm)

    objectName: "networkSubView"
    spacing: Kirigami.Units.smallSpacing

    function strengthIcon(strength: int): string {
        if (strength >= 75)
            return "network-wireless-signal-excellent-symbolic"
        if (strength >= 50)
            return "network-wireless-signal-good-symbolic"
        if (strength >= 25)
            return "network-wireless-signal-ok-symbolic"
        if (strength > 0)
            return "network-wireless-signal-weak-symbolic"
        return "network-wireless-signal-none-symbolic"
    }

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
            text: qsTr("Wi-Fi")
        }

        PlasmaComponents.Switch {
            objectName: "wifiSwitch"
            checked: root.network.wifiEnabled
            enabled: root.network.wifiHardwareEnabled
            Accessible.name: qsTr("Wi-Fi")
            onToggled: root.network.setWifiEnabled(checked)
        }
    }

    Kirigami.InlineMessage {
        objectName: "wifiHardwareDisabled"
        Layout.fillWidth: true
        visible: !root.network.wifiHardwareEnabled
        type: Kirigami.MessageType.Warning
        text: qsTr("Wi-Fi is disabled by a hardware switch")
    }

    PlasmaComponents.ScrollView {
        objectName: "networkScroll"
        Layout.fillWidth: true
        Layout.maximumHeight: 16 * Kirigami.Units.gridUnit
        visible: root.network.wifiEnabled && root.network.wifiHardwareEnabled
        clip: true
        contentWidth: availableWidth

        ColumnLayout {
            width: parent.width
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                id: apRepeater
                objectName: "apRepeater"
                model: root.network.accessPoints

                ColumnLayout {
                    id: apItem
                    required property var modelData
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    PlasmaComponents.Button {
                        objectName: "apRow"
                        Layout.fillWidth: true
                        checked: apItem.modelData.active
                        Accessible.name: apItem.modelData.ssid
                        onClicked: {
                            const ap = apItem.modelData
                            if (ap.active) {
                                root.network.disconnectActive()
                            } else if (ap.saved) {
                                root.network.connectSaved(ap.profilePath, ap.apPath)
                            } else if (ap.security === "enterprise" || ap.security === "wep") {
                                root.settingsRequested("kcm_networkmanagement")
                            } else if (ap.security === "open") {
                                root.network.connectWithPassphrase(ap.apPath, "")
                            } else {
                                root.expandedApPath = root.expandedApPath === ap.apPath ? "" : ap.apPath
                            }
                        }

                        contentItem: RowLayout {
                            spacing: Kirigami.Units.smallSpacing

                            Kirigami.Icon {
                                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                                Layout.preferredHeight: Layout.preferredWidth
                                source: root.strengthIcon(apItem.modelData.strength)
                                fallback: "network-wireless-symbolic"
                                isMask: true
                                color: apItem.modelData.active ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                            }

                            Kirigami.Icon {
                                objectName: "apLockIcon"
                                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                                Layout.preferredHeight: Layout.preferredWidth
                                visible: apItem.modelData.security !== "open"
                                source: "object-locked-symbolic"
                                isMask: true
                                color: apItem.modelData.active ? Kirigami.Theme.highlightColor : Kirigami.Theme.disabledTextColor
                            }

                            PlasmaComponents.Label {
                                Layout.fillWidth: true
                                text: apItem.modelData.ssid
                                font.bold: apItem.modelData.active
                                elide: Text.ElideRight
                            }

                            PlasmaComponents.Label {
                                color: apItem.modelData.active
                                    ? Kirigami.Theme.highlightColor
                                    : Kirigami.Theme.disabledTextColor
                                text: {
                                    if (apItem.modelData.active)
                                        return qsTr("Connected")
                                    if (apItem.modelData.saved)
                                        return qsTr("Saved")
                                    if (apItem.modelData.security === "enterprise")
                                        return qsTr("802.1X")
                                    return ""
                                }
                            }
                        }
                    }

                    RowLayout {
                        objectName: "passphraseRow"
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing
                        visible: root.expandedApPath === apItem.modelData.apPath
                            && !apItem.modelData.active && !apItem.modelData.saved

                        function submitPassphrase() {
                            if (passphraseField.text.length === 0)
                                return
                            root.network.connectWithPassphrase(apItem.modelData.apPath, passphraseField.text)
                            passphraseField.text = ""
                            root.expandedApPath = ""
                        }

                        PlasmaComponents.TextField {
                            id: passphraseField
                            objectName: "passphraseField"
                            Layout.fillWidth: true
                            echoMode: TextInput.Password
                            placeholderText: qsTr("Passphrase")
                            onAccepted: parent.submitPassphrase()
                        }

                        PlasmaComponents.Button {
                            objectName: "connectPassphraseButton"
                            text: qsTr("Connect")
                            enabled: passphraseField.text.length > 0
                            onClicked: parent.submitPassphrase()
                        }
                    }
                }
            }
        }
    }

    PlasmaComponents.Button {
        objectName: "hiddenNetworkButton"
        Layout.fillWidth: true
        flat: true
        icon.name: "list-add-symbolic"
        text: qsTr("Hidden Network...")
        onClicked: root.settingsRequested("kcm_networkmanagement")
    }

    PlasmaComponents.Button {
        objectName: "networkSettingsButton"
        Layout.fillWidth: true
        flat: true
        icon.name: "configure-symbolic"
        text: qsTr("Network Settings...")
        onClicked: root.settingsRequested("kcm_networkmanagement")
    }
}

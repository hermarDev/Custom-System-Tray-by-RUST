pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

Item {
    id: popup

    required property QtObject battery
    required property QtObject brightness
    required property QtObject nightLight
    required property QtObject powerProfile
    required property QtObject vault

    implicitWidth: Math.max(content.implicitWidth + 2 * Kirigami.Units.largeSpacing,
                            12 * Kirigami.Units.gridUnit)
    implicitHeight: content.implicitHeight + 2 * Kirigami.Units.largeSpacing
    Layout.minimumWidth: implicitWidth
    Layout.minimumHeight: implicitHeight

    function durationText(seconds: int): string {
        const minutes = Math.ceil(seconds / 60)
        const hours = Math.floor(minutes / 60)
        return hours > 0 ? qsTr("%1 h %2 min").arg(hours).arg(minutes % 60)
                         : qsTr("%1 min").arg(minutes)
    }

    ColumnLayout {
        id: content
        anchors.fill: parent
        anchors.margins: Kirigami.Units.largeSpacing
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            visible: popup.battery.available

            Kirigami.Icon {
                objectName: "batteryPopupIcon"
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Layout.preferredWidth
                source: popup.battery.iconName
                fallback: "battery-good-symbolic"
                isMask: true
                color: popup.battery.charging ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            }

            Kirigami.Heading {
                objectName: "batteryHeading"
                level: 3
                text: qsTr("Battery %1%").arg(popup.battery.percentage)
            }
        }

        PlasmaComponents.Label {
            objectName: "batteryState"
            visible: popup.battery.available
            text: popup.battery.stateLabel
        }

        PlasmaComponents.Label {
            objectName: "timeToEmpty"
            visible: popup.battery.available && popup.battery.timeToEmpty > 0
            text: qsTr("Time to empty: %1").arg(popup.durationText(popup.battery.timeToEmpty))
        }

        PlasmaComponents.Label {
            objectName: "timeToFull"
            visible: popup.battery.available && popup.battery.timeToFull > 0
            text: qsTr("Time to full: %1").arg(popup.durationText(popup.battery.timeToFull))
        }

        BrightnessSection {
            brightness: popup.brightness
        }

        RowLayout {
            Layout.fillWidth: true
            visible: popup.powerProfile.available
            spacing: 0

            Repeater {
                model: [
                    { profile: "power-saver", label: qsTr("Power Saver"), iconName: "battery-profile-powersave-symbolic" },
                    { profile: "balanced", label: qsTr("Balanced"), iconName: "battery-profile-balanced-symbolic" },
                    { profile: "performance", label: qsTr("Performance"), iconName: "battery-profile-performance-symbolic" }
                ]

                PlasmaComponents.Button {
                    required property var modelData

                    objectName: "profile-" + modelData.profile
                    Layout.fillWidth: true
                    visible: popup.powerProfile.availableProfiles.includes(modelData.profile)
                    text: modelData.label
                    icon.name: modelData.iconName
                    icon.color: checked ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                    checked: popup.powerProfile.activeProfile === modelData.profile
                    Accessible.role: Accessible.RadioButton
                    Accessible.checkable: true
                    Accessible.checked: checked
                    onClicked: popup.powerProfile.requestProfile(modelData.profile)
                }
            }
        }

        Kirigami.InlineMessage {
            objectName: "profileDegraded"
            Layout.fillWidth: true
            visible: popup.powerProfile.available && popup.powerProfile.performanceDegraded.length > 0
            type: Kirigami.MessageType.Warning
            text: {
                switch (popup.powerProfile.performanceDegraded) {
                case "lap-detected": return qsTr("Performance reduced while the device is on your lap")
                case "high-operating-temperature": return qsTr("Performance reduced due to high temperature")
                default: return qsTr("Performance reduced")
                }
            }
        }

        Kirigami.InlineMessage {
            objectName: "profileHold"
            Layout.fillWidth: true
            visible: popup.powerProfile.available && popup.powerProfile.hasHolds
            type: Kirigami.MessageType.Information
            text: qsTr("An application is holding a power profile")
        }

        RowLayout {
            objectName: "nightLightRow"
            visible: popup.nightLight.available
            spacing: Kirigami.Units.smallSpacing

            NightLightIcon {
                id: nightLightIcon
                objectName: "nightLightPopupIcon"
                nightLight: popup.nightLight
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Kirigami.Heading {
                    level: 3
                    text: qsTr("Night Light")
                }

                PlasmaComponents.Label {
                    objectName: "nightLightStatus"
                    text: {
                        if (popup.nightLight.inhibited)
                            return qsTr("Inhibited")
                        if (nightLightIcon.shiftingTemperature)
                            return qsTr("%1 K").arg(popup.nightLight.currentTemperature)
                        return popup.nightLight.enabled ? qsTr("Idle") : qsTr("Off")
                    }
                }
            }

            PlasmaComponents.Button {
                objectName: "nightLightToggle"
                text: popup.nightLight.inhibitionHeld ? qsTr("Resume") : qsTr("Pause")
                Accessible.name: popup.nightLight.inhibitionHeld ? qsTr("Resume Night Light")
                                                                : qsTr("Pause Night Light")
                onClicked: popup.nightLight.toggleInhibition()
            }
        }

        VaultSection {
            id: vaultSection
            vault: popup.vault
        }

        PlasmaComponents.Label {
            objectName: "emptyState"
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            visible: !popup.battery.available && !popup.brightness.available && !popup.nightLight.available && !popup.powerProfile.available && vaultSection.count === 0
            text: qsTr("No controls available")
        }
    }
}

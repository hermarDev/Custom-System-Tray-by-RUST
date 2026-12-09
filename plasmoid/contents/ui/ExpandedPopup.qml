pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

Item {
    id: popup

    required property QtObject battery
    required property QtObject powerProfile

    implicitWidth: Math.max(content.implicitWidth + 2 * Kirigami.Units.largeSpacing,
                            12 * Kirigami.Units.gridUnit)
    implicitHeight: content.implicitHeight + 2 * Kirigami.Units.largeSpacing
    Layout.minimumWidth: implicitWidth
    Layout.minimumHeight: implicitHeight

    function stateText(state: int): string {
        switch (state) {
        case 1: return qsTr("Charging")
        case 2: return qsTr("Discharging")
        case 3: return qsTr("Empty")
        case 4: return qsTr("Fully charged")
        case 5: return qsTr("Waiting to charge")
        case 6: return qsTr("Waiting to discharge")
        default: return qsTr("State unknown")
        }
    }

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

        Kirigami.Heading {
            objectName: "batteryHeading"
            level: 3
            visible: popup.battery.available
            text: qsTr("Battery %1%").arg(popup.battery.percentage)
        }

        PlasmaComponents.Label {
            objectName: "batteryState"
            visible: popup.battery.available
            text: popup.stateText(popup.battery.state)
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

        PlasmaComponents.Label {
            objectName: "emptyState"
            visible: !popup.battery.available && !popup.powerProfile.available
            text: qsTr("No controls available")
        }
    }
}

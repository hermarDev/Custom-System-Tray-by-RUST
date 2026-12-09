pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

ColumnLayout {
    id: root

    required property QtObject battery
    required property QtObject powerProfile
    signal backRequested()
    signal settingsRequested(string kcm)

    objectName: "batterySubView"
    spacing: Kirigami.Units.smallSpacing

    function durationText(seconds: int): string {
        const minutes = Math.ceil(seconds / 60)
        const hours = Math.floor(minutes / 60)
        return hours > 0 ? qsTr("%1 h %2 min").arg(hours).arg(minutes % 60)
                         : qsTr("%1 min").arg(minutes)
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
            text: qsTr("Battery")
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.battery.available
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            Layout.fillWidth: true

            Kirigami.Icon {
                objectName: "batterySubViewIcon"
                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                Layout.preferredHeight: Layout.preferredWidth
                source: root.battery.iconName
                fallback: "battery-good-symbolic"
                isMask: true
                color: root.battery.charging ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            }

            Kirigami.Heading {
                objectName: "batteryHeading"
                level: 3
                text: qsTr("Battery %1%").arg(root.battery.percentage)
            }
        }

        PlasmaComponents.Label {
            objectName: "batteryState"
            text: root.battery.stateLabel
        }

        PlasmaComponents.Label {
            objectName: "timeToEmpty"
            visible: root.battery.timeToEmpty > 0
            text: qsTr("Time to empty: %1").arg(root.durationText(root.battery.timeToEmpty))
        }

        PlasmaComponents.Label {
            objectName: "timeToFull"
            visible: root.battery.timeToFull > 0
            text: qsTr("Time to full: %1").arg(root.durationText(root.battery.timeToFull))
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: root.powerProfile.available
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
                visible: root.powerProfile.availableProfiles.includes(modelData.profile)
                text: modelData.label
                icon.name: modelData.iconName
                icon.color: checked ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                checked: root.powerProfile.activeProfile === modelData.profile
                Accessible.role: Accessible.RadioButton
                Accessible.checkable: true
                Accessible.checked: checked
                onClicked: root.powerProfile.requestProfile(modelData.profile)
            }
        }
    }

    Kirigami.InlineMessage {
        objectName: "profileDegraded"
        Layout.fillWidth: true
        visible: root.powerProfile.available && root.powerProfile.performanceDegraded.length > 0
        type: Kirigami.MessageType.Warning
        text: {
            switch (root.powerProfile.performanceDegraded) {
            case "lap-detected": return qsTr("Performance reduced while the device is on your lap")
            case "high-operating-temperature": return qsTr("Performance reduced due to high temperature")
            default: return qsTr("Performance reduced")
            }
        }
    }

    Kirigami.InlineMessage {
        objectName: "profileHold"
        Layout.fillWidth: true
        visible: root.powerProfile.available && root.powerProfile.hasHolds
        type: Kirigami.MessageType.Information
        text: qsTr("An application is holding a power profile")
    }

    PlasmaComponents.Button {
        objectName: "powerSettingsButton"
        Layout.fillWidth: true
        flat: true
        icon.name: "configure-symbolic"
        text: qsTr("Power Management Settings...")
        onClicked: root.settingsRequested("kcm_powerdevilprofilesconfig")
    }
}

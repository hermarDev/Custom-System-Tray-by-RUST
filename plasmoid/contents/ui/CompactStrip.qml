pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

PlasmaComponents.ToolButton {
    id: strip

    required property QtObject battery
    required property QtObject brightness
    required property QtObject nightLight
    required property QtObject powerProfile
    required property QtObject vault
    property bool vertical: false
    property bool expanded: false
    property bool expandedOnPress: false
    signal expansionRequested(bool expanded)

    focusPolicy: Qt.TabFocus
    padding: 0
    leftPadding: vertical ? 0 : Kirigami.Units.smallSpacing
    rightPadding: leftPadding
    Layout.minimumWidth: vertical ? 0 : implicitWidth
    Layout.minimumHeight: vertical ? implicitHeight : 0

    readonly property string batteryStatus: battery.available
        ? qsTr("Control Tray, battery %1%").arg(battery.percentage)
        : qsTr("Control Tray")

    Accessible.name: {
        const parts = [batteryStatus]
        if (profileIcon.visible)
            parts.push(profileIcon.profileLabel)
        if (vaultIndicator.visible)
            parts.push(qsTr("open vaults"))
        return parts.join(", ")
    }
    Accessible.description: !nightLightIcon.visible ? ""
        : nightLight.inhibited ? qsTr("Night Light inhibited") : qsTr("Night Light active")
    Accessible.checkable: true
    Accessible.checked: expanded

    // Plasma can dismiss an open popup on press, before the button emits clicked.
    onPressed: expandedOnPress = expanded
    onClicked: expansionRequested(!expandedOnPress)

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.NoButton
        enabled: strip.brightness.available

        property int wheelRemainder: 0

        onEnabledChanged: wheelRemainder = 0
        onWheel: wheel => {
            if (wheel.angleDelta.y === 0) {
                wheel.accepted = false
                return
            }
            wheelRemainder += wheel.angleDelta.y
            const steps = Math.trunc(wheelRemainder / 120)
            if (steps !== 0) {
                wheelRemainder -= steps * 120
                strip.brightness.stepPrimary(steps)
            }
        }
    }

    TapHandler {
        enabled: strip.nightLight.available
        acceptedButtons: Qt.MiddleButton
        onTapped: strip.nightLight.toggleInhibition()
    }

    contentItem: GridLayout {
        columns: strip.vertical ? 1 : -1
        columnSpacing: Kirigami.Units.smallSpacing
        rowSpacing: Kirigami.Units.smallSpacing

        Kirigami.Icon {
            objectName: "indicatorIcon"
            Layout.alignment: Qt.AlignCenter
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Layout.preferredWidth
            Layout.maximumWidth: Layout.preferredWidth
            Layout.maximumHeight: Layout.preferredHeight
            source: strip.battery.available ? strip.battery.iconName : "brightness-high-symbolic"
            isMask: true
            readonly property bool highlighted: strip.battery.available ? strip.battery.state === 1
                : strip.brightness.available && strip.brightness.displays.some(display => display.brightness > 0)
            color: highlighted ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
        }

        PlasmaComponents.Label {
            objectName: "stripPercentage"
            visible: strip.battery.available && !strip.vertical
            text: qsTr("%1%").arg(strip.battery.percentage)
        }

        NightLightIcon {
            id: nightLightIcon
            objectName: "nightLightIndicator"
            nightLight: strip.nightLight
            visible: nightLight.available && (shiftingTemperature || nightLight.inhibited)
        }

        Kirigami.Icon {
            id: profileIcon
            objectName: "powerProfileIcon"

            readonly property bool powerSaver: strip.powerProfile.activeProfile === "power-saver"
            readonly property string profileLabel: powerSaver ? qsTr("Power Saver") : qsTr("Performance")

            visible: strip.powerProfile.available
                && (powerSaver || strip.powerProfile.activeProfile === "performance")
            Layout.alignment: Qt.AlignCenter
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Layout.preferredWidth
            Layout.maximumWidth: Layout.preferredWidth
            Layout.maximumHeight: Layout.preferredHeight
            source: powerSaver ? "battery-profile-powersave-symbolic" : "battery-profile-performance-symbolic"
            isMask: true
            color: Kirigami.Theme.highlightColor
        }

        Kirigami.Icon {
            id: vaultIndicator
            objectName: "vaultIndicator"
            Layout.alignment: Qt.AlignCenter
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Layout.preferredWidth
            Layout.maximumWidth: Layout.preferredWidth
            Layout.maximumHeight: Layout.preferredHeight
            visible: strip.vault.available && strip.vault.hasOpenVaults
            source: "plasmavault-symbolic"
            isMask: true
            color: Kirigami.Theme.highlightColor
        }
    }
}

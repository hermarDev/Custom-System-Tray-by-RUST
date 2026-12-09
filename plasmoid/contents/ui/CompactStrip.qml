pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

GridLayout {
    id: strip

    required property QtObject audio
    required property QtObject battery
    required property QtObject bluetooth
    required property QtObject brightness
    required property QtObject dnd
    required property QtObject nightLight
    required property QtObject powerProfile
    required property QtObject vault
    required property QtObject network
    property bool vertical: false
    property bool expanded: false
    property string activeSubView: ""
    property bool expandedOnPress: false
    property string subViewOnPress: ""
    signal expansionRequested(bool expanded)
    signal subViewRequested(string subView)

    columns: vertical ? 1 : -1
    columnSpacing: Kirigami.Units.smallSpacing
    rowSpacing: Kirigami.Units.smallSpacing
    Layout.minimumWidth: vertical ? 0 : implicitWidth
    Layout.minimumHeight: vertical ? implicitHeight : 0

    // Plasma can dismiss an open popup on press, before the button emits clicked.
    function capturePressState() {
        expandedOnPress = expanded
        subViewOnPress = activeSubView
    }

    function activateTarget(target: string) {
        if (expandedOnPress && subViewOnPress === target) {
            expansionRequested(false)
        } else {
            subViewRequested(target)
            expansionRequested(true)
        }
    }

    function audioIconName(): string {
        if (strip.audio.outputMuted || strip.audio.outputVolume <= 0)
            return "audio-volume-muted-symbolic"
        if (strip.audio.outputVolume < 34)
            return "audio-volume-low-symbolic"
        if (strip.audio.outputVolume < 67)
            return "audio-volume-medium-symbolic"
        return "audio-volume-high-symbolic"
    }

    PlasmaComponents.ToolButton {
        id: audioButton
        objectName: "audioButton"
        visible: strip.audio.available && strip.audio.outputAvailable
        focusPolicy: Qt.TabFocus
        padding: 0
        leftPadding: strip.vertical ? 0 : Kirigami.Units.smallSpacing
        rightPadding: leftPadding
        Accessible.name: strip.audio.outputMuted
            ? qsTr("Audio muted")
            : qsTr("Audio %1%").arg(strip.audio.outputVolume)
        Accessible.checkable: true
        Accessible.checked: strip.expanded && strip.activeSubView === "audio"
        onPressed: strip.capturePressState()
        onClicked: strip.activateTarget("audio")

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.NoButton
            enabled: strip.audio.available && strip.audio.outputAvailable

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
                    strip.audio.stepOutputVolume(steps)
                }
            }
        }

        TapHandler {
            enabled: strip.audio.available && strip.audio.outputAvailable
            acceptedButtons: Qt.MiddleButton
            onTapped: strip.audio.toggleOutputMute()
        }

        contentItem: StripIcon {
            objectName: "audioIndicatorIcon"
            source: strip.audioIconName()
            fallback: "audio-volume-high-symbolic"
            color: (strip.expanded && strip.activeSubView === "audio") || strip.audio.outputMuted
                ? Kirigami.Theme.highlightColor
                : Kirigami.Theme.textColor
        }
    }

    PlasmaComponents.ToolButton {
        id: batteryButton
        objectName: "batteryButton"
        visible: strip.battery.available
        focusPolicy: Qt.TabFocus
        padding: 0
        leftPadding: strip.vertical ? 0 : Kirigami.Units.smallSpacing
        rightPadding: leftPadding
        Accessible.name: qsTr("Battery %1%").arg(strip.battery.percentage)
        Accessible.checkable: true
        Accessible.checked: strip.expanded && strip.activeSubView === "battery"
        onPressed: strip.capturePressState()
        onClicked: strip.activateTarget("battery")

        contentItem: GridLayout {
            columns: strip.vertical ? 1 : -1
            columnSpacing: Kirigami.Units.smallSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            StripIcon {
                objectName: "indicatorIcon"
                source: strip.battery.iconName
                fallback: "battery-good-symbolic"
                color: strip.battery.charging ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            }

            PlasmaComponents.Label {
                objectName: "stripPercentage"
                visible: strip.battery.available && !strip.vertical
                text: qsTr("%1%").arg(strip.battery.percentage)
            }
        }
    }

    StripIcon {
        id: dndIndicator
        objectName: "dndIndicator"
        visible: strip.dnd.available && strip.dnd.inhibited
        source: "notifications-disabled-symbolic"
        fallback: "notifications-symbolic"
        color: Kirigami.Theme.highlightColor
    }

    NightLightIcon {
        id: nightLightIcon
        objectName: "nightLightIndicator"
        nightLight: strip.nightLight
        visible: nightLight.available && (shiftingTemperature || nightLight.inhibited)
    }

    PlasmaComponents.ToolButton {
        id: bluetoothButton
        objectName: "bluetoothButton"
        visible: strip.bluetooth.available
        focusPolicy: Qt.TabFocus
        padding: 0
        leftPadding: strip.vertical ? 0 : Kirigami.Units.smallSpacing
        rightPadding: leftPadding
        Accessible.name: !strip.bluetooth.powered
            ? qsTr("Bluetooth off")
            : strip.bluetooth.connectedCount > 0
                ? qsTr("Bluetooth, %1 connected").arg(strip.bluetooth.connectedCount)
                : qsTr("Bluetooth on")
        Accessible.checkable: true
        Accessible.checked: strip.expanded && strip.activeSubView === "bluetooth"
        onPressed: strip.capturePressState()
        onClicked: strip.activateTarget("bluetooth")

        contentItem: StripIcon {
            objectName: "bluetoothIndicatorIcon"
            source: strip.bluetooth.powered
                ? (strip.bluetooth.connectedCount > 0
                    ? "network-bluetooth-activated-symbolic"
                    : "network-bluetooth-symbolic")
                : "network-bluetooth-offline-symbolic"
            fallback: "network-bluetooth-symbolic"
            color: strip.bluetooth.powered && strip.bluetooth.connectedCount > 0
                ? Kirigami.Theme.highlightColor
                : (strip.bluetooth.powered ? Kirigami.Theme.textColor : Kirigami.Theme.disabledTextColor)
        }
    }

    StripIcon {
        id: profileIcon
        objectName: "powerProfileIcon"

        readonly property bool powerSaver: strip.powerProfile.activeProfile === "power-saver"
        readonly property string profileLabel: powerSaver ? qsTr("Power Saver") : qsTr("Performance")

        visible: strip.powerProfile.available
            && (powerSaver || strip.powerProfile.activeProfile === "performance")
        source: powerSaver ? "battery-profile-powersave-symbolic" : "battery-profile-performance-symbolic"
        color: Kirigami.Theme.highlightColor
    }

    StripIcon {
        id: vaultIndicator
        objectName: "vaultIndicator"
        visible: strip.vault.available && strip.vault.hasOpenVaults
        source: "plasmavault-symbolic"
        color: Kirigami.Theme.highlightColor
    }

    PlasmaComponents.ToolButton {
        id: networkButton
        objectName: "networkButton"
        visible: strip.network.available
        focusPolicy: Qt.TabFocus
        padding: 0
        leftPadding: strip.vertical ? 0 : Kirigami.Units.smallSpacing
        rightPadding: leftPadding
        Accessible.name: strip.network.connected && strip.network.activeSsid.length > 0
            ? qsTr("Wi-Fi %1").arg(strip.network.activeSsid)
            : qsTr("Wi-Fi")
        Accessible.checkable: true
        Accessible.checked: strip.expanded && strip.activeSubView === "network"
        onPressed: strip.capturePressState()
        onClicked: strip.activateTarget("network")

        contentItem: StripIcon {
            objectName: "networkIndicatorIcon"
            source: strip.network.iconName
            fallback: "network-wireless-symbolic"
            color: strip.network.connected || strip.network.hotspotActive
                ? Kirigami.Theme.highlightColor
                : Kirigami.Theme.textColor
        }
    }

    PlasmaComponents.ToolButton {
        id: controlCenterButton
        objectName: "controlCenterButton"
        focusPolicy: Qt.TabFocus
        padding: 0
        leftPadding: strip.vertical ? 0 : Kirigami.Units.smallSpacing
        rightPadding: leftPadding

        readonly property string batteryStatus: strip.battery.available
            ? qsTr("Control Tray, battery %1%").arg(strip.battery.percentage)
            : qsTr("Control Tray")

        Accessible.name: {
            const parts = [batteryStatus]
            if (dndIndicator.visible)
                parts.push(qsTr("Do Not Disturb"))
            if (profileIcon.visible)
                parts.push(profileIcon.profileLabel)
            if (vaultIndicator.visible)
                parts.push(qsTr("open vaults"))
            return parts.join(", ")
        }
        Accessible.description: !nightLightIcon.visible ? ""
            : strip.nightLight.inhibited ? qsTr("Night Light inhibited") : qsTr("Night Light active")
        Accessible.checkable: true
        Accessible.checked: strip.expanded && strip.activeSubView === ""

        onPressed: strip.capturePressState()
        onClicked: strip.activateTarget("")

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

        contentItem: StripIcon {
            objectName: "controlCenterIcon"
            source: "configure-symbolic"
            fallback: "preferences-system-symbolic"
            color: strip.expanded && strip.activeSubView === ""
                ? Kirigami.Theme.highlightColor
                : Kirigami.Theme.textColor
        }
    }
}

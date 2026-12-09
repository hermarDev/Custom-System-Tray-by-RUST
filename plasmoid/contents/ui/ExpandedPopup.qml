pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

Item {
    id: popup

    required property QtObject battery
    required property QtObject nightLight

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

        PlasmaComponents.Label {
            objectName: "emptyState"
            visible: !popup.battery.available && !popup.nightLight.available
            text: qsTr("No controls available")
        }
    }
}

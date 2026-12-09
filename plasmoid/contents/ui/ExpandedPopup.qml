pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

Item {
    id: popup

    required property QtObject battery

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

        PlasmaComponents.Label {
            objectName: "emptyState"
            visible: !popup.battery.available
            text: qsTr("No controls available")
        }
    }
}

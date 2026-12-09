pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

PlasmaComponents.ToolButton {
    id: strip

    required property QtObject battery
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
        ? qsTr("Control Tray, battery %1%").arg(battery.percentage) : qsTr("Control Tray")
    Accessible.name: vaultIndicator.visible ? qsTr("%1, open vaults").arg(batteryStatus) : batteryStatus
    Accessible.checkable: true
    Accessible.checked: expanded

    // Plasma can dismiss an open popup on press, before the button emits clicked.
    onPressed: expandedOnPress = expanded
    onClicked: expansionRequested(!expandedOnPress)

    contentItem: GridLayout {
        columns: strip.vertical ? 1 : -1
        rowSpacing: Kirigami.Units.smallSpacing
        columnSpacing: Kirigami.Units.smallSpacing

        Kirigami.Icon {
            objectName: "indicatorIcon"
            Layout.alignment: Qt.AlignCenter
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Layout.preferredWidth
            Layout.maximumWidth: Layout.preferredWidth
            Layout.maximumHeight: Layout.preferredHeight
            source: strip.battery.available ? strip.battery.iconName : "brightness-high-symbolic"
            isMask: true
            color: strip.battery.available && strip.battery.state === 1
                ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
        }

        PlasmaComponents.Label {
            objectName: "stripPercentage"
            visible: strip.battery.available && !strip.vertical
            text: qsTr("%1%").arg(strip.battery.percentage)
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

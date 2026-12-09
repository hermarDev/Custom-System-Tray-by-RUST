pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as Templates
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

Item {
    id: popup

    required property QtObject battery
    required property QtObject vault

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

        Kirigami.Heading {
            level: 3
            visible: vaultRows.count > 0
            text: qsTr("Plasma Vault")
        }

        PlasmaComponents.ScrollView {
            id: vaultScroll
            objectName: "vaultScroll"
            visible: vaultRows.count > 0
            Layout.fillWidth: true
            Layout.preferredWidth: vaultList.implicitWidth + leftPadding + rightPadding
            Layout.preferredHeight: Math.min(implicitHeight, 12 * Kirigami.Units.gridUnit)
            contentWidth: availableWidth
            contentHeight: vaultList.implicitHeight
            Templates.ScrollBar.horizontal.policy: Templates.ScrollBar.AlwaysOff
            onContentHeightChanged: contentItem.returnToBounds()

            function revealRow(row: Item) {
                const view = contentItem
                const bottom = row.y + row.height
                if (row.y < view.contentY)
                    view.contentY = row.y
                else if (bottom > view.contentY + view.height)
                    view.contentY = bottom - view.height
            }

            ColumnLayout {
                id: vaultList
                width: vaultScroll.availableWidth
                spacing: Kirigami.Units.smallSpacing

                Repeater {
                    id: vaultRows
                    objectName: "vaultRows"
                    model: popup.vault.available ? popup.vault.entries : []

                    delegate: RowLayout {
                        id: vaultRow
                        required property var modelData
                        Layout.fillWidth: true

                        PlasmaComponents.Label {
                            objectName: "vaultName"
                            Layout.fillWidth: true
                            Layout.preferredWidth: 9 * Kirigami.Units.gridUnit
                            text: vaultRow.modelData.name
                            textFormat: Text.PlainText
                            elide: Text.ElideRight
                        }

                        PlasmaComponents.Button {
                            objectName: "vaultToggle"
                            enabled: vaultRow.modelData.canToggle
                            text: vaultRow.modelData.opened ? qsTr("Close") : qsTr("Open")
                            icon.name: vaultRow.modelData.opened ? "object-unlocked-symbolic" : "object-locked-symbolic"
                            icon.color: vaultRow.modelData.opened ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                            Accessible.name: vaultRow.modelData.opened ? qsTr("Close %1").arg(vaultRow.modelData.name)
                                                                       : qsTr("Open %1").arg(vaultRow.modelData.name)
                            onActiveFocusChanged: if (activeFocus) vaultScroll.revealRow(vaultRow)
                            onClicked: {
                                if (vaultRow.modelData.opened)
                                    popup.vault.closeVault(vaultRow.modelData.device)
                                else
                                    popup.vault.openVault(vaultRow.modelData.device)
                            }
                        }

                        PlasmaComponents.Button {
                            objectName: "vaultFileManager"
                            visible: vaultRow.modelData.opened
                            text: qsTr("Open in File Manager")
                            Accessible.name: qsTr("Open %1 in File Manager").arg(vaultRow.modelData.name)
                            onActiveFocusChanged: if (activeFocus) vaultScroll.revealRow(vaultRow)
                            onClicked: popup.vault.openVaultInFileManager(vaultRow.modelData.device)
                        }
                    }
                }
            }
        }

        PlasmaComponents.Label {
            objectName: "emptyState"
            visible: !popup.battery.available && vaultRows.count === 0
            text: qsTr("No controls available")
        }
    }
}

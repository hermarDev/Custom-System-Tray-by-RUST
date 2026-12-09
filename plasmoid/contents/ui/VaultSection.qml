pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import QtQuick.Templates as Templates
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

ColumnLayout {
    id: root

    required property QtObject vault
    readonly property int count: vaultRows.count

    Layout.fillWidth: true
    spacing: Kirigami.Units.smallSpacing
    visible: vaultRows.count > 0

    Kirigami.Heading {
        level: 3
        text: qsTr("Plasma Vault")
    }

    PlasmaComponents.ScrollView {
        id: vaultScroll
        objectName: "vaultScroll"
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
                model: root.vault.available ? root.vault.entries : []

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
                                root.vault.closeVault(vaultRow.modelData.device)
                            else
                                root.vault.openVault(vaultRow.modelData.device)
                        }
                    }

                    PlasmaComponents.Button {
                        objectName: "vaultFileManager"
                        visible: vaultRow.modelData.opened
                        text: qsTr("Open in File Manager")
                        Accessible.name: qsTr("Open %1 in File Manager").arg(vaultRow.modelData.name)
                        onActiveFocusChanged: if (activeFocus) vaultScroll.revealRow(vaultRow)
                        onClicked: root.vault.openVaultInFileManager(vaultRow.modelData.device)
                    }
                }
            }
        }
    }
}

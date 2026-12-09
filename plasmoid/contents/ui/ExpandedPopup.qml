pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents
import "TrayUtils.js" as TrayUtils

Item {
    id: popup

    required property QtObject audio
    required property QtObject battery
    required property QtObject bluetooth
    required property QtObject brightness
    required property QtObject dnd
    required property QtObject nightLight
    required property QtObject powerProfile
    required property QtObject vault
    required property QtObject network
    required property QtObject powerAction
    property string activeSubView: ""
    property bool pinned: false
    signal subViewRequested(string subView)
    signal settingsRequested(string kcm)

    implicitWidth: Math.min(420, Math.max(360, 22 * Kirigami.Units.gridUnit))
    implicitHeight: (stackView.currentItem ? stackView.currentItem.implicitHeight : 12 * Kirigami.Units.gridUnit)
                    + 2 * Kirigami.Units.largeSpacing
    Layout.minimumWidth: 360
    Layout.maximumWidth: 420
    Layout.preferredWidth: implicitWidth
    Layout.minimumHeight: implicitHeight

    function syncSubView() {
        const subViews = {
            battery: { component: batterySubViewComponent, objectName: "batterySubView" },
            bluetooth: { component: bluetoothSubViewComponent, objectName: "bluetoothSubView" },
            network: { component: networkSubViewComponent, objectName: "networkSubView" },
            audio: { component: audioSubViewComponent, objectName: "audioSubView" },
        }
        const entry = Object.prototype.hasOwnProperty.call(subViews, activeSubView)
            ? subViews[activeSubView]
            : null
        if (!entry) {
            if (stackView.depth > 1)
                stackView.pop(null)
            return
        }
        if (stackView.depth === 1) {
            stackView.push(entry.component)
        } else if (stackView.currentItem && stackView.currentItem.objectName !== entry.objectName) {
            stackView.replace(entry.component)
        }
    }

    onActiveSubViewChanged: syncSubView()
    Component.onCompleted: syncSubView()

    QQC2.StackView {
        id: stackView
        objectName: "stackView"
        anchors.fill: parent
        anchors.margins: Kirigami.Units.largeSpacing
        initialItem: homePageComponent
        pushEnter: Transition {}
        pushExit: Transition {}
        popEnter: Transition {}
        popExit: Transition {}
        replaceEnter: Transition {}
        replaceExit: Transition {}
    }

    Component {
        id: homePageComponent

        ColumnLayout {
            id: homeContent
            readonly property bool hasPowerActions: popup.powerAction.available
                && (popup.powerAction.canLock || popup.powerAction.canSuspend
                    || popup.powerAction.canHibernate || popup.powerAction.canPowerOff)
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                objectName: "popupHeader"
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Heading {
                    objectName: "popupTitle"
                    Layout.fillWidth: true
                    level: 3
                    text: qsTr("Control Center")
                }

                PlasmaComponents.ToolButton {
                    objectName: "pinButton"
                    checkable: true
                    checked: popup.pinned
                    icon.name: "window-pin-symbolic"
                    Accessible.name: qsTr("Keep popup open")
                    onClicked: popup.pinned = checked
                }

                PlasmaComponents.ToolButton {
                    objectName: "settingsButton"
                    icon.name: "settings-configure-symbolic"
                    Accessible.name: qsTr("Open System Settings")
                    onClicked: popup.settingsRequested("")
                }
            }

            QuickToggleGrid {
                bluetooth: popup.bluetooth
                network: popup.network
                nightLight: popup.nightLight
                dnd: popup.dnd
                onSubViewRequested: subView => popup.subViewRequested(subView)
                onSettingsRequested: kcm => popup.settingsRequested(kcm)
            }

            BrightnessSection {
                brightness: popup.brightness
            }

            AudioSection {
                audio: popup.audio
                onSubViewRequested: subView => popup.subViewRequested(subView)
            }

            PlasmaComponents.Button {
                id: batteryCard
                objectName: "batteryCard"
                Layout.fillWidth: true
                visible: popup.battery.available || popup.powerProfile.available
                Accessible.name: batteryCardTitle.text
                onClicked: popup.subViewRequested("battery")

                contentItem: RowLayout {
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Icon {
                        objectName: "batteryPopupIcon"
                        Layout.preferredWidth: Kirigami.Units.iconSizes.small
                        Layout.preferredHeight: Layout.preferredWidth
                        source: popup.battery.available ? popup.battery.iconName : "battery-profile-balanced-symbolic"
                        fallback: "battery-good-symbolic"
                        isMask: true
                        color: popup.battery.available && popup.battery.charging
                            ? Kirigami.Theme.highlightColor
                            : Kirigami.Theme.textColor
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        PlasmaComponents.Label {
                            id: batteryCardTitle
                            objectName: "batteryCardTitle"
                            Layout.fillWidth: true
                            text: popup.battery.available
                                ? qsTr("Battery %1%").arg(popup.battery.percentage)
                                : qsTr("Power Profile")
                            font.bold: true
                            elide: Text.ElideRight
                        }

                        PlasmaComponents.Label {
                            objectName: "batteryCardSubtitle"
                            Layout.fillWidth: true
                            text: {
                                if (!popup.battery.available)
                                    return popup.powerProfile.activeProfile
                                if (popup.battery.timeToEmpty > 0)
                                    return qsTr("%1 · %2 remaining").arg(popup.battery.stateLabel).arg(TrayUtils.durationText(popup.battery.timeToEmpty))
                                if (popup.battery.timeToFull > 0)
                                    return qsTr("%1 · %2 until full").arg(popup.battery.stateLabel).arg(TrayUtils.durationText(popup.battery.timeToFull))
                                return popup.battery.stateLabel
                            }
                            color: Kirigami.Theme.disabledTextColor
                            elide: Text.ElideRight
                        }
                    }

                    Kirigami.Icon {
                        Layout.preferredWidth: Kirigami.Units.iconSizes.small
                        Layout.preferredHeight: Layout.preferredWidth
                        source: "go-next-symbolic"
                        isMask: true
                    }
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
                visible: !popup.audio.available && !popup.battery.available && !popup.bluetooth.available
                    && !popup.brightness.available && !popup.dnd.available
                    && !popup.nightLight.available && !popup.powerProfile.available
                    && !popup.network.available && !popup.network.airplaneModeAvailable
                    && !homeContent.hasPowerActions && vaultSection.count === 0
                text: qsTr("No controls available")
            }

            RowLayout {
                id: powerActionsRow
                objectName: "powerActionsRow"
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing
                visible: homeContent.hasPowerActions

                PlasmaComponents.Button {
                    objectName: "lockButton"
                    Layout.fillWidth: true
                    visible: popup.powerAction.canLock
                    display: QQC2.AbstractButton.TextUnderIcon
                    icon.name: "system-lock-screen-symbolic"
                    text: qsTr("Lock")
                    Accessible.name: qsTr("Lock")
                    onClicked: popup.powerAction.lock()
                }

                PlasmaComponents.Button {
                    objectName: "sleepButton"
                    Layout.fillWidth: true
                    visible: popup.powerAction.canSuspend
                    display: QQC2.AbstractButton.TextUnderIcon
                    icon.name: "system-suspend-symbolic"
                    text: qsTr("Sleep")
                    Accessible.name: qsTr("Sleep")
                    onClicked: popup.powerAction.sleep()
                }

                PlasmaComponents.Button {
                    objectName: "hibernateButton"
                    Layout.fillWidth: true
                    visible: popup.powerAction.canHibernate
                    display: QQC2.AbstractButton.TextUnderIcon
                    icon.name: "system-hibernate-symbolic"
                    text: qsTr("Hibernate")
                    Accessible.name: qsTr("Hibernate")
                    onClicked: popup.powerAction.hibernate()
                }

                PlasmaComponents.Button {
                    objectName: "powerOffButton"
                    Layout.fillWidth: true
                    visible: popup.powerAction.canPowerOff
                    display: QQC2.AbstractButton.TextUnderIcon
                    icon.name: "system-shutdown-symbolic"
                    text: qsTr("Power Off")
                    Accessible.name: qsTr("Power Off")
                    onClicked: popup.powerAction.powerOff()
                }
            }
        }
    }

    Component {
        id: audioSubViewComponent

        AudioSubView {
            audio: popup.audio
            onBackRequested: popup.subViewRequested("")
            onSettingsRequested: kcm => popup.settingsRequested(kcm)
        }
    }

    Component {
        id: batterySubViewComponent

        BatterySubView {
            battery: popup.battery
            powerProfile: popup.powerProfile
            onBackRequested: popup.subViewRequested("")
            onSettingsRequested: kcm => popup.settingsRequested(kcm)
        }
    }

    Component {
        id: bluetoothSubViewComponent

        BluetoothSubView {
            bluetooth: popup.bluetooth
            onBackRequested: popup.subViewRequested("")
            onSettingsRequested: kcm => popup.settingsRequested(kcm)
        }
    }

    Component {
        id: networkSubViewComponent

        NetworkSubView {
            network: popup.network
            onBackRequested: popup.subViewRequested("")
            onSettingsRequested: kcm => popup.settingsRequested(kcm)
        }
    }
}

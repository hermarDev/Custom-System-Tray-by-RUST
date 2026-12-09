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
    required property QtObject airplaneMode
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

            GridLayout {
                objectName: "quickToggleGrid"
                Layout.fillWidth: true
                columns: 2
                columnSpacing: Kirigami.Units.smallSpacing
                rowSpacing: Kirigami.Units.smallSpacing
                visible: popup.network.available || popup.bluetooth.available || popup.nightLight.available || popup.dnd.available || popup.airplaneMode.available

                RowLayout {
                    id: bluetoothTile
                    objectName: "bluetoothTile"
                    Layout.fillWidth: true
                    visible: popup.bluetooth.available
                    spacing: 2

                    PlasmaComponents.Button {
                        id: bluetoothPowerButton
                        objectName: "bluetoothPowerButton"
                        Layout.fillHeight: true
                        checkable: true
                        checked: popup.bluetooth.powered
                        icon.name: popup.bluetooth.powered
                            ? "network-bluetooth-activated-symbolic"
                            : "network-bluetooth-offline-symbolic"
                        icon.color: checked ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                        Accessible.name: qsTr("Toggle Bluetooth")
                        onClicked: popup.bluetooth.togglePower()
                    }

                    PlasmaComponents.Button {
                        id: bluetoothSubViewButton
                        objectName: "bluetoothSubViewButton"
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Accessible.name: qsTr("Bluetooth")
                        Accessible.description: bluetoothStatusLabel.text
                        onClicked: popup.subViewRequested("bluetooth")

                        contentItem: RowLayout {
                            spacing: Kirigami.Units.smallSpacing

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0

                                PlasmaComponents.Label {
                                    Layout.fillWidth: true
                                    text: qsTr("Bluetooth")
                                    font.bold: true
                                    elide: Text.ElideRight
                                }

                                PlasmaComponents.Label {
                                    id: bluetoothStatusLabel
                                    objectName: "bluetoothStatus"
                                    Layout.fillWidth: true
                                    text: {
                                        if (!popup.bluetooth.powered)
                                            return qsTr("Off")
                                        if (popup.bluetooth.connectedCount > 0)
                                            return qsTr("%1 connected").arg(popup.bluetooth.connectedCount)
                                        return qsTr("On")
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
                }

                RowLayout {
                    id: networkTile
                    objectName: "networkTile"
                    Layout.fillWidth: true
                    spacing: 1
                    visible: popup.network.available

                    readonly property bool wifiActive: popup.network.wifiEnabled && popup.network.wifiHardwareEnabled

                    PlasmaComponents.Button {
                        objectName: "networkToggleButton"
                        Layout.fillHeight: true
                        checkable: true
                        checked: networkTile.wifiActive
                        enabled: popup.network.wifiHardwareEnabled
                        icon.name: popup.network.iconName
                        icon.color: checked ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                        Accessible.name: qsTr("Toggle Wi-Fi")
                        onClicked: popup.network.toggleWifi()
                    }

                    PlasmaComponents.Button {
                        objectName: "networkSubViewButton"
                        Layout.fillWidth: true
                        checkable: true
                        checked: popup.network.connected
                        Accessible.name: qsTr("Wi-Fi networks")
                        Accessible.description: networkStatusLabel.text
                        onClicked: popup.subViewRequested("network")

                        contentItem: RowLayout {
                            spacing: Kirigami.Units.smallSpacing

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0

                                PlasmaComponents.Label {
                                    Layout.fillWidth: true
                                    text: qsTr("Wi-Fi")
                                    font.bold: true
                                    elide: Text.ElideRight
                                }

                                PlasmaComponents.Label {
                                    id: networkStatusLabel
                                    objectName: "networkStatus"
                                    Layout.fillWidth: true
                                    text: {
                                        if (!popup.network.wifiHardwareEnabled)
                                            return qsTr("Hardware off")
                                        if (!popup.network.wifiEnabled)
                                            return qsTr("Off")
                                        if (popup.network.hotspotActive)
                                            return qsTr("Hotspot")
                                        if (popup.network.connecting)
                                            return qsTr("Connecting...")
                                        if (popup.network.connected && popup.network.activeSsid.length > 0)
                                            return popup.network.activeSsid
                                        return qsTr("Disconnected")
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
                }

                PlasmaComponents.Button {
                    id: hotspotTile
                    objectName: "hotspotTile"
                    Layout.fillWidth: true
                    visible: popup.network.available
                    checkable: true
                    checked: popup.network.hotspotActive
                    enabled: popup.network.wifiHardwareEnabled
                    Accessible.name: qsTr("Hotspot")
                    Accessible.description: hotspotStatusLabel.text
                    onClicked: {
                        if (popup.network.hasHotspotProfile)
                            popup.network.toggleHotspot()
                        else
                            popup.settingsRequested("kcm_networkmanagement")
                    }

                    contentItem: RowLayout {
                        spacing: Kirigami.Units.smallSpacing

                        Kirigami.Icon {
                            Layout.preferredWidth: Kirigami.Units.iconSizes.small
                            Layout.preferredHeight: Layout.preferredWidth
                            source: "network-wireless-hotspot-symbolic"
                            fallback: "network-wireless-symbolic"
                            isMask: true
                            color: popup.network.hotspotActive ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 0

                            PlasmaComponents.Label {
                                Layout.fillWidth: true
                                text: qsTr("Hotspot")
                                font.bold: true
                                elide: Text.ElideRight
                            }

                            PlasmaComponents.Label {
                                id: hotspotStatusLabel
                                objectName: "hotspotStatus"
                                Layout.fillWidth: true
                                text: {
                                    if (popup.network.hotspotActive)
                                        return qsTr("On")
                                    return popup.network.hasHotspotProfile ? qsTr("Off") : qsTr("Setup...")
                                }
                                color: Kirigami.Theme.disabledTextColor
                                elide: Text.ElideRight
                            }
                        }
                    }
                }

                PlasmaComponents.Button {
                    id: nightLightTile
                    objectName: "nightLightTile"
                    Layout.fillWidth: true
                    visible: popup.nightLight.available
                    checkable: true
                    checked: popup.nightLight.enabled && !popup.nightLight.inhibited
                    Accessible.name: qsTr("Night Light")
                    Accessible.description: nightLightStatusLabel.text
                    onClicked: popup.nightLight.toggleInhibition()

                    contentItem: RowLayout {
                        spacing: Kirigami.Units.smallSpacing

                        NightLightIcon {
                            id: nightLightIcon
                            objectName: "nightLightPopupIcon"
                            nightLight: popup.nightLight
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 0

                            PlasmaComponents.Label {
                                Layout.fillWidth: true
                                text: qsTr("Night Light")
                                font.bold: true
                                elide: Text.ElideRight
                            }

                            PlasmaComponents.Label {
                                id: nightLightStatusLabel
                                objectName: "nightLightStatus"
                                Layout.fillWidth: true
                                text: {
                                    if (popup.nightLight.inhibited)
                                        return qsTr("Inhibited")
                                    if (nightLightIcon.shiftingTemperature)
                                        return qsTr("%1 K").arg(popup.nightLight.currentTemperature)
                                    return popup.nightLight.enabled ? qsTr("Idle") : qsTr("Off")
                                }
                                color: Kirigami.Theme.disabledTextColor
                                elide: Text.ElideRight
                            }
                        }
                    }
                }

                PlasmaComponents.Button {
                    id: dndTile
                    objectName: "dndTile"
                    Layout.fillWidth: true
                    visible: popup.dnd.available
                    checkable: true
                    checked: popup.dnd.inhibited
                    Accessible.name: qsTr("Do Not Disturb")
                    Accessible.description: dndStatusLabel.text
                    onClicked: popup.dnd.toggle()

                    contentItem: RowLayout {
                        spacing: Kirigami.Units.smallSpacing

                        Kirigami.Icon {
                            Layout.preferredWidth: Kirigami.Units.iconSizes.small
                            Layout.preferredHeight: Layout.preferredWidth
                            source: popup.dnd.inhibited
                                ? "notifications-disabled-symbolic"
                                : "notifications-symbolic"
                            isMask: true
                            color: popup.dnd.inhibited
                                ? Kirigami.Theme.highlightColor
                                : Kirigami.Theme.textColor
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 0

                            PlasmaComponents.Label {
                                Layout.fillWidth: true
                                text: qsTr("Do Not Disturb")
                                font.bold: true
                                elide: Text.ElideRight
                            }

                            PlasmaComponents.Label {
                                id: dndStatusLabel
                                objectName: "dndStatus"
                                Layout.fillWidth: true
                                text: {
                                    if (!popup.dnd.inhibited)
                                        return qsTr("Off")
                                    return popup.dnd.manual ? qsTr("On") : qsTr("Inhibited")
                                }
                                color: Kirigami.Theme.disabledTextColor
                                elide: Text.ElideRight
                            }
                        }
                    }
                }

                PlasmaComponents.Button {
                    id: airplaneModeTile
                    objectName: "airplaneModeTile"
                    Layout.fillWidth: true
                    visible: popup.airplaneMode.available
                    checkable: true
                    checked: popup.airplaneMode.active
                    Accessible.name: qsTr("Airplane Mode")
                    Accessible.description: airplaneModeStatusLabel.text
                    onClicked: popup.airplaneMode.toggle()

                    contentItem: RowLayout {
                        spacing: Kirigami.Units.smallSpacing

                        Kirigami.Icon {
                            Layout.preferredWidth: Kirigami.Units.iconSizes.small
                            Layout.preferredHeight: Layout.preferredWidth
                            source: "airplane-mode-symbolic"
                            fallback: "network-wireless-disconnected-symbolic"
                            isMask: true
                            color: popup.airplaneMode.active ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 0

                            PlasmaComponents.Label {
                                Layout.fillWidth: true
                                text: qsTr("Airplane Mode")
                                font.bold: true
                                elide: Text.ElideRight
                            }

                            PlasmaComponents.Label {
                                id: airplaneModeStatusLabel
                                objectName: "airplaneModeStatus"
                                Layout.fillWidth: true
                                text: popup.airplaneMode.active ? qsTr("On") : qsTr("Off")
                                color: Kirigami.Theme.disabledTextColor
                                elide: Text.ElideRight
                            }
                        }
                    }
                }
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
                    && !popup.network.available && !popup.airplaneMode.available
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

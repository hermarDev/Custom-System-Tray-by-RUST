pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

Item {
    id: popup

    required property QtObject battery
    required property QtObject brightness
    required property QtObject nightLight
    required property QtObject powerProfile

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

        ColumnLayout {
            objectName: "brightnessSection"
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing
            visible: popup.brightness.available

            Kirigami.Heading {
                level: 3
                text: qsTr("Screen Brightness")
            }

            Repeater {
                // Keep the sliders alive when a brightness value changes.
                model: popup.brightness.displays.length

                delegate: ColumnLayout {
                    id: row

                    required property int index
                    readonly property var display: popup.brightness.displays[index]
                    spacing: Kirigami.Units.smallSpacing

                    PlasmaComponents.Label {
                        objectName: "displayLabel" + row.index
                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        visible: popup.brightness.displays.length > 1
                        text: row.display?.label ?? ""
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                    }

                    RowLayout {
                        Kirigami.Icon {
                            objectName: "brightnessLow" + row.index
                            Layout.preferredWidth: Kirigami.Units.iconSizes.small
                            Layout.preferredHeight: Layout.preferredWidth
                            source: "brightness-low-symbolic"
                        }

                        PlasmaComponents.Slider {
                            id: slider
                            objectName: "brightnessSlider" + row.index
                            Layout.fillWidth: true
                            from: 0
                            to: row.display?.maximum ?? 1
                            value: row.display?.brightness ?? 0
                            stepSize: 1
                            snapMode: PlasmaComponents.Slider.SnapAlways
                            live: false
                            Accessible.name: row.display?.label || qsTr("Screen Brightness")

                            property string pressedDisplay: ""

                            function commitValue() {
                                if (row.display) {
                                    popup.brightness.setBrightness(row.display.id, Math.round(value))
                                }
                            }

                            onPressedChanged: {
                                if (pressed) {
                                    pressedDisplay = row.display?.id ?? ""
                                } else if (pressedDisplay === row.display?.id) {
                                    commitValue()
                                }
                            }
                            onMoved: {
                                if (!pressed) {
                                    commitValue()
                                }
                            }
                        }

                        Kirigami.Icon {
                            objectName: "brightnessHigh" + row.index
                            Layout.preferredWidth: Kirigami.Units.iconSizes.small
                            Layout.preferredHeight: Layout.preferredWidth
                            source: "brightness-high-symbolic"
                            isMask: true
                            color: slider.position > 0 ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                        }

                        PlasmaComponents.Label {
                            id: percentage
                            objectName: "brightnessPercentage" + row.index
                            Layout.minimumWidth: fontMetrics.advanceWidth(qsTr("%1%").arg(100))
                            horizontalAlignment: Text.AlignRight
                            text: qsTr("%1%").arg(Math.round(slider.position * 100))

                            FontMetrics {
                                id: fontMetrics
                                font: percentage.font
                            }
                        }
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            visible: popup.powerProfile.available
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
                    visible: popup.powerProfile.availableProfiles.includes(modelData.profile)
                    text: modelData.label
                    icon.name: modelData.iconName
                    icon.color: checked ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                    checked: popup.powerProfile.activeProfile === modelData.profile
                    Accessible.role: Accessible.RadioButton
                    Accessible.checkable: true
                    Accessible.checked: checked
                    onClicked: popup.powerProfile.requestProfile(modelData.profile)
                }
            }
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

        Kirigami.InlineMessage {
            objectName: "profileDegraded"
            Layout.fillWidth: true
            visible: popup.powerProfile.available && popup.powerProfile.performanceDegraded.length > 0
            type: Kirigami.MessageType.Warning
            text: {
                switch (popup.powerProfile.performanceDegraded) {
                case "lap-detected": return qsTr("Performance reduced while the device is on your lap")
                case "high-operating-temperature": return qsTr("Performance reduced due to high temperature")
                default: return qsTr("Performance reduced")
                }
            }
        }

        Kirigami.InlineMessage {
            objectName: "profileHold"
            Layout.fillWidth: true
            visible: popup.powerProfile.available && popup.powerProfile.hasHolds
            type: Kirigami.MessageType.Information
            text: qsTr("An application is holding a power profile")
        }

        PlasmaComponents.Label {
            objectName: "emptyState"
            visible: !popup.battery.available && !popup.brightness.available && !popup.nightLight.available && !popup.powerProfile.available
            text: qsTr("No controls available")
        }
    }
}

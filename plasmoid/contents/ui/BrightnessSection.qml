pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

ColumnLayout {
    id: root

    required property QtObject brightness

    objectName: "brightnessSection"
    Layout.fillWidth: true
    spacing: Kirigami.Units.smallSpacing
    visible: root.brightness.available

    Kirigami.Heading {
        level: 3
        text: qsTr("Screen Brightness")
    }

    Repeater {
        // Keep the sliders alive when a brightness value changes.
        model: root.brightness.displays.length

        delegate: ColumnLayout {
            id: row

            required property int index
            readonly property var display: root.brightness.displays[index]
            spacing: Kirigami.Units.smallSpacing

            PlasmaComponents.Label {
                objectName: "displayLabel" + row.index
                Layout.fillWidth: true
                Layout.preferredWidth: 0
                visible: root.brightness.displays.length > 1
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
                    stepSize: 1
                    snapMode: PlasmaComponents.Slider.SnapAlways
                    live: false
                    Accessible.name: row.display?.label || qsTr("Screen Brightness")

                    Binding on value {
                        when: !slider.pressed
                        value: row.display?.brightness ?? 0
                        restoreMode: Binding.RestoreNone
                    }

                    property string pressedDisplay: ""

                    function commitValue() {
                        if (row.display) {
                            root.brightness.setBrightness(row.display.id, Math.round(value))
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

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

ColumnLayout {
    id: root

    required property QtObject audio
    property string activeTab: "outputs"
    signal backRequested()
    signal settingsRequested(string kcm)

    readonly property var currentDevices: activeTab === "outputs"
        ? (audio.outputs ?? [])
        : (audio.inputs ?? [])

    function deviceIconName(isOutput: bool, volume: int, muted: bool): string {
        if (!isOutput) {
            return muted
                ? "microphone-sensitivity-muted-symbolic"
                : "microphone-sensitivity-high-symbolic"
        }
        if (muted || volume <= 0)
            return "audio-volume-muted-symbolic"
        if (volume < 34)
            return "audio-volume-low-symbolic"
        if (volume < 67)
            return "audio-volume-medium-symbolic"
        return "audio-volume-high-symbolic"
    }

    objectName: "audioSubView"
    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        PlasmaComponents.ToolButton {
            objectName: "backButton"
            icon.name: "go-previous-symbolic"
            Accessible.name: qsTr("Back")
            onClicked: root.backRequested()
        }

        Kirigami.Heading {
            Layout.fillWidth: true
            level: 3
            text: qsTr("Audio")
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: 0

        PlasmaComponents.Button {
            objectName: "outputsTab"
            Layout.fillWidth: true
            text: qsTr("Outputs")
            checkable: true
            checked: root.activeTab === "outputs"
            onClicked: root.activeTab = "outputs"
        }

        PlasmaComponents.Button {
            objectName: "inputsTab"
            Layout.fillWidth: true
            text: qsTr("Inputs")
            checkable: true
            checked: root.activeTab === "inputs"
            onClicked: root.activeTab = "inputs"
        }

        PlasmaComponents.Button {
            objectName: "appsTab"
            Layout.fillWidth: true
            text: qsTr("Apps")
            checkable: true
            checked: root.activeTab === "apps"
            onClicked: root.activeTab = "apps"
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.activeTab !== "apps"
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: root.currentDevices

            delegate: ColumnLayout {
                id: deviceRow

                required property int index
                required property var modelData
                readonly property bool isOutput: root.activeTab === "outputs"
                readonly property string deviceName: modelData?.name ?? ""
                readonly property string deviceDescription: modelData?.description ?? ""
                readonly property int deviceVolume: modelData?.volume ?? 0
                readonly property bool deviceMuted: Boolean(modelData?.muted)
                readonly property bool deviceDefault: Boolean(modelData?.isDefault)

                objectName: (isOutput ? "outputDeviceRow" : "inputDeviceRow") + index
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing / 2

                PlasmaComponents.RadioButton {
                    objectName: (deviceRow.isOutput ? "outputDefaultRadio" : "inputDefaultRadio") + deviceRow.index
                    Layout.fillWidth: true
                    checked: deviceRow.deviceDefault
                    text: deviceRow.deviceDescription
                    onClicked: {
                        if (deviceRow.isOutput)
                            root.audio.setDefaultSink(deviceRow.deviceName)
                        else
                            root.audio.setDefaultSource(deviceRow.deviceName)
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    PlasmaComponents.ToolButton {
                        objectName: (deviceRow.isOutput ? "outputDeviceMute" : "inputDeviceMute") + deviceRow.index
                        checkable: true
                        checked: deviceRow.deviceMuted
                        icon.name: root.deviceIconName(deviceRow.isOutput, deviceRow.deviceVolume, deviceRow.deviceMuted)
                        icon.color: deviceRow.deviceMuted ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                        Accessible.name: deviceRow.deviceMuted ? qsTr("Unmute") : qsTr("Mute")
                        onClicked: {
                            if (deviceRow.isOutput)
                                root.audio.setSinkMute(deviceRow.deviceName, !deviceRow.deviceMuted)
                            else
                                root.audio.setSourceMute(deviceRow.deviceName, !deviceRow.deviceMuted)
                        }
                    }

                    PlasmaComponents.Slider {
                        id: deviceSlider
                        objectName: (deviceRow.isOutput ? "outputDeviceSlider" : "inputDeviceSlider") + deviceRow.index
                        Layout.fillWidth: true
                        from: 0
                        to: 100
                        stepSize: 1
                        snapMode: PlasmaComponents.Slider.SnapAlways
                        Accessible.name: deviceRow.deviceDescription

                        Binding on value {
                            when: !deviceSlider.pressed
                            value: deviceRow.deviceVolume
                            restoreMode: Binding.RestoreNone
                        }

                        onMoved: {
                            const vol = Math.round(value)
                            if (deviceRow.isOutput)
                                root.audio.setSinkVolume(deviceRow.deviceName, vol)
                            else
                                root.audio.setSourceVolume(deviceRow.deviceName, vol)
                        }
                    }

                    PlasmaComponents.Label {
                        id: devicePct
                        Layout.minimumWidth: deviceMetrics.advanceWidth(qsTr("%1%").arg(100))
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("%1%").arg(Math.round(deviceSlider.value))

                        FontMetrics {
                            id: deviceMetrics
                            font: devicePct.font
                        }
                    }
                }
            }
        }

        PlasmaComponents.Label {
            Layout.fillWidth: true
            visible: root.currentDevices.length === 0
            horizontalAlignment: Text.AlignHCenter
            color: Kirigami.Theme.disabledTextColor
            text: root.activeTab === "outputs" ? qsTr("No output devices") : qsTr("No input devices")
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        visible: root.activeTab === "apps"
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: root.audio.streams ?? []

            delegate: ColumnLayout {
                id: streamRow

                required property int index
                required property var modelData
                readonly property int streamIndex: modelData?.index ?? -1
                readonly property string streamName: modelData?.name ?? ""
                readonly property string streamIconName: modelData?.iconName ?? "audio-x-generic"
                readonly property int streamVolume: modelData?.volume ?? 0
                readonly property bool streamMuted: Boolean(modelData?.muted)
                readonly property bool streamWritable: Boolean(modelData?.volumeWritable)

                objectName: "streamRow" + index
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing / 2

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Icon {
                        Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                        Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                        source: streamRow.streamIconName
                        fallback: "audio-x-generic"
                    }

                    PlasmaComponents.Label {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        text: streamRow.streamName
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    PlasmaComponents.ToolButton {
                        objectName: "streamMute" + streamRow.index
                        enabled: streamRow.streamWritable
                        checkable: true
                        checked: streamRow.streamMuted
                        icon.name: root.deviceIconName(true, streamRow.streamVolume, streamRow.streamMuted)
                        icon.color: streamRow.streamMuted ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
                        Accessible.name: streamRow.streamMuted ? qsTr("Unmute") : qsTr("Mute")
                        onClicked: root.audio.setStreamMute(streamRow.streamIndex, !streamRow.streamMuted)
                    }

                    PlasmaComponents.Slider {
                        id: streamSlider
                        objectName: "streamSlider" + streamRow.index
                        Layout.fillWidth: true
                        enabled: streamRow.streamWritable
                        from: 0
                        to: 100
                        stepSize: 1
                        snapMode: PlasmaComponents.Slider.SnapAlways
                        Accessible.name: streamRow.streamName

                        Binding on value {
                            when: !streamSlider.pressed
                            value: streamRow.streamVolume
                            restoreMode: Binding.RestoreNone
                        }

                        onMoved: root.audio.setStreamVolume(streamRow.streamIndex, Math.round(value))
                    }

                    PlasmaComponents.Label {
                        id: streamPct
                        Layout.minimumWidth: streamMetrics.advanceWidth(qsTr("%1%").arg(100))
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("%1%").arg(Math.round(streamSlider.value))

                        FontMetrics {
                            id: streamMetrics
                            font: streamPct.font
                        }
                    }
                }
            }
        }

        PlasmaComponents.Label {
            objectName: "emptyStreamsLabel"
            Layout.fillWidth: true
            visible: (root.audio.streams ?? []).length === 0
            horizontalAlignment: Text.AlignHCenter
            color: Kirigami.Theme.disabledTextColor
            text: qsTr("No applications playing audio")
        }
    }

    PlasmaComponents.Button {
        objectName: "audioSettingsButton"
        Layout.fillWidth: true
        flat: true
        icon.name: "configure-symbolic"
        text: qsTr("Audio Settings...")
        onClicked: root.settingsRequested("kcm_pulseaudio")
    }
}

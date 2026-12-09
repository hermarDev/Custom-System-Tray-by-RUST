pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents

ColumnLayout {
    id: root

    required property QtObject audio
    signal subViewRequested(string subView)

    function volumeIconName(volume: int, muted: bool): string {
        if (muted || volume <= 0)
            return "audio-volume-muted-symbolic"
        if (volume < 34)
            return "audio-volume-low-symbolic"
        if (volume < 67)
            return "audio-volume-medium-symbolic"
        return "audio-volume-high-symbolic"
    }

    objectName: "audioSection"
    Layout.fillWidth: true
    spacing: Kirigami.Units.smallSpacing
    visible: root.audio.available && (root.audio.outputAvailable || root.audio.micAvailable)

    RowLayout {
        Layout.fillWidth: true

        Kirigami.Heading {
            Layout.fillWidth: true
            level: 3
            text: qsTr("Audio")
        }

        PlasmaComponents.ToolButton {
            objectName: "audioSubViewButton"
            icon.name: "go-next-symbolic"
            Accessible.name: qsTr("Audio devices")
            onClicked: root.subViewRequested("audio")
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: root.audio.outputAvailable
        spacing: Kirigami.Units.smallSpacing

        PlasmaComponents.ToolButton {
            objectName: "outputMuteButton"
            checkable: true
            checked: root.audio.outputMuted
            icon.name: root.volumeIconName(root.audio.outputVolume, root.audio.outputMuted)
            icon.color: root.audio.outputMuted ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            Accessible.name: root.audio.outputMuted ? qsTr("Unmute output") : qsTr("Mute output")
            onClicked: root.audio.toggleOutputMute()
        }

        PlasmaComponents.Slider {
            id: outputSlider
            objectName: "outputVolumeSlider"
            Layout.fillWidth: true
            from: 0
            to: 100
            stepSize: 1
            snapMode: PlasmaComponents.Slider.SnapAlways
            Accessible.name: root.audio.outputDescription || qsTr("Output Volume")

            Binding on value {
                when: !outputSlider.pressed
                value: root.audio.outputVolume
                restoreMode: Binding.RestoreNone
            }

            onMoved: root.audio.setOutputVolume(Math.round(value))
        }

        PlasmaComponents.Label {
            id: outputPercentage
            objectName: "outputVolumePercentage"
            Layout.minimumWidth: outputMetrics.advanceWidth(qsTr("%1%").arg(100))
            horizontalAlignment: Text.AlignRight
            text: qsTr("%1%").arg(Math.round(outputSlider.value))

            FontMetrics {
                id: outputMetrics
                font: outputPercentage.font
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: root.audio.micAvailable
        spacing: Kirigami.Units.smallSpacing

        PlasmaComponents.ToolButton {
            objectName: "micMuteButton"
            checkable: true
            checked: root.audio.micMuted
            icon.name: root.audio.micMuted
                ? "microphone-sensitivity-muted-symbolic"
                : "microphone-sensitivity-high-symbolic"
            icon.color: root.audio.micMuted ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
            Accessible.name: root.audio.micMuted ? qsTr("Unmute microphone") : qsTr("Mute microphone")
            onClicked: root.audio.toggleMicMute()
        }

        PlasmaComponents.Slider {
            id: micSlider
            objectName: "micVolumeSlider"
            Layout.fillWidth: true
            from: 0
            to: 100
            stepSize: 1
            snapMode: PlasmaComponents.Slider.SnapAlways
            Accessible.name: root.audio.micDescription || qsTr("Microphone Volume")

            Binding on value {
                when: !micSlider.pressed
                value: root.audio.micVolume
                restoreMode: Binding.RestoreNone
            }

            onMoved: root.audio.setMicVolume(Math.round(value))
        }

        PlasmaComponents.Label {
            id: micPercentage
            objectName: "micVolumePercentage"
            Layout.minimumWidth: micMetrics.advanceWidth(qsTr("%1%").arg(100))
            horizontalAlignment: Text.AlignRight
            text: qsTr("%1%").arg(Math.round(micSlider.value))

            FontMetrics {
                id: micMetrics
                font: micPercentage.font
            }
        }
    }
}

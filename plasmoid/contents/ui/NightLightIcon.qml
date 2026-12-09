pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.Icon {
    id: icon

    required property QtObject nightLight
    // KWin reports running even when the daytime color temperature is neutral.
    readonly property bool shiftingTemperature: nightLight.running && !nightLight.inhibited
                                               && nightLight.currentTemperature !== 6500

    Layout.alignment: Qt.AlignCenter
    Layout.preferredWidth: Kirigami.Units.iconSizes.small
    Layout.preferredHeight: Layout.preferredWidth
    Layout.maximumWidth: Layout.preferredWidth
    Layout.maximumHeight: Layout.preferredHeight
    source: shiftingTemperature ? "redshift-status-on-symbolic"
        : nightLight.inhibited || !nightLight.enabled ? "redshift-status-off-symbolic"
                                                      : "redshift-status-day-symbolic"
    isMask: true
    color: shiftingTemperature ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
}

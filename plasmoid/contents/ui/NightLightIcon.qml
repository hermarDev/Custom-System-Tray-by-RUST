pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kirigami as Kirigami

StripIcon {
    required property QtObject nightLight
    // KWin reports running even when the daytime color temperature is neutral.
    readonly property bool shiftingTemperature: nightLight.running && !nightLight.inhibited
                                               && nightLight.currentTemperature !== 6500

    source: shiftingTemperature ? "redshift-status-on-symbolic"
        : nightLight.inhibited || !nightLight.enabled ? "redshift-status-off-symbolic"
                                                      : "redshift-status-day-symbolic"
    color: shiftingTemperature || nightLight.inhibited ? Kirigami.Theme.highlightColor : Kirigami.Theme.textColor
}

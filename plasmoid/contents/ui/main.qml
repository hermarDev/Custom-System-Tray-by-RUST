pragma ComponentBehavior: Bound

import QtQuick
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasmoid
import dev.hermar.customtray

PlasmoidItem {
    id: tray

    preferredRepresentation: compactRepresentation

    BatteryController {
        id: batteryController
    }

    NightLightController {
        id: nightLightController
    }

    compactRepresentation: CompactStrip {
        battery: batteryController
        nightLight: nightLightController
        vertical: tray.Plasmoid.formFactor === PlasmaCore.Types.Vertical
        expanded: tray.expanded
        onExpansionRequested: value => tray.expanded = value
    }

    fullRepresentation: ExpandedPopup {
        battery: batteryController
        nightLight: nightLightController
    }
}

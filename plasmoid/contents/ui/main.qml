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

    PowerProfileController {
        id: powerProfileController
    }

    compactRepresentation: CompactStrip {
        battery: batteryController
        powerProfile: powerProfileController
        vertical: tray.Plasmoid.formFactor === PlasmaCore.Types.Vertical
        expanded: tray.expanded
        onExpansionRequested: value => tray.expanded = value
    }

    fullRepresentation: ExpandedPopup {
        battery: batteryController
        powerProfile: powerProfileController
    }
}

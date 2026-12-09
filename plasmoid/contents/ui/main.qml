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

    BrightnessController {
        id: brightnessController
    }

    NightLightController {
        id: nightLightController
    }

    PowerProfileController {
        id: powerProfileController
    }

    VaultController {
        id: vaultController
    }

    compactRepresentation: CompactStrip {
        battery: batteryController
        brightness: brightnessController
        nightLight: nightLightController
        powerProfile: powerProfileController
        vault: vaultController
        vertical: tray.Plasmoid.formFactor === PlasmaCore.Types.Vertical
        expanded: tray.expanded
        onExpansionRequested: value => tray.expanded = value
    }

    fullRepresentation: ExpandedPopup {
        battery: batteryController
        brightness: brightnessController
        nightLight: nightLightController
        powerProfile: powerProfileController
        vault: vaultController
    }
}

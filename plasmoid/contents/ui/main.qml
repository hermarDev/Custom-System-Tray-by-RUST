pragma ComponentBehavior: Bound

import QtQuick
import org.kde.kcmutils as KCM
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasmoid
import dev.hermar.customtray

PlasmoidItem {
    id: tray

    property string activeSubView: ""
    property bool popupPinned: false

    preferredRepresentation: compactRepresentation
    hideOnWindowDeactivate: !popupPinned

    onExpandedChanged: {
        if (!expanded)
            activeSubView = ""
    }

    AudioController {
        id: audioController
    }

    BatteryController {
        id: batteryController
    }

    BluetoothController {
        id: bluetoothController
    }

    BrightnessController {
        id: brightnessController
    }

    DndController {
        id: dndController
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

    NetworkController {
        id: networkController
    }

    AirplaneModeController {
        id: airplaneModeController
    }

    PowerActionController {
        id: powerActionController
    }

    compactRepresentation: CompactStrip {
        audio: audioController
        battery: batteryController
        bluetooth: bluetoothController
        brightness: brightnessController
        dnd: dndController
        nightLight: nightLightController
        powerProfile: powerProfileController
        vault: vaultController
        network: networkController
        vertical: tray.Plasmoid.formFactor === PlasmaCore.Types.Vertical
        expanded: tray.expanded
        activeSubView: tray.activeSubView
        onExpansionRequested: value => tray.expanded = value
        onSubViewRequested: subView => tray.activeSubView = subView
    }

    fullRepresentation: ExpandedPopup {
        audio: audioController
        battery: batteryController
        bluetooth: bluetoothController
        brightness: brightnessController
        dnd: dndController
        nightLight: nightLightController
        powerProfile: powerProfileController
        vault: vaultController
        network: networkController
        airplaneMode: airplaneModeController
        powerAction: powerActionController
        activeSubView: tray.activeSubView
        pinned: tray.popupPinned
        onPinnedChanged: tray.popupPinned = pinned
        onSubViewRequested: subView => tray.activeSubView = subView
        onSettingsRequested: kcm => {
            if (kcm.length > 0)
                KCM.KCMLauncher.open([kcm])
            else
                KCM.KCMLauncher.openSystemSettings("")
        }
    }
}

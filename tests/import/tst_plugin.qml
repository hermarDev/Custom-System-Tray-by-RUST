import QtQuick
import QtTest
import dev.hermar.customtray

TestCase {
    name: "CompiledPlugin"

    AudioController {
        id: audio
    }

    BatteryController {
        id: battery
    }

    BluetoothController {
        id: bluetooth
    }

    BrightnessController {
        id: brightness
    }

    DndController {
        id: dnd
    }

    NightLightController {
        id: nightLight
    }

    PowerProfileController {
        id: powerProfile
    }

    VaultController {
        id: vault
    }

    NetworkController {
        id: network
    }

    AirplaneModeController {
        id: airplaneMode
    }

    PowerActionController {
        id: powerAction
    }

    function test_audioControllerIsRegistered() {
        compare(typeof audio.available, "boolean")
        compare(typeof audio.outputAvailable, "boolean")
        compare(typeof audio.outputName, "string")
        compare(typeof audio.outputDescription, "string")
        compare(typeof audio.outputVolume, "number")
        compare(typeof audio.outputMuted, "boolean")
        compare(typeof audio.micAvailable, "boolean")
        compare(typeof audio.micName, "string")
        compare(typeof audio.micDescription, "string")
        compare(typeof audio.micVolume, "number")
        compare(typeof audio.micMuted, "boolean")
        compare(typeof audio.outputs.length, "number")
        compare(typeof audio.inputs.length, "number")
        compare(typeof audio.streams.length, "number")
        compare(typeof audio.setOutputVolume, "function")
        compare(typeof audio.stepOutputVolume, "function")
        compare(typeof audio.toggleOutputMute, "function")
        compare(typeof audio.setMicVolume, "function")
        compare(typeof audio.toggleMicMute, "function")
        compare(typeof audio.setSinkVolume, "function")
        compare(typeof audio.setSinkMute, "function")
        compare(typeof audio.setDefaultSink, "function")
        compare(typeof audio.setSourceVolume, "function")
        compare(typeof audio.setSourceMute, "function")
        compare(typeof audio.setDefaultSource, "function")
        compare(typeof audio.setStreamVolume, "function")
        compare(typeof audio.setStreamMute, "function")
    }

    function test_batteryControllerIsRegistered() {
        compare(typeof battery.available, "boolean")
        compare(typeof battery.percentage, "number")
        compare(typeof battery.charging, "boolean")
        compare(typeof battery.stateLabel, "string")
        compare(typeof battery.timeToEmpty, "number")
        compare(typeof battery.timeToFull, "number")
        compare(typeof battery.iconName, "string")
    }

    function test_bluetoothControllerIsRegistered() {
        compare(typeof bluetooth.available, "boolean")
        compare(typeof bluetooth.powered, "boolean")
        compare(typeof bluetooth.connectedCount, "number")
        compare(typeof bluetooth.devices.length, "number")
        compare(typeof bluetooth.togglePower, "function")
        compare(typeof bluetooth.setPowered, "function")
        compare(typeof bluetooth.connectDevice, "function")
        compare(typeof bluetooth.disconnectDevice, "function")
    }

    function test_brightnessControllerIsRegistered() {
        compare(typeof brightness.available, "boolean")
        compare(typeof brightness.displays.length, "number")
        compare(typeof brightness.setBrightness, "function")
        compare(typeof brightness.stepPrimary, "function")
    }

    function test_dndControllerIsRegistered() {
        compare(typeof dnd.available, "boolean")
        compare(typeof dnd.inhibited, "boolean")
        compare(typeof dnd.manual, "boolean")
        compare(typeof dnd.toggle, "function")
    }

    function test_nightLightControllerIsRegistered() {
        compare(typeof nightLight.available, "boolean")
        compare(typeof nightLight.enabled, "boolean")
        compare(typeof nightLight.running, "boolean")
        compare(typeof nightLight.inhibited, "boolean")
        compare(typeof nightLight.currentTemperature, "number")
        compare(typeof nightLight.targetTemperature, "number")
        compare(typeof nightLight.inhibitionHeld, "boolean")
        compare(typeof nightLight.toggleInhibition, "function")
    }

    function test_powerProfileControllerIsRegistered() {
        compare(typeof powerProfile.available, "boolean")
        compare(typeof powerProfile.activeProfile, "string")
        compare(typeof powerProfile.availableProfiles.length, "number")
        compare(typeof powerProfile.availableProfiles.includes, "function")
        compare(typeof powerProfile.performanceDegraded, "string")
        compare(typeof powerProfile.hasHolds, "boolean")
        compare(typeof powerProfile.requestProfile, "function")
    }

    function test_vaultControllerIsRegistered() {
        compare(typeof vault.available, "boolean")
        compare(typeof vault.hasOpenVaults, "boolean")
        compare(typeof vault.entries.length, "number")
        compare(typeof vault.openVault, "function")
        compare(typeof vault.closeVault, "function")
        compare(typeof vault.openVaultInFileManager, "function")
    }

    function test_networkControllerIsRegistered() {
        compare(typeof network.available, "boolean")
        compare(typeof network.wifiEnabled, "boolean")
        compare(typeof network.wifiHardwareEnabled, "boolean")
        compare(typeof network.connected, "boolean")
        compare(typeof network.connecting, "boolean")
        compare(typeof network.activeSsid, "string")
        compare(typeof network.iconName, "string")
        compare(typeof network.hasHotspotProfile, "boolean")
        compare(typeof network.hotspotActive, "boolean")
        compare(typeof network.accessPoints.length, "number")
        compare(typeof network.setWifiEnabled, "function")
        compare(typeof network.toggleWifi, "function")
        compare(typeof network.connectSaved, "function")
        compare(typeof network.connectWithPassphrase, "function")
        compare(typeof network.disconnectActive, "function")
        compare(typeof network.toggleHotspot, "function")
        compare(typeof network.requestScan, "function")
    }

    function test_airplaneModeControllerIsRegistered() {
        compare(typeof airplaneMode.available, "boolean")
        compare(typeof airplaneMode.active, "boolean")
        compare(typeof airplaneMode.toggle, "function")
        compare(typeof airplaneMode.setActive, "function")
    }

    function test_powerActionControllerIsRegistered() {
        compare(typeof powerAction.available, "boolean")
        compare(typeof powerAction.canLock, "boolean")
        compare(typeof powerAction.canSuspend, "boolean")
        compare(typeof powerAction.canHibernate, "boolean")
        compare(typeof powerAction.canPowerOff, "boolean")
        compare(typeof powerAction.lock, "function")
        compare(typeof powerAction.sleep, "function")
        compare(typeof powerAction.hibernate, "function")
        compare(typeof powerAction.powerOff, "function")
    }
}

import QtQuick
import QtTest
import dev.hermar.customtray

TestCase {
    name: "CompiledPlugin"

    BatteryController {
        id: battery
    }

    BrightnessController {
        id: brightness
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

    function test_batteryControllerIsRegistered() {
        compare(typeof battery.available, "boolean")
        compare(typeof battery.percentage, "number")
        compare(typeof battery.charging, "boolean")
        compare(typeof battery.stateLabel, "string")
        compare(typeof battery.timeToEmpty, "number")
        compare(typeof battery.timeToFull, "number")
        compare(typeof battery.iconName, "string")
    }

    function test_brightnessControllerIsRegistered() {
        compare(typeof brightness.available, "boolean")
        compare(typeof brightness.displays.length, "number")
        compare(typeof brightness.setBrightness, "function")
        compare(typeof brightness.stepPrimary, "function")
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
}

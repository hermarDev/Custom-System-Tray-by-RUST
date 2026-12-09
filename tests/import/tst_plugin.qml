import QtQuick
import QtTest
import dev.hermar.customtray

TestCase {
    name: "CompiledPlugin"

    BatteryController {
        id: battery
    }

    BluetoothController {
        id: bluetooth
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
}

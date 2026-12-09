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

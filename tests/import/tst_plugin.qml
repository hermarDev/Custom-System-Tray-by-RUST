import QtQuick
import QtTest
import dev.hermar.customtray

TestCase {
    name: "CompiledPlugin"

    BatteryController {
        id: battery
    }

    VaultController {
        id: vault
    }

    function test_batteryControllerIsRegistered() {
        compare(typeof battery.available, "boolean")
        compare(typeof battery.percentage, "number")
        compare(typeof battery.state, "number")
        compare(typeof battery.timeToEmpty, "number")
        compare(typeof battery.timeToFull, "number")
        compare(typeof battery.iconName, "string")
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

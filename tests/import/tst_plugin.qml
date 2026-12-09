import QtQuick
import QtTest
import dev.hermar.customtray

TestCase {
    name: "CompiledPlugin"

    BatteryController {
        id: battery
    }

    PowerProfileController {
        id: powerProfile
    }

    function test_batteryControllerIsRegistered() {
        compare(typeof battery.available, "boolean")
        compare(typeof battery.percentage, "number")
        compare(typeof battery.state, "number")
        compare(typeof battery.timeToEmpty, "number")
        compare(typeof battery.timeToFull, "number")
        compare(typeof battery.iconName, "string")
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
}

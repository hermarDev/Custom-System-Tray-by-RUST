import QtQuick
import QtTest
import dev.hermar.customtray

TestCase {
    name: "CompiledPlugin"

    BatteryController {
        id: battery
    }

    NightLightController {
        id: nightLight
    }

    function test_batteryControllerIsRegistered() {
        compare(typeof battery.available, "boolean")
        compare(typeof battery.percentage, "number")
        compare(typeof battery.state, "number")
        compare(typeof battery.timeToEmpty, "number")
        compare(typeof battery.timeToFull, "number")
        compare(typeof battery.iconName, "string")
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
}

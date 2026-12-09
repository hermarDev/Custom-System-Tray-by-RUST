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

    function test_batteryControllerIsRegistered() {
        compare(typeof battery.available, "boolean")
        compare(typeof battery.percentage, "number")
        compare(typeof battery.state, "number")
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
}

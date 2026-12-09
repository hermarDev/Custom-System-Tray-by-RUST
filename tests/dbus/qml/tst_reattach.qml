import QtQuick
import QtTest
import dev.hermar.customtray

TestCase {
    name: "ServiceReattachment"

    BatteryController { id: battery }
    BluetoothController { id: bluetooth }
    BrightnessController { id: brightness }
    DndController { id: dnd }
    NightLightController { id: nightLight }
    PowerProfileController { id: powerProfile }
    VaultController { id: vault }
    NetworkController { id: network }
    AirplaneModeController { id: airplaneMode }
    PowerActionController { id: powerAction }

    function test_allSubsystemsReattachAfterTheirOwnersExit() {
        const controllers = [battery, bluetooth, brightness, dnd, nightLight, powerProfile, vault, network, airplaneMode, powerAction]
        for (const controller of controllers)
            compare(controller.available, false)

        console.info("Start first D-Bus owner")
        for (const controller of controllers)
            tryCompare(controller, "available", true)
        compare(battery.percentage, 64)
        compare(bluetooth.devices.length, 1)
        compare(bluetooth.devices[0].name, "First Headset")
        compare(bluetooth.devices[0].batteryPercentage, 64)
        compare(brightness.displays[0].brightness, 64)
        compare(dnd.inhibited, false)
        compare(dnd.manual, false)
        compare(nightLight.currentTemperature, 4200)
        compare(powerProfile.activeProfile, "balanced")
        compare(vault.entries[0].name, "First vault")
        compare(network.activeSsid, "FirstWifi")
        compare(network.connected, true)
        compare(network.hasHotspotProfile, true)
        compare(network.accessPoints.length, 2)
        compare(airplaneMode.active, false)
        compare(powerAction.canLock, true)
        compare(powerAction.canSuspend, false)
        compare(powerAction.canHibernate, false)
        compare(powerAction.canPowerOff, true)

        // The fixture releases all eight names once each controller has a pending call.
        bluetooth.setPowered(false)
        brightness.setBrightness(brightness.displays[0].id, 50)
        nightLight.toggleInhibition()
        powerProfile.requestProfile("performance")
        vault.closeVault(vault.entries[0].device)
        network.disconnectActive()
        powerAction.lock()
        tryVerify(() => controllers.every(controller => !controller.available), 1500,
                  "All controllers should hide while the first owner's calls are pending")
        compare(bluetooth.devices.length, 0)
        compare(brightness.displays.length, 0)
        compare(vault.entries.length, 0)
        compare(network.accessPoints.length, 0)

        // Commands queued while offline must be drained before attaching to the replacement owner.
        dnd.toggle()
        bluetooth.setPowered(false)
        powerProfile.requestProfile("power-saver")
        vault.closeVault("/vault")
        network.toggleWifi()
        powerAction.powerOff()

        console.info("Start replacement D-Bus owner")
        tryVerify(() => controllers.every(controller => controller.available), 1500,
                  "All controllers should hydrate from the replacement owner")
        compare(battery.percentage, 82)
        compare(bluetooth.devices.length, 1)
        compare(bluetooth.devices[0].name, "Replacement Headset")
        compare(bluetooth.devices[0].batteryPercentage, -1)
        bluetooth.connectDevice(bluetooth.devices[0].path)
        tryVerify(() => bluetooth.devices.length === 1 && bluetooth.devices[0].batteryPercentage === 82, 1500)
        compare(brightness.displays[0].brightness, 82)
        compare(dnd.inhibited, true)
        compare(dnd.manual, false)
        compare(nightLight.currentTemperature, 5200)
        compare(nightLight.inhibitionHeld, false)
        compare(powerProfile.activeProfile, "performance")
        compare(vault.entries[0].name, "Replacement vault")
        compare(network.activeSsid, "ReplacementWifi")
        compare(airplaneMode.active, false)
        compare(powerAction.canLock, true)
        compare(powerAction.canSuspend, true)
        compare(powerAction.canHibernate, true)
        compare(powerAction.canPowerOff, true)

        console.info("Allow replacement radio writes")
        airplaneMode.toggle()
        tryCompare(airplaneMode, "active", true, 1500)
        compare(network.wifiEnabled, false)
        compare(bluetooth.powered, false)

        airplaneMode.toggle()
        tryCompare(airplaneMode, "active", false, 1500)
        compare(network.wifiEnabled, true)
        compare(bluetooth.powered, true)

        nightLight.toggleInhibition()
        tryCompare(nightLight, "inhibitionHeld", true)
        dnd.toggle()
        tryCompare(dnd, "manual", true)
        dnd.toggle()
        tryCompare(dnd, "manual", false)
        compare(dnd.inhibited, true)
        console.info("Allow replacement power writes")
        powerAction.lock()
        powerAction.sleep()
        powerAction.hibernate()
        powerAction.powerOff()
        tryCompare(powerAction, "canLock", false, 1500)
        verify(powerAction.available)
        verify(powerAction.canSuspend)
        verify(powerAction.canHibernate)
        verify(powerAction.canPowerOff)

        nightLight.toggleInhibition()
        tryCompare(nightLight, "available", false, 1500)
        compare(nightLight.inhibitionHeld, false)
        for (const controller of [battery, bluetooth, brightness, dnd, powerProfile, vault, network, airplaneMode, powerAction])
            verify(controller.available)
    }
}

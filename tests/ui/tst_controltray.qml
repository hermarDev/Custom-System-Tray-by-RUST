import QtQuick
import QtTest
import "../../plasmoid/contents/ui" as Tray

Item {
    width: 320
    height: 260

    QtObject {
        id: fakeBattery
        property bool available: true
        property int percentage: 64
        property int state: 2
        property int timeToEmpty: 5400
        property int timeToFull: 0
        property string iconName: "battery-good-symbolic"
    }

    QtObject {
        id: fakeNightLight
        property bool available: false
        property bool enabled: true
        property bool running: true
        property bool inhibited: false
        property bool inhibitionHeld: false
        property int currentTemperature: 6500

        function toggleInhibition() {
            inhibitionHeld = !inhibitionHeld
            inhibited = inhibitionHeld
        }
    }

    Tray.CompactStrip {
        id: strip
        battery: fakeBattery
        nightLight: fakeNightLight
        onExpansionRequested: value => expanded = value
    }

    Tray.ExpandedPopup {
        id: popup
        y: strip.height
        battery: fakeBattery
        nightLight: fakeNightLight
        visible: strip.expanded
    }

    TestCase {
        name: "ControlTray"
        when: windowShown

        function init() {
            fakeBattery.available = true
            fakeBattery.percentage = 64
            fakeBattery.state = 2
            fakeBattery.timeToEmpty = 5400
            fakeBattery.timeToFull = 0
            fakeNightLight.available = false
            fakeNightLight.enabled = true
            fakeNightLight.running = true
            fakeNightLight.inhibited = false
            fakeNightLight.inhibitionHeld = false
            fakeNightLight.currentTemperature = 6500
            strip.expanded = false
            strip.vertical = false
        }

        function test_leftClickTogglesExpandedPopup() {
            verify(!popup.visible)
            mouseClick(strip, strip.width / 2, strip.height / 2, Qt.RightButton)
            verify(!popup.visible)
            mouseClick(strip, strip.width / 2, strip.height / 2, Qt.LeftButton)
            verify(popup.visible)
            mouseClick(strip, strip.width / 2, strip.height / 2, Qt.LeftButton)
            verify(!popup.visible)
        }

        function test_popupShowsLiveBatteryDetailsAndHidesWhenUnavailable() {
            strip.expanded = true
            const heading = findChild(popup, "batteryHeading")
            const state = findChild(popup, "batteryState")
            const timeToEmpty = findChild(popup, "timeToEmpty")
            const timeToFull = findChild(popup, "timeToFull")
            const empty = findChild(popup, "emptyState")

            verify(heading.visible)
            compare(heading.text, "Battery 64%")
            compare(state.text, "Discharging")
            verify(timeToEmpty.visible)
            compare(timeToEmpty.text, "Time to empty: 1 h 30 min")
            verify(!timeToFull.visible)
            verify(!empty.visible)

            fakeBattery.percentage = 68
            fakeBattery.state = 1
            fakeBattery.timeToEmpty = 0
            fakeBattery.timeToFull = 2700
            compare(heading.text, "Battery 68%")
            compare(state.text, "Charging")
            verify(!timeToEmpty.visible)
            verify(timeToFull.visible)
            compare(timeToFull.text, "Time to full: 45 min")

            fakeBattery.available = false
            verify(!heading.visible)
            verify(!state.visible)
            verify(!timeToFull.visible)
            verify(empty.visible)
        }

        function test_compactStripShowsBatteryOrDesktopFallback() {
            const icon = findChild(strip, "indicatorIcon")
            const percentage = findChild(strip, "stripPercentage")
            compare(icon.source, "battery-good-symbolic")
            verify(percentage.visible)
            compare(percentage.text, "64%")

            strip.vertical = true
            verify(!percentage.visible)
            compare(icon.source, "battery-good-symbolic")

            fakeBattery.available = false
            compare(icon.source, "brightness-high-symbolic")
            strip.vertical = false
            verify(!percentage.visible)
            verify(strip.visible)
        }

        function test_compactStripShowsNightLightOnlyWhileActiveOrInhibited() {
            const icon = findChild(strip, "nightLightIndicator")
            verify(icon !== null)
            fakeNightLight.available = true
            verify(!icon.visible, "Neutral daytime temperature")

            fakeNightLight.currentTemperature = 4200
            verify(icon.visible)
            compare(icon.source, "redshift-status-on-symbolic")

            fakeNightLight.enabled = false
            fakeNightLight.running = false
            verify(!icon.visible)

            fakeNightLight.inhibited = true
            verify(icon.visible)
            compare(icon.source, "redshift-status-off-symbolic")

            fakeNightLight.available = false
            verify(!icon.visible)
        }

        function test_middleClickTogglesInhibitionWithoutOpeningPopup() {
            const x = strip.width / 2
            const y = strip.height / 2
            mouseClick(strip, x, y, Qt.MiddleButton)
            verify(!fakeNightLight.inhibitionHeld)
            verify(!popup.visible)

            fakeNightLight.available = true
            mouseClick(strip, x, y, Qt.MiddleButton)
            verify(fakeNightLight.inhibitionHeld)
            verify(!popup.visible)

            mouseClick(strip, x, y, Qt.MiddleButton)
            verify(!fakeNightLight.inhibitionHeld)
            verify(!popup.visible)
        }

        function test_popupShowsNightLightStatusAndTogglesInhibition() {
            strip.expanded = true
            fakeBattery.available = false
            const row = findChild(popup, "nightLightRow")
            const icon = findChild(popup, "nightLightPopupIcon")
            const status = findChild(popup, "nightLightStatus")
            const toggle = findChild(popup, "nightLightToggle")
            const empty = findChild(popup, "emptyState")
            verify(row !== null)
            verify(!row.visible)
            verify(empty.visible)

            fakeNightLight.available = true
            verify(row.visible)
            verify(!empty.visible)
            compare(icon.source, "redshift-status-day-symbolic")
            compare(status.text, "Idle")

            fakeNightLight.currentTemperature = 4200
            compare(icon.source, "redshift-status-on-symbolic")
            compare(status.text, "4200 K")
            compare(toggle.text, "Pause")

            mouseClick(toggle)
            verify(fakeNightLight.inhibitionHeld)
            compare(icon.source, "redshift-status-off-symbolic")
            compare(status.text, "Inhibited")
            compare(toggle.text, "Resume")

            mouseClick(toggle)
            verify(!fakeNightLight.inhibitionHeld)
            compare(status.text, "4200 K")

            fakeNightLight.running = false
            fakeNightLight.enabled = false
            compare(status.text, "Off")
            compare(icon.source, "redshift-status-off-symbolic")
        }
    }
}

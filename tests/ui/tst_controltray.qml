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

    Tray.CompactStrip {
        id: strip
        battery: fakeBattery
        onExpansionRequested: value => expanded = value
    }

    Tray.ExpandedPopup {
        id: popup
        y: strip.height
        battery: fakeBattery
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
    }
}

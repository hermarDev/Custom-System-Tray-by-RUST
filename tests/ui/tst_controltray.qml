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
        id: fakePowerProfile
        property bool available: true
        property string activeProfile: "balanced"
        property var availableProfiles: ["power-saver", "balanced", "performance"]
        property string performanceDegraded: ""
        property bool hasHolds: false
        property string requestedProfile: ""

        function requestProfile(profile) {
            requestedProfile = profile
        }
    }

    Tray.CompactStrip {
        id: strip
        battery: fakeBattery
        powerProfile: fakePowerProfile
        onExpansionRequested: value => expanded = value
    }

    Tray.ExpandedPopup {
        id: popup
        y: strip.height
        battery: fakeBattery
        powerProfile: fakePowerProfile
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
            fakePowerProfile.available = true
            fakePowerProfile.activeProfile = "balanced"
            fakePowerProfile.availableProfiles = ["power-saver", "balanced", "performance"]
            fakePowerProfile.requestedProfile = ""
            fakePowerProfile.performanceDegraded = ""
            fakePowerProfile.hasHolds = false
            strip.expanded = false
            strip.vertical = false
        }

        function test_powerProfileSelectorWaitsForServiceConfirmation() {
            strip.expanded = true
            const saver = findChild(popup, "profile-power-saver")
            const balanced = findChild(popup, "profile-balanced")
            const performance = findChild(popup, "profile-performance")
            verify(saver && balanced && performance)
            compare(saver.icon.name, "battery-profile-powersave-symbolic")
            compare(balanced.icon.name, "battery-profile-balanced-symbolic")
            compare(performance.icon.name, "battery-profile-performance-symbolic")
            verify(balanced.checked)

            mouseClick(performance)
            compare(fakePowerProfile.requestedProfile, "performance")
            verify(balanced.checked)
            verify(!performance.checked)

            fakePowerProfile.activeProfile = "performance"
            verify(performance.checked)
            verify(!balanced.checked)

            fakePowerProfile.availableProfiles = ["power-saver", "balanced"]
            verify(!performance.visible)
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
            fakePowerProfile.available = false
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

        function test_powerProfileBadgesAndUnavailablePopup() {
            fakeBattery.available = false
            strip.expanded = true
            const degraded = findChild(popup, "profileDegraded")
            const hold = findChild(popup, "profileHold")
            const empty = findChild(popup, "emptyState")
            const balanced = findChild(popup, "profile-balanced")
            verify(degraded && hold)
            verify(!degraded.visible)
            verify(!hold.visible)
            verify(!empty.visible)

            fakePowerProfile.performanceDegraded = "lap-detected"
            verify(degraded.visible)
            verify(!hold.visible)

            fakePowerProfile.hasHolds = true
            verify(degraded.visible)
            verify(hold.visible)

            fakePowerProfile.performanceDegraded = ""
            verify(!degraded.visible)
            verify(hold.visible)

            fakePowerProfile.available = false
            verify(!hold.visible)
            verify(!balanced.visible)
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

        function test_compactStripShowsOnlyNonBalancedPowerProfiles() {
            const batteryIcon = findChild(strip, "indicatorIcon")
            const profileIcon = findChild(strip, "powerProfileIcon")
            verify(profileIcon)
            verify(!profileIcon.visible)

            fakePowerProfile.activeProfile = "power-saver"
            verify(profileIcon.visible)
            compare(profileIcon.source, "battery-profile-powersave-symbolic")
            tryVerify(() => profileIcon.x > batteryIcon.x)

            fakePowerProfile.activeProfile = "performance"
            compare(profileIcon.source, "battery-profile-performance-symbolic")
            strip.vertical = true
            tryVerify(() => profileIcon.y > batteryIcon.y)

            fakePowerProfile.available = false
            verify(!profileIcon.visible)
        }
    }
}

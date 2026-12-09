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
        id: fakeBrightness
        property var displays: []
        readonly property bool available: displays.length > 0
        property var lastSet: null
        property var wheelSteps: []
        property bool publishWrites: true

        function setBrightness(id, brightness) {
            lastSet = [id, brightness]
            if (publishWrites) {
                displays = displays.map(display => display.id === id
                    ? Object.assign({}, display, { brightness: brightness }) : display)
            }
        }

        function stepPrimary(steps) {
            wheelSteps = [...wheelSteps, steps]
        }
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

    QtObject {
        id: fakePowerProfile
        property bool available: false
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
        brightness: fakeBrightness
        nightLight: fakeNightLight
        powerProfile: fakePowerProfile
        onExpansionRequested: value => expanded = value
    }

    Tray.ExpandedPopup {
        id: popup
        y: strip.height
        battery: fakeBattery
        brightness: fakeBrightness
        nightLight: fakeNightLight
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
            fakeBrightness.displays = []
            fakeBrightness.lastSet = null
            fakeBrightness.wheelSteps = []
            fakeBrightness.publishWrites = true
            fakeNightLight.available = false
            fakeNightLight.enabled = true
            fakeNightLight.running = true
            fakeNightLight.inhibited = false
            fakeNightLight.inhibitionHeld = false
            fakeNightLight.currentTemperature = 6500
            fakePowerProfile.available = false
            fakePowerProfile.activeProfile = "balanced"
            fakePowerProfile.availableProfiles = ["power-saver", "balanced", "performance"]
            fakePowerProfile.requestedProfile = ""
            fakePowerProfile.performanceDegraded = ""
            fakePowerProfile.hasHolds = false
            strip.expanded = false
            strip.vertical = false
        }

        function test_sliderCanReturnToTheLastReportedBrightnessBeforeAReply() {
            strip.expanded = true
            fakeBrightness.publishWrites = false
            fakeBrightness.displays = [{ id: "display0", label: "Display", brightness: 80, maximum: 80 }]
            const slider = findChild(popup, "brightnessSlider0")
            wait(0)

            mouseClick(slider, 1, slider.height / 2)
            compare(fakeBrightness.lastSet, ["display0", 0])
            mouseClick(slider, slider.width - 1, slider.height / 2)
            compare(fakeBrightness.lastSet, ["display0", 80])
        }

        function test_wheelStepsBrightnessWithoutOpeningPopup() {
            const x = strip.width / 2
            const y = strip.height / 2
            mouseWheel(strip, x, y, 0, 120)
            compare(fakeBrightness.wheelSteps, [])

            fakeBrightness.displays = [{ id: "display0", label: "Display", brightness: 50, maximum: 100 }]
            mouseWheel(strip, x, y, 0, 60)
            compare(fakeBrightness.wheelSteps, [])
            mouseWheel(strip, x, y, 0, 60)
            mouseWheel(strip, x, y, 0, -240)
            compare(fakeBrightness.wheelSteps, [1, -2])
            verify(!popup.visible)

            mouseClick(strip, x, y, Qt.LeftButton)
            verify(popup.visible)
            mouseWheel(strip, x, y, 0, 120)
            compare(fakeBrightness.wheelSteps, [1, -2, 1])
            verify(popup.visible)
        }

        function test_popupControlsEachDisplayAndHidesWithNoDisplays() {
            strip.expanded = true
            fakeBattery.available = false
            const display = { id: "display0", label: "External monitor", brightness: 32, maximum: 80 }
            const internal = { id: "display1", label: "Built-in display", brightness: 75, maximum: 100 }
            fakeBrightness.displays = [display, internal]

            const section = findChild(popup, "brightnessSection")
            const externalSlider = findChild(section, "brightnessSlider0")
            const internalSlider = findChild(section, "brightnessSlider1")
            verify(section.visible)
            verify(!findChild(popup, "emptyState").visible)
            compare(findChild(section, "displayLabel0").text, "External monitor")
            compare(findChild(section, "displayLabel1").text, "Built-in display")
            compare(findChild(section, "brightnessPercentage0").text, "40%")
            compare(findChild(section, "brightnessPercentage1").text, "75%")
            compare(findChild(section, "brightnessLow0").source, "brightness-low-symbolic")
            compare(findChild(section, "brightnessHigh0").source, "brightness-high-symbolic")

            wait(0)
            mouseClick(externalSlider, externalSlider.width - 1, externalSlider.height / 2)
            compare(fakeBrightness.lastSet, ["display0", 80])
            compare(internalSlider.value, 75)
            compare(findChild(section, "brightnessPercentage0").text, "100%")

            fakeBrightness.displays = [internal]
            verify(!findChild(section, "displayLabel0").visible)
            compare(findChild(section, "brightnessPercentage0").text, "75%")
            fakeBrightness.displays = []
            verify(!section.visible)
            verify(findChild(popup, "emptyState").visible)
        }

        function test_powerProfileSelectorWaitsForServiceConfirmation() {
            fakePowerProfile.available = true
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
            fakePowerProfile.available = true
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

        function test_compactStripShowsOnlyNonBalancedPowerProfiles() {
            fakePowerProfile.available = true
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

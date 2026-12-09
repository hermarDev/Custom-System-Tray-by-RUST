import QtQuick
import QtTest
import org.kde.kirigami as Kirigami
import "../../plasmoid/contents/ui" as Tray

Item {
    width: 640
    height: 520

    QtObject {
        id: fakeAudio
        property bool available: false
        property bool outputAvailable: false
        property string outputName: ""
        property string outputDescription: ""
        property int outputVolume: 0
        property bool outputMuted: false
        property bool micAvailable: false
        property string micName: ""
        property string micDescription: ""
        property int micVolume: 0
        property bool micMuted: false
        property var outputs: []
        property var inputs: []
        property var streams: []
        property var calls: []

        function setOutputVolume(volume) {
            calls = [...calls, ["setOutputVolume", volume]]
            outputVolume = Math.max(0, Math.min(100, volume))
        }

        function stepOutputVolume(steps) {
            calls = [...calls, ["stepOutputVolume", steps]]
            outputVolume = Math.max(0, Math.min(100, outputVolume + steps * 5))
        }

        function toggleOutputMute() {
            calls = [...calls, ["toggleOutputMute"]]
            outputMuted = !outputMuted
        }

        function setMicVolume(volume) {
            calls = [...calls, ["setMicVolume", volume]]
            micVolume = Math.max(0, Math.min(100, volume))
        }

        function toggleMicMute() {
            calls = [...calls, ["toggleMicMute"]]
            micMuted = !micMuted
        }

        function setSinkVolume(name, volume) {
            calls = [...calls, ["setSinkVolume", name, volume]]
        }

        function setSinkMute(name, muted) {
            calls = [...calls, ["setSinkMute", name, muted]]
        }

        function setDefaultSink(name) {
            calls = [...calls, ["setDefaultSink", name]]
            outputs = outputs.map(d => Object.assign({}, d, { isDefault: d.name === name }))
            outputName = name
        }

        function setSourceVolume(name, volume) {
            calls = [...calls, ["setSourceVolume", name, volume]]
        }

        function setSourceMute(name, muted) {
            calls = [...calls, ["setSourceMute", name, muted]]
        }

        function setDefaultSource(name) {
            calls = [...calls, ["setDefaultSource", name]]
            inputs = inputs.map(d => Object.assign({}, d, { isDefault: d.name === name }))
            micName = name
        }

        function setStreamVolume(index, volume) {
            calls = [...calls, ["setStreamVolume", index, volume]]
            streams = streams.map(s => s.index === index ? Object.assign({}, s, { volume: Math.max(0, Math.min(100, volume)) }) : s)
        }

        function setStreamMute(index, muted) {
            calls = [...calls, ["setStreamMute", index, muted]]
            streams = streams.map(s => s.index === index ? Object.assign({}, s, { muted: muted }) : s)
        }
    }

    QtObject {
        id: fakeBattery
        property bool available: true
        property int percentage: 64
        property bool charging: false
        property string stateLabel: "Discharging"
        property int timeToEmpty: 5400
        property int timeToFull: 0
        property string iconName: "battery-good-symbolic"
    }

    QtObject {
        id: fakeBluetooth
        property bool available: false
        property bool powered: false
        property int connectedCount: 0
        property var devices: []
        property var powerCalls: []
        property var connectCalls: []
        property var disconnectCalls: []

        function togglePower() {
            setPowered(!powered)
        }

        function setPowered(value) {
            powerCalls.push(value)
            powered = value
        }

        function connectDevice(path) {
            connectCalls.push(path)
        }

        function disconnectDevice(path) {
            disconnectCalls.push(path)
        }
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
        id: fakeDnd
        property bool available: false
        property bool inhibited: false
        property bool manual: false
        property int toggles: 0

        function toggle() {
            toggles += 1
            manual = !manual
            inhibited = manual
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

    QtObject {
        id: fakeVault
        property bool available: true
        property bool hasOpenVaults: false
        property var entries: []
        property var requests: []

        function openVault(device) { requests.push(["open", device]) }
        function closeVault(device) { requests.push(["close", device]) }
        function openVaultInFileManager(device) { requests.push(["fileManager", device]) }
    }

    QtObject {
        id: fakeNetwork
        property bool available: false
        property bool wifiEnabled: true
        property bool wifiHardwareEnabled: true
        property bool connected: false
        property bool connecting: false
        property string activeSsid: ""
        property string iconName: "network-wireless-disconnected-symbolic"
        property bool hasHotspotProfile: false
        property bool hotspotActive: false
        property var accessPoints: []
        property bool airplaneModeAvailable: false
        property bool airplaneModeActive: false
        property var commands: []
        property var airplaneModeCalls: []

        function setWifiEnabled(enabled) {
            wifiEnabled = enabled
            commands.push(["setWifiEnabled", enabled])
        }
        function toggleWifi() {
            wifiEnabled = !wifiEnabled
            commands.push(["toggleWifi", wifiEnabled])
        }
        function connectSaved(profilePath, apPath) {
            commands.push(["connectSaved", profilePath, apPath])
        }
        function connectWithPassphrase(apPath, passphrase) {
            commands.push(["connectWithPassphrase", apPath, passphrase])
        }
        function disconnectActive() {
            commands.push(["disconnectActive"])
        }
        function toggleHotspot() {
            hotspotActive = !hotspotActive
            commands.push(["toggleHotspot"])
        }
        function toggleAirplaneMode() {
            airplaneModeCalls = [...airplaneModeCalls, ["toggle"]]
            airplaneModeActive = !airplaneModeActive
        }
    }

    QtObject {
        id: fakePowerAction
        property bool available: false
        property bool canLock: false
        property bool canSuspend: false
        property bool canHibernate: false
        property bool canPowerOff: false
        property var calls: []

        function lock() { calls = [...calls, "lock"] }
        function sleep() { calls = [...calls, "sleep"] }
        function hibernate() { calls = [...calls, "hibernate"] }
        function powerOff() { calls = [...calls, "powerOff"] }
    }

    Tray.CompactStrip {
        id: strip
        audio: fakeAudio
        battery: fakeBattery
        bluetooth: fakeBluetooth
        brightness: fakeBrightness
        dnd: fakeDnd
        nightLight: fakeNightLight
        network: fakeNetwork
        activeSubView: popup.activeSubView
        onExpansionRequested: value => expanded = value
        onSubViewRequested: subView => popup.activeSubView = subView
    }

    Tray.ExpandedPopup {
        id: popup
        y: strip.height
        audio: fakeAudio
        battery: fakeBattery
        bluetooth: fakeBluetooth
        brightness: fakeBrightness
        dnd: fakeDnd
        nightLight: fakeNightLight
        powerProfile: fakePowerProfile
        vault: fakeVault
        network: fakeNetwork
        powerAction: fakePowerAction
        visible: strip.expanded
        onSubViewRequested: subView => activeSubView = subView
    }

    SignalSpy {
        id: settingsSpy
        target: popup
        signalName: "settingsRequested"
    }

    TestCase {
        name: "ControlTray"
        when: windowShown

        function init() {
            fakeAudio.available = false
            fakeAudio.outputAvailable = false
            fakeAudio.outputName = ""
            fakeAudio.outputDescription = ""
            fakeAudio.outputVolume = 0
            fakeAudio.outputMuted = false
            fakeAudio.micAvailable = false
            fakeAudio.micName = ""
            fakeAudio.micDescription = ""
            fakeAudio.micVolume = 0
            fakeAudio.micMuted = false
            fakeAudio.outputs = []
            fakeAudio.inputs = []
            fakeAudio.streams = []
            fakeAudio.calls = []
            fakeBattery.available = true
            fakeBattery.percentage = 64
            fakeBattery.charging = false
            fakeBattery.stateLabel = "Discharging"
            fakeBattery.timeToEmpty = 5400
            fakeBattery.timeToFull = 0
            fakeBluetooth.available = false
            fakeBluetooth.powered = false
            fakeBluetooth.connectedCount = 0
            fakeBluetooth.devices = []
            fakeBluetooth.powerCalls = []
            fakeBluetooth.connectCalls = []
            fakeBluetooth.disconnectCalls = []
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
            fakeDnd.available = false
            fakeDnd.inhibited = false
            fakeDnd.manual = false
            fakeDnd.toggles = 0
            fakePowerProfile.available = false
            fakePowerProfile.activeProfile = "balanced"
            fakePowerProfile.availableProfiles = ["power-saver", "balanced", "performance"]
            fakePowerProfile.requestedProfile = ""
            fakePowerProfile.performanceDegraded = ""
            fakePowerProfile.hasHolds = false
            fakeVault.available = true
            fakeVault.hasOpenVaults = false
            fakeVault.entries = []
            fakeVault.requests = []
            fakeNetwork.available = false
            fakeNetwork.wifiEnabled = true
            fakeNetwork.wifiHardwareEnabled = true
            fakeNetwork.connected = false
            fakeNetwork.connecting = false
            fakeNetwork.activeSsid = ""
            fakeNetwork.iconName = "network-wireless-disconnected-symbolic"
            fakeNetwork.hasHotspotProfile = false
            fakeNetwork.hotspotActive = false
            fakeNetwork.accessPoints = []
            fakeNetwork.airplaneModeAvailable = false
            fakeNetwork.airplaneModeActive = false
            fakeNetwork.commands = []
            fakeNetwork.airplaneModeCalls = []
            fakePowerAction.available = false
            fakePowerAction.canLock = false
            fakePowerAction.canSuspend = false
            fakePowerAction.canHibernate = false
            fakePowerAction.canPowerOff = false
            fakePowerAction.calls = []
            strip.expanded = false
            strip.vertical = false
            popup.activeSubView = ""
            popup.pinned = false
            settingsSpy.clear()
        }

        function test_popupShellDimensionsHeaderPinAndSettings() {
            strip.expanded = true
            verify(popup.width >= 360 && popup.width <= 420)
            const title = findChild(popup, "popupTitle")
            const pinButton = findChild(popup, "pinButton")
            const settingsButton = findChild(popup, "settingsButton")
            verify(title && title.visible)
            compare(title.text, "Control Center")
            verify(pinButton && pinButton.visible)
            verify(!popup.pinned)
            mouseClick(pinButton)
            verify(popup.pinned)
            verify(pinButton.checked)
            mouseClick(pinButton)
            verify(!popup.pinned)

            verify(settingsButton && settingsButton.visible)
            mouseClick(settingsButton)
            compare(settingsSpy.count, 1)
            compare(settingsSpy.signalArguments[0][0], "")
        }

        function test_allSubsystemsShareActiveTintsAndRecoverFromEmpty() {
            fakeBattery.charging = true
            fakeBattery.stateLabel = "Charging"
            fakeBrightness.displays = [{ id: "panel", label: "Panel", brightness: 50, maximum: 100 }]
            fakeNightLight.available = true
            fakeNightLight.currentTemperature = 4200
            fakePowerProfile.available = true
            fakePowerProfile.activeProfile = "performance"
            fakeVault.hasOpenVaults = true
            fakeVault.entries = [{ name: "Work", device: "/work", opened: true, canToggle: true }]
            mouseClick(findChild(strip, "controlCenterButton"))

            const indicator = findChild(strip, "indicatorIcon")
            const controlCenter = findChild(strip, "controlCenterIcon")
            const batteryIcon = findChild(popup, "batteryPopupIcon")
            const brightnessIcon = findChild(popup, "brightnessHigh0")
            const nightLightPopup = findChild(popup, "nightLightPopupIcon")
            const vault = findChild(popup, "vaultRows")
            const vaultToggle = findChild(vault.itemAt(0), "vaultToggle")
            const empty = findChild(popup, "emptyState")
            verify(!empty.visible)
            verify(controlCenter && controlCenter.visible)
            verify(!findChild(strip, "nightLightIndicator"))
            verify(!findChild(strip, "powerProfileIcon"))
            verify(!findChild(strip, "vaultIndicator"))
            for (const icon of [indicator, batteryIcon, brightnessIcon, nightLightPopup]) {
                verify(icon && icon.visible)
                compare(icon.color, icon.Kirigami.Theme.highlightColor)
            }
            compare(vaultToggle.icon.color, vaultToggle.Kirigami.Theme.highlightColor)

            mouseClick(findChild(popup, "batteryCard"))
            const performance = findChild(popup, "profile-performance")
            verify(performance && performance.visible)
            compare(performance.icon.color, performance.Kirigami.Theme.highlightColor)
            mouseClick(findChild(popup, "backButton"))

            fakeBattery.charging = false
            fakeBattery.stateLabel = "Discharging"
            compare(indicator.color, indicator.Kirigami.Theme.textColor)
            compare(batteryIcon.color, batteryIcon.Kirigami.Theme.textColor)
            fakeBattery.available = false
            verify(!indicator.visible)
            verify(controlCenter.visible)

            fakeBrightness.displays = []
            fakeNightLight.available = false
            fakePowerProfile.available = false
            fakeVault.available = false
            verify(empty.visible)
            tryVerify(() => popup.implicitHeight > empty.height && popup.implicitWidth >= empty.width)
            verify(controlCenter.visible)
            for (const item of [findChild(popup, "batteryCard"), nightLightPopup,
                                findChild(popup, "brightnessSection"), findChild(popup, "vaultScroll")])
                verify(!item.visible)

            fakeNightLight.available = true
            verify(nightLightPopup.visible)
            verify(!empty.visible)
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

        function test_brightnessSliderDoesNotJumpWhileDragged() {
            strip.expanded = true
            fakeBrightness.displays = [{ id: "display0", label: "Display", brightness: 50, maximum: 100 }]
            const slider = findChild(popup, "brightnessSlider0")
            wait(0)
            tryVerify(() => slider.width > 20)

            mousePress(slider, slider.width - 1, slider.height / 2)
            verify(slider.pressed)
            const draggedPosition = slider.position
            verify(draggedPosition > 0.8)

            fakeBrightness.displays = [{ id: "display0", label: "Display", brightness: 20, maximum: 100 }]
            compare(slider.position, draggedPosition)

            mouseRelease(slider, slider.width - 1, slider.height / 2)
            verify(slider.value > 80)
            compare(fakeBrightness.lastSet, ["display0", Math.round(slider.value)])
        }

        function test_wheelStepsBrightnessWithoutOpeningPopup() {
            const target = findChild(strip, "controlCenterButton")
            const x = target.width / 2
            const y = target.height / 2
            mouseWheel(target, x, y, 0, 120)
            compare(fakeBrightness.wheelSteps, [])

            fakeBrightness.displays = [{ id: "display0", label: "Display", brightness: 50, maximum: 100 }]
            mouseWheel(target, x, y, 0, 60)
            compare(fakeBrightness.wheelSteps, [])
            mouseWheel(target, x, y, 0, 60)
            mouseWheel(target, x, y, 0, -240)
            compare(fakeBrightness.wheelSteps, [1, -2])
            verify(!popup.visible)

            mouseClick(target, x, y, Qt.LeftButton)
            verify(popup.visible)
            mouseWheel(target, x, y, 0, 120)
            compare(fakeBrightness.wheelSteps, [1, -2, 1])
            verify(popup.visible)
        }

        function test_popupControlsEachDisplayAndHidesWithNoDisplays() {
            strip.expanded = true
            fakeBattery.available = false
            const display = { id: "display0", label: "External monitor", isInternal: false, brightness: 32, maximum: 80 }
            const internal = { id: "display1", label: "Built-in display", isInternal: true, brightness: 75, maximum: 100 }
            fakeBrightness.displays = [display, internal]

            const section = findChild(popup, "brightnessSection")
            const primarySlider = findChild(section, "brightnessSlider0")
            const expandButton = findChild(section, "brightnessExpandButton")
            verify(section.visible)
            verify(!findChild(popup, "emptyState").visible)
            verify(expandButton && expandButton.visible)
            verify(!expandButton.checked)
            compare(findChild(section, "displayLabel0").text, "Built-in display")
            compare(findChild(section, "brightnessPercentage0").text, "75%")
            compare(findChild(section, "brightnessLow0").source, "brightness-low-symbolic")
            compare(findChild(section, "brightnessHigh0").source, "brightness-high-symbolic")
            const collapsedExtra = findChild(section, "brightnessSlider1")
            verify(!collapsedExtra || !collapsedExtra.visible)

            wait(0)
            mouseClick(primarySlider, primarySlider.width - 1, primarySlider.height / 2)
            compare(fakeBrightness.lastSet, ["display1", 100])
            compare(findChild(section, "brightnessPercentage0").text, "100%")

            mouseClick(expandButton)
            verify(expandButton.checked)
            const externalSlider = findChild(section, "brightnessSlider1")
            verify(externalSlider && externalSlider.visible)
            compare(findChild(section, "displayLabel1").text, "External monitor")
            compare(findChild(section, "brightnessPercentage1").text, "40%")

            wait(0)
            mouseClick(externalSlider, externalSlider.width - 1, externalSlider.height / 2)
            compare(fakeBrightness.lastSet, ["display0", 80])
            compare(findChild(section, "brightnessPercentage1").text, "100%")

            fakeBrightness.displays = [internal]
            verify(!expandButton.visible)
            verify(!findChild(section, "displayLabel0").visible)
            compare(findChild(section, "brightnessPercentage0").text, "75%")
            fakeBrightness.displays = []
            verify(!section.visible)
            verify(findChild(popup, "emptyState").visible)
        }

        function test_powerProfileSelectorWaitsForServiceConfirmation() {
            fakePowerProfile.available = true
            strip.expanded = true
            popup.activeSubView = "battery"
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
            const controlCenter = findChild(strip, "controlCenterButton")
            verify(!popup.visible)
            mouseClick(controlCenter, controlCenter.width / 2, controlCenter.height / 2, Qt.RightButton)
            verify(!popup.visible)
            mouseClick(controlCenter, controlCenter.width / 2, controlCenter.height / 2, Qt.LeftButton)
            verify(popup.visible)
            compare(popup.activeSubView, "")
            mouseClick(controlCenter, controlCenter.width / 2, controlCenter.height / 2, Qt.LeftButton)
            verify(!popup.visible)
        }

        function test_compactStripRoutesBetweenHomeAndBatterySubView() {
            const controlCenter = findChild(strip, "controlCenterButton")
            const batteryButton = findChild(strip, "batteryButton")
            const batteryIcon = findChild(strip, "indicatorIcon")
            const stack = findChild(popup, "stackView")

            verify(!popup.visible)
            compare(batteryIcon.color, batteryIcon.Kirigami.Theme.textColor)
            mouseClick(batteryButton)
            verify(popup.visible)
            compare(popup.activeSubView, "battery")
            compare(stack.depth, 2)
            verify(findChild(popup, "batterySubView").visible)
            compare(batteryIcon.color, batteryIcon.Kirigami.Theme.highlightColor)

            mouseClick(controlCenter)
            verify(popup.visible)
            compare(popup.activeSubView, "")
            compare(stack.depth, 1)
            compare(batteryIcon.color, batteryIcon.Kirigami.Theme.textColor)

            mouseClick(controlCenter)
            verify(!popup.visible)

            mouseClick(batteryButton)
            verify(popup.visible)
            compare(popup.activeSubView, "battery")
            mouseClick(batteryButton)
            verify(!popup.visible)
        }

        function test_popupShowsLiveBatteryDetailsAndHidesWhenUnavailable() {
            strip.expanded = true
            fakePowerProfile.available = false
            const card = findChild(popup, "batteryCard")
            const subtitle = findChild(card, "batteryCardSubtitle")
            const empty = findChild(popup, "emptyState")
            verify(card && card.visible)
            compare(findChild(card, "batteryCardTitle").text, "Battery 64%")
            compare(subtitle.text, "Discharging · 1 h 30 min remaining")

            mouseClick(card)
            const heading = findChild(popup, "batteryHeading")
            const state = findChild(popup, "batteryState")
            const timeToEmpty = findChild(popup, "timeToEmpty")
            const timeToFull = findChild(popup, "timeToFull")

            verify(heading.visible)
            compare(heading.text, "Battery 64%")
            compare(state.text, "Discharging")
            verify(timeToEmpty.visible)
            compare(timeToEmpty.text, "Time to empty: 1 h 30 min")
            verify(!timeToFull.visible)
            verify(!empty.visible)

            fakeBattery.percentage = 68
            fakeBattery.charging = true
            fakeBattery.stateLabel = "Charging"
            fakeBattery.timeToEmpty = 0
            fakeBattery.timeToFull = 2700
            compare(heading.text, "Battery 68%")
            compare(state.text, "Charging")
            verify(!timeToEmpty.visible)
            verify(timeToFull.visible)
            compare(timeToFull.text, "Time to full: 45 min")

            mouseClick(findChild(popup, "backButton"))
            compare(subtitle.text, "Charging · 45 min until full")

            fakeBattery.timeToFull = 0
            compare(subtitle.text, "Charging")

            fakeBattery.available = false
            verify(!card.visible)
            verify(empty.visible)
        }

        function test_batterySubViewNavigationAndSettingsLink() {
            strip.expanded = true
            fakePowerProfile.available = true
            const stack = findChild(popup, "stackView")
            compare(stack.depth, 1)

            mouseClick(findChild(popup, "batteryCard"))
            compare(stack.depth, 2)
            verify(findChild(popup, "batterySubView").visible)

            const kcmButton = findChild(popup, "powerSettingsButton")
            verify(kcmButton && kcmButton.visible)
            mouseClick(kcmButton)
            compare(settingsSpy.count, 1)
            compare(settingsSpy.signalArguments[0][0], "kcm_powerdevilprofilesconfig")

            mouseClick(findChild(popup, "backButton"))
            compare(stack.depth, 1)
        }

        function test_powerProfileBadgesAndUnavailablePopup() {
            fakeBattery.available = false
            fakePowerProfile.available = true
            strip.expanded = true
            const card = findChild(popup, "batteryCard")
            const empty = findChild(popup, "emptyState")
            verify(card && card.visible)
            verify(!empty.visible)

            mouseClick(card)
            const degraded = findChild(popup, "profileDegraded")
            const hold = findChild(popup, "profileHold")
            const balanced = findChild(popup, "profile-balanced")
            verify(degraded && hold)
            verify(!degraded.visible)
            verify(!hold.visible)

            fakePowerProfile.performanceDegraded = "lap-detected"
            verify(degraded.visible)
            verify(!hold.visible)

            fakePowerProfile.hasHolds = true
            verify(degraded.visible)
            verify(hold.visible)

            fakePowerProfile.performanceDegraded = ""
            verify(!degraded.visible)
            verify(hold.visible)

            mouseClick(findChild(popup, "backButton"))
            fakePowerProfile.available = false
            verify(!card.visible)
            verify(empty.visible)
        }

        function test_compactStripShowsBatteryOrDesktopFallback() {
            const icon = findChild(strip, "indicatorIcon")
            const controlCenter = findChild(strip, "controlCenterIcon")
            const popupIcon = findChild(popup, "batteryPopupIcon")
            const percentage = findChild(strip, "stripPercentage")
            compare(icon.source, "battery-good-symbolic")
            compare(icon.fallback, "battery-good-symbolic")
            compare(popupIcon.fallback, "battery-good-symbolic")
            verify(percentage.visible)
            compare(percentage.text, "64%")
            verify(controlCenter && controlCenter.visible)

            strip.vertical = true
            verify(!percentage.visible)
            compare(icon.source, "battery-good-symbolic")

            fakeBattery.available = false
            verify(!icon.visible)
            verify(controlCenter.visible)
            strip.vertical = false
            verify(!percentage.visible)
            verify(strip.visible)
        }

        function test_compactStripCapsAtSixIndicators() {
            verify(findChild(strip, "dndIndicator") !== null)
            verify(findChild(strip, "audioButton") !== null)
            verify(findChild(strip, "bluetoothButton") !== null)
            verify(findChild(strip, "networkButton") !== null)
            verify(findChild(strip, "batteryButton") !== null)
            verify(findChild(strip, "controlCenterButton") !== null)
            verify(!findChild(strip, "nightLightIndicator"))
            verify(!findChild(strip, "powerProfileIcon"))
            verify(!findChild(strip, "vaultIndicator"))
        }

        function test_middleClickTogglesInhibitionWithoutOpeningPopup() {
            const target = findChild(strip, "controlCenterButton")
            const x = target.width / 2
            const y = target.height / 2
            mouseClick(target, x, y, Qt.MiddleButton)
            verify(!fakeNightLight.inhibitionHeld)
            verify(!popup.visible)

            fakeNightLight.available = true
            mouseClick(target, x, y, Qt.MiddleButton)
            verify(fakeNightLight.inhibitionHeld)
            verify(!popup.visible)

            mouseClick(target, x, y, Qt.MiddleButton)
            verify(!fakeNightLight.inhibitionHeld)
            verify(!popup.visible)
        }

        function test_popupShowsNightLightStatusAndTogglesInhibition() {
            strip.expanded = true
            fakeBattery.available = false
            const tile = findChild(popup, "nightLightTile")
            const icon = findChild(popup, "nightLightPopupIcon")
            const status = findChild(popup, "nightLightStatus")
            const empty = findChild(popup, "emptyState")
            verify(tile !== null)
            verify(!tile.visible)
            verify(empty.visible)

            fakeNightLight.available = true
            verify(tile.visible)
            verify(!empty.visible)
            compare(icon.source, "redshift-status-day-symbolic")
            compare(status.text, "Idle")

            fakeNightLight.currentTemperature = 4200
            compare(icon.source, "redshift-status-on-symbolic")
            compare(status.text, "4200 K")

            mouseClick(tile)
            verify(fakeNightLight.inhibitionHeld)
            compare(icon.source, "redshift-status-off-symbolic")
            compare(icon.color, icon.Kirigami.Theme.highlightColor)
            compare(status.text, "Inhibited")

            mouseClick(tile)
            verify(!fakeNightLight.inhibitionHeld)
            compare(status.text, "4200 K")

            fakeNightLight.running = false
            fakeNightLight.enabled = false
            compare(status.text, "Off")
            compare(icon.source, "redshift-status-off-symbolic")
        }

        function test_popupListsVaultsAndOffersActionsForEachVaultsState() {
            strip.expanded = true
            fakeBattery.available = false
            fakeVault.entries = [
                { name: "Work <b>vault</b>", device: "/work", opened: false, canToggle: true },
                { name: "Personal vault", device: "/personal", opened: true, canToggle: true }
            ]
            const empty = findChild(popup, "emptyState")
            const rows = findChild(popup, "vaultRows")
            verify(!empty.visible)
            compare(rows.count, 2)
            const work = rows.itemAt(0)
            const personal = rows.itemAt(1)
            const open = findChild(work, "vaultToggle")
            const close = findChild(personal, "vaultToggle")
            const fileManager = findChild(personal, "vaultFileManager")

            compare(findChild(work, "vaultName").text, "Work <b>vault</b>")
            compare(findChild(work, "vaultName").textFormat, Text.PlainText)
            compare(findChild(personal, "vaultName").text, "Personal vault")
            compare(open.text, "Open")
            compare(open.icon.name, "object-locked-symbolic")
            verify(!findChild(work, "vaultFileManager").visible)
            compare(close.text, "Close")
            compare(close.icon.name, "object-unlocked-symbolic")
            verify(fileManager.visible)

            const scroll = findChild(popup, "vaultScroll")
            tryVerify(() => personal.y >= work.y + work.height &&
                            fileManager.x >= close.x + close.width &&
                            open.mapToItem(scroll, 0, 0).y >= 0)
            mouseClick(open)
            mouseClick(close)
            mouseClick(fileManager)
            compare(fakeVault.requests, [["open", "/work"], ["close", "/personal"],
                                        ["fileManager", "/personal"]])

            fakeVault.available = false
            compare(rows.count, 0)
            verify(empty.visible)
            fakeVault.available = true
            compare(rows.count, 2)
            verify(!empty.visible)
        }

        function test_popupKeepsLargeVaultListsReachable_data() {
            return [{ tag: "wheel", keyboard: false }, { tag: "keyboard", keyboard: true }]
        }

        function test_popupKeepsLargeVaultListsReachable(data) {
            strip.expanded = true
            fakeBattery.available = false
            fakeVault.entries = Array.from({ length: 30 }, (_, index) => ({
                name: "Vault " + index, device: "/vault/" + index, opened: false, canToggle: true
            }))
            const rows = findChild(popup, "vaultRows")
            const last = rows.itemAt(29)
            tryVerify(() => last.y > rows.itemAt(0).y)
            verify(last.y > popup.implicitHeight)

            const scroll = findChild(popup, "vaultScroll")
            verify(scroll.visible)
            const open = findChild(last, "vaultToggle")
            if (data.keyboard) {
                findChild(rows.itemAt(0), "vaultToggle").forceActiveFocus()
                for (let index = 1; index < rows.count; index++)
                    keyClick(Qt.Key_Tab)
                verify(open.activeFocus)
            } else {
                mouseWheel(scroll, scroll.width / 2, scroll.height / 2, 0, -2400)
            }
            tryVerify(() => open.mapToItem(scroll, 0, 0).y >= 0 &&
                            open.mapToItem(scroll, 0, open.height).y <= scroll.height)
            if (data.keyboard)
                keyClick(Qt.Key_Space)
            else
                mouseClick(open)
            compare(fakeVault.requests, [["open", "/vault/29"]])
        }

        function test_bluetoothSplitTileSubViewAndStripIndicator() {
            const stripButton = findChild(strip, "bluetoothButton")
            verify(!stripButton.visible)

            fakeBluetooth.available = true
            fakeBluetooth.powered = true
            fakeBluetooth.connectedCount = 1
            fakeBluetooth.devices = [
                { path: "/org/bluez/hci1/dev_11", name: "Headset", iconName: "audio-headset", connected: true, batteryPercentage: 85 },
                { path: "/org/bluez/hci1/dev_22", name: "Mouse", iconName: "input-mouse", connected: false, batteryPercentage: -1 }
            ]
            verify(stripButton.visible)

            // Strip indicator opens the Bluetooth Sub-View directly and tints while active.
            const stripIcon = findChild(strip, "bluetoothIndicatorIcon")
            fakeBluetooth.connectedCount = 0
            compare(stripIcon.color, stripIcon.Kirigami.Theme.textColor)
            mouseClick(stripButton)
            verify(strip.expanded)
            compare(popup.activeSubView, "bluetooth")
            compare(stripIcon.color, stripIcon.Kirigami.Theme.highlightColor)
            fakeBluetooth.connectedCount = 1
            const subView = findChild(popup, "bluetoothSubView")
            verify(subView !== null)

            const powerSwitch = findChild(subView, "bluetoothPowerSwitch")
            verify(powerSwitch.checked)

            const dev0 = findChild(subView, "bluetoothDevice-0")
            const dev1 = findChild(subView, "bluetoothDevice-1")
            compare(findChild(dev0, "deviceName").text, "Headset")
            compare(findChild(dev0, "deviceStatus").text, "Connected · 85%")
            compare(findChild(dev1, "deviceName").text, "Mouse")
            compare(findChild(dev1, "deviceStatus").text, "Disconnected")

            mouseClick(dev0)
            mouseClick(dev1)
            compare(fakeBluetooth.disconnectCalls, ["/org/bluez/hci1/dev_11"])
            compare(fakeBluetooth.connectCalls, ["/org/bluez/hci1/dev_22"])

            mouseClick(findChild(subView, "bluetoothSettingsButton"))
            compare(settingsSpy.count, 1)
            compare(settingsSpy.signalArguments[0][0], "kcm_bluetooth")

            mouseClick(findChild(subView, "backButton"))
            compare(popup.activeSubView, "")

            // Home split tile: icon toggles power, label/chevron opens Sub-View.
            const status = findChild(popup, "bluetoothStatus")
            compare(status.text, "1 connected")

            const powerButton = findChild(popup, "bluetoothPowerButton")
            tryVerify(() => powerButton.visible && powerButton.width > 0 && powerButton.height > 0)
            waitForRendering(powerButton)
            mouseClick(powerButton)
            compare(fakeBluetooth.powerCalls, [false])
            compare(status.text, "Off")
            compare(popup.activeSubView, "")

            mouseClick(findChild(popup, "bluetoothSubViewButton"))
            compare(popup.activeSubView, "bluetooth")
        }

        function test_networkStripRoutingSplitTileAndHotspot() {
            fakeNetwork.available = true
            fakeNetwork.connected = false
            fakeNetwork.activeSsid = ""
            fakeNetwork.iconName = "network-wireless-disconnected-symbolic"

            const stripBtn = findChild(strip, "networkButton")
            const stripIcon = findChild(strip, "networkIndicatorIcon")
            verify(stripBtn && stripBtn.visible)
            waitForRendering(strip)
            tryVerify(() => stripBtn.width > 0 && stripBtn.height > 0)
            compare(stripIcon.color, stripIcon.Kirigami.Theme.textColor)
            mouseClick(stripBtn)
            verify(strip.expanded)
            compare(popup.activeSubView, "network")
            compare(stripIcon.color, stripIcon.Kirigami.Theme.highlightColor)
            const subView = findChild(popup, "networkSubView")
            verify(subView && subView.visible)

            mouseClick(findChild(subView, "backButton"))
            compare(popup.activeSubView, "")
            compare(stripIcon.color, stripIcon.Kirigami.Theme.textColor)
            waitForRendering(popup)

            // Home split Wi-Fi tile: icon toggles Wi-Fi, label/chevron opens Network Sub-View.
            // Disconnected with Wi-Fi enabled: toggle is checked/tinted, Sub-View button is NOT checked.
            const toggleBtn = findChild(popup, "networkToggleButton")
            const subViewBtn = findChild(popup, "networkSubViewButton")
            tryVerify(() => toggleBtn && toggleBtn.visible && toggleBtn.width > 0)
            verify(subViewBtn && subViewBtn.visible && subViewBtn.width > 0)
            verify(toggleBtn.checked)
            compare(toggleBtn.icon.color, toggleBtn.Kirigami.Theme.highlightColor)
            verify(!subViewBtn.checked)
            compare(findChild(popup, "networkStatus").text, "Disconnected")

            // Connected: both toggle and Sub-View button have active accent styling.
            fakeNetwork.connected = true
            fakeNetwork.activeSsid = "HomeWifi"
            fakeNetwork.iconName = "network-wireless-signal-excellent-symbolic"
            verify(subViewBtn.checked)
            compare(findChild(popup, "networkStatus").text, "HomeWifi")

            mouseClick(toggleBtn)
            compare(fakeNetwork.commands, [["toggleWifi", false]])
            compare(toggleBtn.icon.color, toggleBtn.Kirigami.Theme.textColor)
            mouseClick(subViewBtn)
            compare(popup.activeSubView, "network")
            mouseClick(findChild(popup, "backButton"))

            // Hotspot tile: opens KCM when no AP profile exists, toggles when one exists
            const hotspotTile = findChild(popup, "hotspotTile")
            verify(hotspotTile && hotspotTile.visible)
            mouseClick(hotspotTile)
            compare(settingsSpy.count, 1)
            compare(settingsSpy.signalArguments[0][0], "kcm_networkmanagement")

            fakeNetwork.hasHotspotProfile = true
            mouseClick(hotspotTile)
            compare(fakeNetwork.commands[1], ["toggleHotspot"])
            verify(fakeNetwork.hotspotActive)
        }

        function test_airplaneModeTileReflectsStateAndToggles() {
            strip.expanded = true
            const tile = findChild(popup, "airplaneModeTile")
            verify(tile)
            verify(!tile.visible)

            fakeNetwork.airplaneModeAvailable = true
            verify(tile.visible)
            verify(!tile.checked)
            compare(findChild(tile, "airplaneModeStatus").text, "Off")

            mouseClick(tile)
            compare(fakeNetwork.airplaneModeCalls, [["toggle"]])
            verify(tile.checked)
            compare(findChild(tile, "airplaneModeStatus").text, "On")

            // External radio state change updates tile live
            fakeNetwork.airplaneModeActive = false
            verify(!tile.checked)
            compare(findChild(tile, "airplaneModeStatus").text, "Off")
        }

        function test_networkSubViewActions() {
            fakeNetwork.available = true
            fakeNetwork.connected = true
            fakeNetwork.activeSsid = "Cafe"
            fakeNetwork.accessPoints = [
                { ssid: "Cafe", apPath: "/ap/1", strength: 80, security: "psk", saved: true, profilePath: "/conn/1", active: true },
                { ssid: "Home", apPath: "/ap/2", strength: 70, security: "psk", saved: true, profilePath: "/conn/2", active: false },
                { ssid: "Guest", apPath: "/ap/3", strength: 60, security: "sae", saved: false, profilePath: "", active: false },
                { ssid: "Corp", apPath: "/ap/4", strength: 50, security: "enterprise", saved: false, profilePath: "", active: false },
            ]

            strip.expanded = true
            popup.activeSubView = "network"
            const subView = findChild(popup, "networkSubView")
            verify(subView && subView.visible)

            const rows = findChild(subView, "apRepeater")
            verify(rows)
            compare(rows.count, 4)

            // Active -> disconnect
            mouseClick(findChild(rows.itemAt(0), "apRow"))
            compare(fakeNetwork.commands[0], ["disconnectActive"])

            // Saved -> one-click connect
            mouseClick(findChild(rows.itemAt(1), "apRow"))
            compare(fakeNetwork.commands[1], ["connectSaved", "/conn/2", "/ap/2"])

            // Unsaved WPA/SAE -> inline passphrase
            const guestItem = rows.itemAt(2)
            verify(!findChild(guestItem, "passphraseRow").visible)
            mouseClick(findChild(guestItem, "apRow"))
            verify(findChild(guestItem, "passphraseRow").visible)
            const field = findChild(guestItem, "passphraseField")
            field.text = "hunter2"
            mouseClick(findChild(guestItem, "connectPassphraseButton"))
            compare(fakeNetwork.commands[2], ["connectWithPassphrase", "/ap/3", "hunter2"])

            // Enterprise (802.1X) -> KCM
            mouseClick(findChild(rows.itemAt(3), "apRow"))
            compare(settingsSpy.count, 1)
            compare(settingsSpy.signalArguments[0][0], "kcm_networkmanagement")

            // Hidden Network & Network Settings -> KCM
            mouseClick(findChild(subView, "hiddenNetworkButton"))
            compare(settingsSpy.count, 2)
            mouseClick(findChild(subView, "networkSettingsButton"))
            compare(settingsSpy.count, 3)

            // Master Wi-Fi switch
            const wifiSwitch = findChild(subView, "wifiSwitch")
            mouseClick(wifiSwitch)
            compare(fakeNetwork.commands[3], ["setWifiEnabled", false])
        }

        function test_audioStripSpeakerClickScrollAndMiddleClick() {
            verify(!findChild(strip, "audioButton").visible)

            fakeAudio.available = true
            fakeAudio.outputAvailable = true
            fakeAudio.outputName = "alsa_output.speakers"
            fakeAudio.outputDescription = "Speakers"
            fakeAudio.outputVolume = 50
            fakeAudio.outputMuted = false
            fakeAudio.outputs = [
                { name: "alsa_output.speakers", description: "Speakers", volume: 50, muted: false, isDefault: true }
            ]

            const button = findChild(strip, "audioButton")
            const icon = findChild(strip, "audioIndicatorIcon")
            verify(button && button.visible)
            compare(icon.source, "audio-volume-medium-symbolic")

            // Wheel scroll steps output volume without opening popup
            mouseWheel(button, button.width / 2, button.height / 2, 0, 120)
            verify(!popup.visible)
            compare(fakeAudio.calls, [["stepOutputVolume", 1]])

            // Middle click toggles output mute without opening popup
            mouseClick(button, button.width / 2, button.height / 2, Qt.MiddleButton)
            verify(!popup.visible)
            verify(fakeAudio.outputMuted)
            compare(icon.source, "audio-volume-muted-symbolic")

            // Left click opens Audio Sub-View on Outputs tab
            mouseClick(button)
            verify(popup.visible)
            compare(popup.activeSubView, "audio")
            const subView = findChild(popup, "audioSubView")
            verify(subView && subView.visible)
            verify(findChild(subView, "outputsTab").checked)
            verify(!findChild(subView, "inputsTab").checked)
        }

        function test_audioHomeSlidersAndAudioSubViewTabsAndSettings() {
            fakeAudio.available = true
            fakeAudio.outputAvailable = true
            fakeAudio.outputName = "alsa_output.speakers"
            fakeAudio.outputDescription = "Speakers"
            fakeAudio.outputVolume = 40
            fakeAudio.outputMuted = false
            fakeAudio.micAvailable = true
            fakeAudio.micName = "alsa_input.mic"
            fakeAudio.micDescription = "Built-in Mic"
            fakeAudio.micVolume = 25
            fakeAudio.micMuted = false
            fakeAudio.outputs = [
                { name: "alsa_output.speakers", description: "Speakers", volume: 40, muted: false, isDefault: true },
                { name: "bluez_output.headphones", description: "Headphones", volume: 70, muted: false, isDefault: false }
            ]
            fakeAudio.inputs = [
                { name: "alsa_input.mic", description: "Built-in Mic", volume: 25, muted: false, isDefault: true },
                { name: "usb_input.headset", description: "Headset Mic", volume: 80, muted: true, isDefault: false }
            ]

            strip.expanded = true
            const section = findChild(popup, "audioSection")
            verify(section && section.visible)
            compare(findChild(section, "outputVolumePercentage").text, "40%")
            compare(findChild(section, "micVolumePercentage").text, "25%")

            const outputSlider = findChild(section, "outputVolumeSlider")
            const micSlider = findChild(section, "micVolumeSlider")
            wait(0)
            mouseClick(outputSlider, outputSlider.width - 1, outputSlider.height / 2)
            compare(fakeAudio.outputVolume, 100)
            compare(findChild(section, "outputVolumePercentage").text, "100%")

            mouseClick(findChild(section, "outputMuteButton"))
            verify(fakeAudio.outputMuted)

            mouseClick(micSlider, 1, micSlider.height / 2)
            compare(fakeAudio.micVolume, 0)
            mouseClick(findChild(section, "micMuteButton"))
            verify(fakeAudio.micMuted)

            // Navigate to Audio Sub-View from Home
            mouseClick(findChild(section, "audioSubViewButton"))
            compare(popup.activeSubView, "audio")
            const subView = findChild(popup, "audioSubView")
            verify(subView && subView.visible)

            // Outputs tab (default): switch default sink
            const headphonesRadio = findChild(subView, "outputDefaultRadio1")
            verify(headphonesRadio && headphonesRadio.visible)
            compare(headphonesRadio.text, "Headphones")
            mouseClick(headphonesRadio)
            compare(fakeAudio.outputName, "bluez_output.headphones")

            // Switch to Inputs tab and switch default source
            mouseClick(findChild(subView, "inputsTab"))
            const headsetRadio = findChild(subView, "inputDefaultRadio1")
            verify(headsetRadio && headsetRadio.visible)
            compare(headsetRadio.text, "Headset Mic")
            mouseClick(headsetRadio)
            compare(fakeAudio.micName, "usb_input.headset")

            // Audio Settings... footer link
            mouseClick(findChild(subView, "audioSettingsButton"))
            compare(settingsSpy.count, 1)
            compare(settingsSpy.signalArguments[0][0], "kcm_pulseaudio")

            // Back button returns to Home
            mouseClick(findChild(subView, "backButton"))
            compare(popup.activeSubView, "")
        }

        function test_audioAppsTabStreamsAndEmptyState() {
            fakeAudio.available = true
            fakeAudio.outputAvailable = true
            fakeAudio.outputName = "alsa_output.speakers"
            fakeAudio.outputDescription = "Speakers"
            fakeAudio.outputVolume = 50
            fakeAudio.outputs = [
                { name: "alsa_output.speakers", description: "Speakers", volume: 50, muted: false, isDefault: true }
            ]

            strip.expanded = true
            popup.activeSubView = "audio"
            wait(0)
            const subView = findChild(popup, "audioSubView")
            verify(subView && subView.visible)

            mouseClick(findChild(subView, "appsTab"))
            compare(subView.activeTab, "apps")
            const emptyLabel = findChild(subView, "emptyStreamsLabel")
            verify(emptyLabel && emptyLabel.visible)

            fakeAudio.streams = [
                { index: 12, name: "Firefox", iconName: "firefox", volume: 60, muted: false, volumeWritable: true },
                { index: 19, name: "Fixed Stream", iconName: "audio-symbolic", volume: 100, muted: false, volumeWritable: false }
            ]
            wait(0)
            verify(!emptyLabel.visible)

            const row0 = findChild(subView, "streamRow0")
            const row1 = findChild(subView, "streamRow1")
            verify(row0 && row0.visible)
            verify(row1 && row1.visible)

            const mute0 = findChild(subView, "streamMute0")
            const mute1 = findChild(subView, "streamMute1")
            const slider1 = findChild(subView, "streamSlider1")
            verify(mute0.enabled)
            verify(findChild(subView, "streamSlider0").enabled)
            verify(!mute1.enabled)
            verify(!slider1.enabled)

            mouseClick(mute0)
            verify(fakeAudio.streams[0].muted)
            compare(fakeAudio.calls[0][0], "setStreamMute")
            compare(fakeAudio.calls[0][1], 12)
            compare(fakeAudio.calls[0][2], true)

            wait(0)
            const slider0 = findChild(subView, "streamSlider0")
            verify(slider0 && slider0.visible)
            mouseClick(slider0, 1, slider0.height / 2)
            compare(fakeAudio.streams[0].volume, 0)
            compare(fakeAudio.calls[1][0], "setStreamVolume")
            compare(fakeAudio.calls[1][1], 12)
            compare(fakeAudio.calls[1][2], 0)

            // Live stream removal updates the Apps tab without restarting
            fakeAudio.streams = [fakeAudio.streams[1]]
            wait(0)
            verify(findChild(subView, "streamRow1") === null)
            verify(findChild(subView, "streamRow0") !== null)
            verify(!findChild(subView, "streamSlider0").enabled)
        }

        function test_dndTileAndStripIndicator() {
            const indicator = findChild(strip, "dndIndicator")
            const tile = findChild(popup, "dndTile")
            const statusLabel = findChild(popup, "dndStatus")
            verify(indicator !== null)
            verify(tile !== null)
            verify(statusLabel !== null)

            // Unavailable: both indicator and tile are hidden.
            verify(!indicator.visible)
            strip.expanded = true
            verify(!tile.visible)

            // Available and off: tile visible with "Off", indicator hidden.
            fakeDnd.available = true
            waitForRendering(tile)
            verify(!indicator.visible)
            verify(tile.visible)
            verify(tile.width > 0 && tile.height > 0)
            verify(!tile.checked)
            compare(statusLabel.text, "Off")

            // Click tile -> toggles manual DND on -> "On", checked, strip indicator visible.
            mouseClick(tile)
            compare(fakeDnd.toggles, 1)
            verify(tile.checked)
            compare(statusLabel.text, "On")
            verify(indicator.visible)

            // External/automatic inhibition (inhibited without manual) -> "Inhibited", checked, strip indicator visible.
            fakeDnd.manual = false
            fakeDnd.inhibited = true
            wait(0)
            verify(tile.checked)
            compare(statusLabel.text, "Inhibited")
            verify(indicator.visible)

            // Unavailable while inhibited -> strip indicator and tile hide.
            fakeDnd.available = false
            wait(0)
            verify(!indicator.visible)
            verify(!tile.visible)
        }

        function test_powerActionsRowVisibilityCollapseAndDispatch() {
            strip.expanded = true

            const row = findChild(popup, "powerActionsRow")
            const lockBtn = findChild(popup, "lockButton")
            const sleepBtn = findChild(popup, "sleepButton")
            const hibernateBtn = findChild(popup, "hibernateButton")
            const powerOffBtn = findChild(popup, "powerOffButton")
            const empty = findChild(popup, "emptyState")
            verify(row && lockBtn && sleepBtn && hibernateBtn && powerOffBtn && empty)

            // Unavailable -> bottom row collapses cleanly without extra height.
            waitForRendering(popup)
            verify(!row.visible)
            const baseHeight = popup.implicitHeight

            // Partial availability (Hibernate hidden) -> row visible, 3 buttons visible.
            fakePowerAction.available = true
            fakePowerAction.canLock = true
            fakePowerAction.canSuspend = true
            fakePowerAction.canHibernate = false
            fakePowerAction.canPowerOff = true
            waitForRendering(row)
            verify(row.visible)
            verify(popup.implicitHeight > baseHeight)
            verify(lockBtn.visible && sleepBtn.visible && !hibernateBtn.visible && powerOffBtn.visible)
            verify(lockBtn.width > 0 && sleepBtn.width > 0 && powerOffBtn.width > 0)

            // Enable Hibernate as well and click all four buttons.
            fakePowerAction.canHibernate = true
            waitForRendering(hibernateBtn)
            verify(hibernateBtn.visible && hibernateBtn.width > 0)

            mouseClick(lockBtn)
            mouseClick(sleepBtn)
            mouseClick(hibernateBtn)
            mouseClick(powerOffBtn)
            compare(fakePowerAction.calls, ["lock", "sleep", "hibernate", "powerOff"])

            // All individual capabilities false -> row collapses back to baseHeight.
            fakePowerAction.canLock = false
            fakePowerAction.canSuspend = false
            fakePowerAction.canHibernate = false
            fakePowerAction.canPowerOff = false
            tryCompare(row, "visible", false)
            tryCompare(popup, "implicitHeight", baseHeight)

            // When all other subsystems are also unavailable, emptyState reappears.
            fakeBattery.available = false
            tryCompare(empty, "visible", true)
        }

        function test_homeTilesPreserveReactiveCheckedBindingAfterClick() {
            strip.expanded = true
            fakeNetwork.available = true
            fakeNetwork.wifiEnabled = true
            fakeNetwork.wifiHardwareEnabled = true
            fakeNetwork.connected = true
            fakeNetwork.hasHotspotProfile = true
            fakeNetwork.hotspotActive = false
            fakeBluetooth.available = true
            fakeBluetooth.powered = true
            fakeNightLight.available = true
            fakeNightLight.enabled = true
            fakeNightLight.inhibited = false
            fakeDnd.available = true
            fakeDnd.inhibited = false
            waitForRendering(popup)

            // Click sub-view button; checked must stay bound to popup.network.connected (not toggle off).
            const subViewBtn = findChild(popup, "networkSubViewButton")
            verify(subViewBtn.checked)
            mouseClick(subViewBtn)
            verify(subViewBtn.checked)
            fakeNetwork.connected = false
            verify(!subViewBtn.checked)
            fakeNetwork.connected = true
            verify(subViewBtn.checked)

            // Click toggle buttons when controller state flips externally afterwards; binding must survive.
            mouseClick(findChild(popup, "backButton"))
            waitForRendering(popup)
            const netToggle = findChild(popup, "networkToggleButton")
            const btPower = findChild(popup, "bluetoothPowerButton")
            const hotspotTile = findChild(popup, "hotspotTile")
            const nightLightTile = findChild(popup, "nightLightTile")
            const dndTile = findChild(popup, "dndTile")

            // Simulate no-op click (or external revert) by mutating backend after click.
            mouseClick(hotspotTile)
            fakeNetwork.hotspotActive = false
            verify(!hotspotTile.checked)
            fakeNetwork.hotspotActive = true
            verify(hotspotTile.checked)

            mouseClick(netToggle)
            fakeNetwork.wifiEnabled = true
            verify(netToggle.checked)
            mouseClick(btPower)
            fakeBluetooth.powered = true
            verify(btPower.checked)
            mouseClick(nightLightTile)
            fakeNightLight.inhibited = false
            verify(nightLightTile.checked)
            mouseClick(dndTile)
            fakeDnd.inhibited = false
            verify(!dndTile.checked)
        }
    }
}

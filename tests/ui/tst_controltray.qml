import QtQuick
import QtTest
import "../../plasmoid/contents/ui" as Tray

Item {
    width: 640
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
        id: fakeVault
        property bool available: true
        property bool hasOpenVaults: false
        property var entries: []
        property var requests: []

        function openVault(device) { requests.push(["open", device]) }
        function closeVault(device) { requests.push(["close", device]) }
        function openVaultInFileManager(device) { requests.push(["fileManager", device]) }
    }

    Tray.CompactStrip {
        id: strip
        battery: fakeBattery
        vault: fakeVault
        onExpansionRequested: value => expanded = value
    }

    Tray.ExpandedPopup {
        id: popup
        y: strip.height
        battery: fakeBattery
        vault: fakeVault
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
            fakeVault.available = true
            fakeVault.hasOpenVaults = false
            fakeVault.entries = []
            fakeVault.requests = []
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

        function test_compactStripShowsOpenVaultsInBothPanelOrientations() {
            const indicator = findChild(strip, "vaultIndicator")
            const batteryIcon = findChild(strip, "indicatorIcon")
            verify(!indicator.visible)

            fakeVault.hasOpenVaults = true
            verify(indicator.visible)
            compare(indicator.source, "plasmavault-symbolic")
            tryVerify(() => indicator.x > batteryIcon.x)

            strip.vertical = true
            tryVerify(() => indicator.y > batteryIcon.y)

            fakeVault.available = false
            verify(!indicator.visible)
            fakeVault.available = true
            verify(indicator.visible)
            fakeVault.hasOpenVaults = false
            verify(!indicator.visible)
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
    }
}

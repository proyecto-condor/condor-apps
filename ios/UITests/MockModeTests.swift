import XCTest

/// Runs the app in mock mode: the real Rust core in the app, no network, no tunnel. Each step
/// attaches a screenshot (the README's come from here).
final class MockModeTests: XCTestCase {
    private let lateBlock = "login[.]pagos-banco[.]test"

    override func setUp() {
        continueAfterFailure = false
    }

    func testTurningOnShowsTheCoresOwnCountsBlocksAndContribution() {
        let app = XCUIApplication()
        app.launchArguments = ["-CondorMocks", "YES"]
        app.launch()

        XCTAssertTrue(app.staticTexts["mock-marker"].waitForExistence(timeout: 5))
        attach("ios-off")

        app.buttons["power"].tap()
        allowNotifications()
        if app.staticTexts["Activando"].waitForExistence(timeout: 2) {
            attach("ios-connecting")
        }

        // Two of the fake queries are on the shipped test list; one more is blocked a moment later.
        let blocked = app.staticTexts.matching(identifier: "blocked-today").firstMatch
        XCTAssertTrue(blocked.waitForExistence(timeout: 8))
        let lastBlock = app.buttons["last-block"]
        XCTAssertTrue(wait(for: lastBlock, labelContaining: lateBlock, timeout: 10))
        // The row reads "label, value" to VoiceOver.
        XCTAssertEqual(blocked.label.components(separatedBy: ", ").last, "3")
        attach("ios-notification")
        // The banner goes away on its own.
        sleep(7)
        attach("ios-on")

        lastBlock.tap()
        XCTAssertTrue(app.staticTexts[lateBlock].waitForExistence(timeout: 3))
        attach("ios-blocked")
        closeSheet(in: app)

        app.buttons["settings"].tap()
        let toggle = app.switches["contribute-browsing"]
        XCTAssertTrue(toggle.waitForExistence(timeout: 3))
        if toggle.value as? String != "1" {
            flip(toggle)
        }
        // The fake queries hold one rare domain; the local sink counts it, nothing is sent.
        let sent = app.staticTexts.matching(identifier: "candidates-sent").firstMatch
        XCTAssertTrue(sent.waitForExistence(timeout: 5))
        XCTAssertTrue(sent.label.hasSuffix("1"), sent.label)
        attach("ios-settings")

        flip(toggle)
        XCTAssertTrue(sent.waitForNonExistence(timeout: 3))
    }

    /// A tap that lands while the sheet still settles is dropped, so it is tried twice.
    private func closeSheet(in app: XCUIApplication) {
        let close = app.buttons["Cerrar"]
        for _ in 0..<2 where close.exists {
            close.tap()
            _ = close.waitForNonExistence(timeout: 2)
        }
        XCTAssertFalse(close.exists)
    }

    /// The control inside the labelled toggle row.
    private func flip(_ toggle: XCUIElement) {
        let control = toggle.switches.firstMatch
        XCTAssertTrue(control.waitForExistence(timeout: 3))
        control.tap()
    }

    /// The system asks once, when protection is first turned on.
    private func allowNotifications() {
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        let allow = springboard.buttons.matching(NSPredicate(format: "label IN %@", ["Permitir", "Allow"])).firstMatch
        if allow.waitForExistence(timeout: 8) {
            allow.tap()
        }
    }

    private func wait(for element: XCUIElement, labelContaining text: String, timeout: TimeInterval) -> Bool {
        let predicate = NSPredicate(format: "label CONTAINS %@", text)
        let expectation = XCTNSPredicateExpectation(predicate: predicate, object: element)
        return XCTWaiter().wait(for: [expectation], timeout: timeout) == .completed
    }

    private func attach(_ name: String) {
        let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }
}

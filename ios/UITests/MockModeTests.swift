import XCTest

/// Runs the app in mock mode: the real Rust core in the app, no network, no tunnel.
final class MockModeTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    func testTurningOnShowsTheCoresOwnCounts() {
        let app = XCUIApplication()
        app.launchArguments = ["-CondorMocks", "YES"]
        app.launch()

        XCTAssertTrue(app.staticTexts["mock-marker"].waitForExistence(timeout: 5))
        attach("ios-off")

        app.buttons["turn-on"].tap()

        // Two of the four fake queries are on the shipped test list.
        let blocked = app.staticTexts.matching(identifier: "blocked-today").firstMatch
        XCTAssertTrue(blocked.waitForExistence(timeout: 5))
        // The row reads "label, value" to VoiceOver.
        XCTAssertEqual(blocked.label.components(separatedBy: ", ").last, "2")
        XCTAssertFalse(app.buttons["turn-on"].exists)
        attach("ios-on")
    }

    private func attach(_ name: String) {
        let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }
}

import Foundation

extension CoreConfig {
    /// The core's config for this process. The shipped list and the popular-domains file are
    /// read from this bundle (the app's or the tunnel's); `folder` keeps the list in use and the
    /// waiting candidates between runs.
    static func make(
        folder: URL,
        resolver: Resolver,
        submission: Submission,
        contributeBrowsing: Bool
    ) -> CoreConfig? {
        guard
            let shipped = Bundle.main.url(forResource: "threat-list", withExtension: "txt"),
            let popular = Bundle.main.url(forResource: "popular-domains", withExtension: "bin")
        else {
            return nil
        }
        return CoreConfig(
            listPath: folder.appendingPathComponent("list").path,
            sourcePath: shipped.path,
            resolver: resolver,
            utcOffsetSeconds: Int32(TimeZone.current.secondsFromGMT()),
            sharedFolder: folder.path,
            popularPath: popular.path,
            submission: submission,
            contributeBrowsing: contributeBrowsing
        )
    }
}

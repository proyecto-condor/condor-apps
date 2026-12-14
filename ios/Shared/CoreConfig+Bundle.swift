import Foundation

extension CoreConfig {
    /// The core's config for this process. The shipped list is read from this bundle (the
    /// app's or the tunnel's); `listURL` is where the list in use is kept between runs.
    static func make(listURL: URL, resolver: Resolver) -> CoreConfig? {
        guard let shipped = Bundle.main.url(forResource: "test-list", withExtension: "txt") else {
            return nil
        }
        return CoreConfig(
            listPath: listURL.path,
            sourcePath: shipped.path,
            resolver: resolver,
            utcOffsetSeconds: Int32(TimeZone.current.secondsFromGMT())
        )
    }
}

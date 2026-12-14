import Foundation
import Network
import os

/// Sends the queries the core allows to a public resolver and hands back the answer.
/// The tunnel's own traffic does not go through the tunnel, so there is no loop. Reading the
/// network's own DNS servers instead is still open (docs/adr/0009).
final class UpstreamResolver {
    private static let server = NWEndpoint.hostPort(host: "1.1.1.1", port: 53)
    private static let timeout: DispatchTimeInterval = .seconds(5)

    private let queue = DispatchQueue(label: "org.proyectocondor.app.tunnel.upstream")
    private let log = Logger(subsystem: "org.proyectocondor.app.tunnel", category: "upstream")

    /// `answer` is not called when the resolver does not answer; the asking app then retries
    /// as it would with any lost DNS packet.
    func resolve(_ query: Data, answer: @escaping (Data) -> Void) {
        let connection = NWConnection(to: Self.server, using: .udp)
        connection.stateUpdateHandler = { [log] state in
            if case .failed(let error) = state {
                log.error("upstream failed: \(error.localizedDescription, privacy: .public)")
                connection.cancel()
            }
        }
        connection.start(queue: queue)
        connection.send(content: query, completion: .idempotent)
        connection.receiveMessage { data, _, _, _ in
            if let data {
                answer(data)
            }
            connection.cancel()
        }
        queue.asyncAfter(deadline: .now() + Self.timeout) {
            connection.cancel()
        }
    }
}

import NetworkExtension

/// The tunnel claims one address only: a virtual DNS resolver. The system sends every DNS
/// query there and nothing else, so no other traffic ever enters the tunnel.
enum TunnelSettings {
    /// RFC 2544 benchmarking range: never a real host on the user's network.
    static let resolver = "198.18.0.1"
    static let device = "198.18.0.2"

    static func make() -> NEPacketTunnelNetworkSettings {
        let settings = NEPacketTunnelNetworkSettings(tunnelRemoteAddress: resolver)

        let ipv4 = NEIPv4Settings(addresses: [device], subnetMasks: ["255.255.255.255"])
        ipv4.includedRoutes = [NEIPv4Route(destinationAddress: resolver, subnetMask: "255.255.255.255")]
        settings.ipv4Settings = ipv4

        let dns = NEDNSSettings(servers: [resolver])
        // The empty domain matches every name: all lookups go to the tunnel's resolver.
        dns.matchDomains = [""]
        settings.dnsSettings = dns

        settings.mtu = 1500
        return settings
    }
}

# Android network preflight and DNS transport

`AndroidNetworkReadiness.read()` inspects the calling app's default network before
Cóndor starts its own VPN. It requires the normal `ACCESS_NETWORK_STATE` permission
included in the library manifest. It never changes settings, opens sockets, logs
configuration or selects a public fallback resolver.

`NetworkReadiness.Ready` carries the network handle and the original DNS addresses
in preference order, including IPv6. It means only that this network configuration
can be considered for the future DNS-only service, not that the user is protected.
The application service binds forwarding sockets to the original network and
protects them from the VPN.

Unavailable states:

- No default network, missing metadata or a network change during the read.
- A VPN is the caller's visible default transport. This is not a system-wide VPN
  inventory; other profiles or VPNs excluding this app may be invisible. The later
  consent/lifecycle implementation must also handle revocation and races.
- Strict private DNS, identified by a configured server name, even if not validated.
- Active opportunistic encrypted DNS: plaintext forwarding must not downgrade it.
- No DNS servers: do not silently substitute Google, Cloudflare or another resolver.

Android 8 has no private DNS API; the API 28 calls are guarded. A snapshot can become
stale immediately after reading; the future service must observe network changes
and keep internet connectivity when it cannot safely filter. Do not call this as
an active-service health check: our own VPN would also be reported as a VPN.

Tests use literal snapshots and reserved IP addresses, with no live services or DNS
lookups. Android lint checks SDK/permission usage and the library build validates
the platform adapter. On-device detection and lifecycle tests are still pending.

References:
- [LinkProperties private DNS contract](https://developer.android.com/reference/android/net/LinkProperties#getPrivateDnsServerName())
- [ConnectivityManager default network](https://developer.android.com/reference/android/net/ConnectivityManager#getActiveNetwork())
- [Issue #5](https://github.com/proyecto-condor/condor-apps/issues/5), AD-1 and the Android risks.

`DnsPacket` validates the narrow IPv4/UDP tunnel framing and writes response
headers. It never parses DNS names or decides whether to block. Unsupported TCP,
fragments, IP options, malformed lengths and corrupt checksums throw an address-free
error, which the app handles by closing the tunnel. IPv4 response UDP checksums
are zero (permitted by IPv4); header checksums are calculated.

`OriginalDnsForwarder` uses connected, bound/protected UDP sockets, a single
in-flight query and transaction/response checks. It tries the original network's
resolvers in preference order, advancing only on a receive timeout or an
unreachable port. A two-second monotonic receive budget is shared across the
remaining servers. Every socket is prepared before connecting; preparation
failures and invalid responses abort rather than trying another resolver.
It never substitutes a public resolver or retries a server in the same exchange.
Closing the transport closes the pending socket and prevents another attempt.
Tests use loopback fake UDP peers to verify failover, exhaustion, preference,
cancellation and refusal, never a real DNS service.

This transport is not a complete VPN acceptance implementation. See `app/README.md`
for the signed-list activation gate and the remaining TCP/recovery/device tests.

Project priority remains iOS first (ADR 0008). This branch preserves the existing
Android prototype; it does not change that release decision.

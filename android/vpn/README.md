# `android/vpn`

`VpnService` that sets up a virtual DNS, reads the DNS packets, passes them to `condor-ffi::handle_dns_packet` and forwards the allowed queries to the original DNS.

Known risks: it conflicts with another active VPN; Android's strict "Private DNS" can bypass the filter. See the spec.

# `android/vpn`

`CondorVpnService` claims one address, a virtual resolver, so only DNS enters the tunnel. Each packet goes to the core (`condor-ffi`); what it allows is sent to the DNS server of the phone's own network. Every failure takes the tunnel down or forwards the query: never leave the phone without internet.

- Runs in its own process, `:condor_mobile` (process names can't have hyphens), so the screen can close.
- Starts with the phone if the person left protection on.
- The screen and the service talk by broadcasts protected with a signature permission.

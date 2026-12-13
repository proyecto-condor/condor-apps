# Android entry point

The exported launcher Activity reads network/core status and requests consent only
when ready. The non-exported VPN service requires BIND_VPN_SERVICE. No receiver
is registered; always-on and automatic restart are not yet supported.

`res/layout` owns the scrollable screen, `res/values` owns Spanish copy and theme
tokens, and `res/drawable-nodpi` contains the unmodified official brand assets.
Android resource directories cannot contain Markdown; their documentation lives
here. The assets come from `condor-web/brands/logo`, commit `8228f87` (MIT).

`res/mipmap-anydpi` defines the adaptive launcher icon, `res/drawable` supplies
its safe-area inset, `res/xml` excludes backup/transfer data, and `res/values-v27`
adds dark navigation-bar symbols on Android versions that support them.

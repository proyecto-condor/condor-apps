# Android entry point

The exported launcher Activity reads core status only. No VPN or receiver is registered.

`res/layout` owns the scrollable screen, `res/values` owns Spanish copy and theme
tokens, and `res/drawable-nodpi` contains the unmodified official brand assets.
Android resource directories cannot contain Markdown; their documentation lives
here. The assets come from `condor-web/brands/logo`, commit `8228f87` (MIT).

`res/mipmap-anydpi` defines the adaptive launcher icon, `res/drawable` supplies
its safe-area inset, `res/xml` excludes backup/transfer data, and `res/values-v27`
adds dark navigation-bar symbols on Android versions that support them.

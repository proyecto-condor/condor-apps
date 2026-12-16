# `android/app`

The same screen as iOS: one power control, "Protección activa" or "desactivada", the last block, today's count, the list in use and a settings sheet with "Enviar sitios nuevos para revisión".

- Turning on asks for the VPN permission (and, from Android 13, notifications). Nothing else.
- Dark only, drawn with plain views so the app stays small on old phones.
- User-facing text in neutral Spanish, in `strings.xml`.
- No block page: a blocked name does not resolve, so the block is told by a notification.

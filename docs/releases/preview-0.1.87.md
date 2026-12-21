**Technical preview for trying Mycena.** Not on Google Play yet, not security-audited, and not a replacement for emergency services.

### New in this preview

- **Much less battery drain while a relay connection is up.** The app re-dialed contacts who were offline through the relay every 5 seconds, which kept the phone's mobile radio awake all the time. Attempts to the same contact now wait longer each time (15 seconds up to 10 minutes) and start fresh when you scan or tap a contact, when the network changes, or once the contact was reached. Keep-alive pings to the relay go out every 60 seconds instead of every 15.
- Contacts waiting for a relay connection now take turns, so one offline contact no longer blocks the others.

### What you can try

- End-to-end encrypted chat and groups, no account and no phone number
- Automatic connection to other Mycena phones on the same Wi-Fi, also without internet
- Bluetooth links between Android phones (implemented, not yet hardware-verified)
- Crisis mode with help requests, resource map and volunteer tasks
- Optional internet relay (`mycena-relay.fly.dev`, currently the only one) to find peers across networks

Store-and-forward delivery and direct Wi-Fi links are experimental prototypes. What comes next is in the [roadmap](https://github.com/mycena-project/Mycena/blob/main/docs/ROADMAP.md); known limits are in [KNOWN_LIMITATIONS.md](https://github.com/mycena-project/Mycena/blob/main/docs/KNOWN_LIMITATIONS.md).

### Install

Scan the QR code in the README or download `mycena-0.1.87-preview-android-debug.apk` below and open it on an Android 8+ phone (allow installing from this source), or run `adb install -r mycena-0.1.87-preview-android-debug.apk`.
This preview installs over 0.1.79 through 0.1.86 and keeps the data on the phone. Previews 0.1.78 and earlier still need an uninstall first.
The APK is signed with a preview test key, so sharing the app phone-to-phone is not available in this build.
Verify the download: `shasum -a 256 -c SHA256SUMS.txt`

### License

AGPL-3.0-or-later. If you modify Mycena or the relay and run it as a network service, offer the corresponding source to its users.

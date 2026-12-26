**Technical preview for trying Mycena.** Not on Google Play yet, not security-audited, and not a replacement for emergency services.

### New in this preview

- **Less battery use in the background.** The app wrote every internal trace message of its network and database libraries to the Android log (hundreds of lines per second). It now logs only information and warnings.
- **No local discovery over mobile data.** Nearby-device discovery (mDNS) ran on the mobile-data connection too, even while on Wi-Fi, which kept the mobile radio awake. It now runs only on networks that support it, such as Wi-Fi.
- **Calmer WebRTC polling.** Without an active WebRTC connection the app checks for new connections every 5 seconds instead of every 0.4 seconds.
- **Fix: messages for Bluetooth and Wi-Fi Direct could be lost.** The senders for Bluetooth, Wi-Fi Direct and WebRTC took messages from a shared queue and each dropped the ones meant for the other two. Each sender now takes only its own messages.

### What you can try

- End-to-end encrypted chat and groups, no account and no phone number
- Automatic connection to other Mycena phones on the same Wi-Fi, also without internet
- Bluetooth links between Android phones (implemented, not yet hardware-verified)
- Crisis mode with help requests, resource map and volunteer tasks
- Optional internet relay (`mycena-relay.fly.dev`, currently the only one) to find peers across networks

Store-and-forward delivery and direct Wi-Fi links are experimental prototypes. What comes next is in the [roadmap](https://github.com/mycena-project/Mycena/blob/main/docs/ROADMAP.md); known limits are in [KNOWN_LIMITATIONS.md](https://github.com/mycena-project/Mycena/blob/main/docs/KNOWN_LIMITATIONS.md).

### Install

Scan the QR code in the README or download `mycena-0.1.88-preview-android-debug.apk` below and open it on an Android 8+ phone (allow installing from this source), or run `adb install -r mycena-0.1.88-preview-android-debug.apk`.
This preview installs over 0.1.79 through 0.1.87 and keeps the data on the phone. Previews 0.1.78 and earlier still need an uninstall first.
The APK is signed with a preview test key, so sharing the app phone-to-phone is not available in this build.
Verify the download: `shasum -a 256 -c SHA256SUMS.txt`

### License

AGPL-3.0-or-later. If you modify Mycena or the relay and run it as a network service, offer the corresponding source to its users.

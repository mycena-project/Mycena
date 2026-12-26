**Technical preview for trying Mycena.** Not on Google Play yet, not security-audited, and not a replacement for emergency services.

### New in this preview

- **Fix: messages to offline contacts were lost.** Mail and chat to a contact who was not online were saved as sent but never queued for later delivery, because the app forgot the contact's capabilities the moment it disconnected. They now wait in the store-and-forward queue (up to 48 hours) and go out when the contact is reachable again.
- **Queued messages follow a contact's new network ID.** Each device takes a fresh network ID when it restarts. Waiting messages are now re-addressed when the contact announces its new ID, and are delivered right away if it is already connected.
- **Direct hand-over to the recipient.** A waiting message is always given to its recipient when the two devices meet, even if its copies for other carriers were already used up.
- **Chat over the internet uses the queue too.** Before, offline chat was queued only in mesh-only mode; over the internet it was handed to the relay, which cannot deliver it.
- **Less background wake-up.** Peer lookups on the internet relay run every 3 minutes after the first few minutes (was every 45 seconds, each with a new encrypted connection), and the internal timer wakes 7 times per second instead of 20.

### What you can try

- End-to-end encrypted chat and groups, no account and no phone number
- Automatic connection to other Mycena phones on the same Wi-Fi, also without internet
- Bluetooth links between Android phones (implemented, not yet hardware-verified)
- Crisis mode with help requests, resource map and volunteer tasks
- Optional internet relay (`mycena-relay.fly.dev`, currently the only one) to find peers across networks

Store-and-forward delivery and direct Wi-Fi links are experimental prototypes. What comes next is in the [roadmap](https://github.com/mycena-project/Mycena/blob/main/docs/ROADMAP.md); known limits are in [KNOWN_LIMITATIONS.md](https://github.com/mycena-project/Mycena/blob/main/docs/KNOWN_LIMITATIONS.md).

### Install

Scan the QR code in the README or download `mycena-0.1.89-preview-android-debug.apk` below and open it on an Android 8+ phone (allow installing from this source), or run `adb install -r mycena-0.1.89-preview-android-debug.apk`.
This preview installs over 0.1.79 through 0.1.88 and keeps the data on the phone. Previews 0.1.78 and earlier still need an uninstall first.
The APK is signed with a preview test key, so sharing the app phone-to-phone is not available in this build.
Verify the download: `shasum -a 256 -c SHA256SUMS.txt`

### License

AGPL-3.0-or-later. If you modify Mycena or the relay and run it as a network service, offer the corresponding source to its users.

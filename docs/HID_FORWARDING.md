# Remote receivers

Use a SlimeNRF receiver on a different computer or Android device from the one running tracking. The **host** solves the pose and owns tracker settings. The **relay** owns the USB connection. Forwarding starts off. Each device remembers the role you start until you select **Stop**.

## Pair two devices

1. On the host, open **Settings → Remote receivers**. Select **Receive**, give the host a recognizable name, and press **Start**. Allow incoming UDP on the displayed port, normally `21120`, from the relay.
2. Plug the receiver into the relay. On Android, allow USB access and local network access when prompted. In the same settings panel, select **Forward**. Use **Find hosts** on a shared LAN, or enter the host's address and port, such as `192.168.1.20:21120` or `[2001:db8::1]:21120`, and select **Connect**.
3. Compare all eight hexadecimal characters on the two screens. Choose **Codes match** on **both** devices within 60 seconds. Reject an unexpected request or a mismatch. A successful connection shows a remote badge on the host's receiver and its trackers appear on Home.
4. Press **Stop** on the relay to return USB ownership to the local app. Press **Stop** on the host to close the listener. Use **Forget** under **Trusted devices** to revoke a peer and close its current connection.

**Pair only with a host you trust.** A paired host can send receiver commands, including firmware updates. Discovery names and network addresses do not establish identity. If the saved fingerprint changes, verify the host independently before removing the old entry and pairing again.

| Tracking host on macOS | USB relay on Android |
| --- | --- |
| ![Receive selected, with the UDP port and Start button](images/hid-receive.png)<br><br>After pairing, look for **Remote** next to the relay name. The host shows network and radio loss separately.<br><br>![Connected BL702 receiver with network and radio measurements](images/hid-connected.png) | ![Forward selected, with the address field, Find hosts button, and screen option](images/hid-forward.png) |

### One-use link

Check the host's **Network address** before choosing **Copy pairing link**. When the host has multiple active interfaces (for example Ethernet, Wi-Fi, and a VPN adapter), select one of the listed **Available interfaces** to fill its address and port, or edit the field manually for a DNS name or mapped port. Transfer the entire `dhid://` link privately and paste it into **Host address or pairing link** on the relay. The link includes a secret. Avoid putting it in screenshots, logs, or issue reports. Successful use, a new link, cancellation, or stopping the listener invalidates it. Once paired, both devices remember the peer.

DNS-SD discovery uses `_dangofbt-hid._udp.local.` independently of OSCQuery. On a Linux host with several adapters, announcements use the interface selected by the IPv4 multicast route if it can join the group. Both IPv4 and IPv6 addresses on that link are eligible. The host checks for route changes every five seconds.

If **Find hosts** stays empty, check that the devices share a LAN and that multicast is allowed. To connect through another interface or a network that filters multicast, enter the host's reachable address and UDP port manually. Across networks, use a VPN address, direct IPv6, or an appropriate UDP mapping. The app does not provide a public rendezvous or relay service.

### Headless relay

The packaged `dangofbt-server` includes USB relay support. With the host already listening, run the following on the machine with the receiver.

```sh
dangofbt-server --forward-hid 192.168.1.20:21120 --relay-name "Desk USB"
```

Compare the displayed code with the host, type that code at the terminal, and approve on the host. Type `no` to reject. For unattended pairing add `--pairing-uri -` and supply one line on standard input from a private source. The address must match the link. A literal URI on the command line can appear in shell history and process listings.

For a source build, use `cargo build --release -p dangofbt-host --features hid,transport-hid-forward --bin dangofbt-server`. Add `--config-dir PATH` to the program invocation to isolate trust from the desktop app. A headless relay saves trust decisions without replacing the desktop startup role. Stop it with Ctrl+C or, on Unix, SIGTERM.

## What to expect

- The host negotiates SlimeNRF v2 or v3 and sends USB output through the relay. Supported hardware includes `1209:7690`–`7693` receivers (normalized to `7690` over `dangofbt-hid/1` for compatibility with older hosts), `4E76:D2xx`, and opt-in `1209:7692` direct trackers. Enable direct HID trackers on both ends. An input-only device can still stream data. A successful USB write only confirms delivery to USB. Firmware operations still need the device's own reply.
- A direct USB connection takes priority over the same remote receiver. Saved names, roles, and settings follow the hardware identity. A connection change can clear unsaved mounting or heading calibration, as with a local unplug. Avoid changing connections during a firmware update.
- **RTT** measures the round trip. **OWD** estimates one-way motion delay after clock synchronization. Asymmetric routes can bias it. **Network loss** estimates missing primary motion batches before repair. **Radio loss** averages the ESB loss reported by active or occluded trackers on this receiver. **Copy-1** includes the previous motion batch and **Copy-2** includes the batch two positions back. Each adds at most one copy to the next outgoing packet. **Motion redundancy** defaults to **Auto** and can be forced to **Off**, **Force Copy-1**, or **Force Copy-2** on the host for noisy Wi-Fi or testing.
- On Android, the tracking service uses the connected-device foreground service type. Allow **Unrestricted** background battery usage in **Remote receivers** so Doze and OEM power savers do not suspend sockets while the screen is off. **Keep screen on while forwarding** can further reduce Wi-Fi latency while the app is visible. Screen-off Wi-Fi latency and USB OTG power still depend on the device and OS power policy.

## Protocol and storage

The relay initiates QUIC with ALPN `dangofbt-hid/1` and mutual TLS 1.3. The app disables early data. Both ends bind confirmation to the TLS session and ordered certificate fingerprints. A link carries the host fingerprint and a 128-bit secret used for separate host and relay proofs. Manual pairing displays a locally computed short code on each end. A host accepts at most four simultaneous approval prompts. The trust store and address pins remain machine-local in `hid_forward.json`. Protect this file and `hid_forward_identity.der`, which contains the private key. A separate lock coordinates first creation. These files are outside wearable profiles and device exports.

Control uses stream 0. Each opened receiver gets its own bidirectional stream, a monotonically increasing generation, and a state epoch. Attach, state changes, unknown reports, control traffic, USB output, and acknowledgements stay reliable and ordered. The host can issue a write only after authorization. If the connection drops before the USB acknowledgement, its outcome is unknown and it is never replayed automatically.

Replaceable motion travels in QUIC datagrams of up to six reports per batch. A batch cannot cross a registration change. The host deduplicates 32 sequence numbers, holds future epochs up to 50 ms, and allows v3 gaps up to twice the observed jitter, capped at 15 ms. In-order motion bypasses this wait. The relay drops old motion under pressure. Each UDP payload is limited to 1200 bytes. See [the timing invariants](ARCHITECTURE.md#remote-receivers).

## Verification

Run the protocol, deterministic two-endpoint simulation, and isolated host tests without a receiver.

```sh
cargo test -p dangofbt-protocol hid_forward
cargo test -p dangofbt-transport-hid-forward
cargo test -p dangofbt-host --features hid,serial,transport-hid-forward --test hid_forward
```

To check discovery and two-sided approval on a LAN without a receiver, run the following test. It briefly advertises a host, resolves it, and completes a QUIC connection.

```sh
cargo test -p dangofbt-host --features transport-hid-forward --test hid_forward discover_and_pair_without_oscquery -- --ignored --nocapture
```

With the receiver free and a local network available, run all the ignored tests to also exercise the physical receiver, metadata requests, local handback, and the headless CLI. They use temporary configurations. Close any app that already owns the USB device first.

```sh
cargo test -p dangofbt-host --features hid,serial,transport-hid-forward --test hid_forward -- --ignored --test-threads=1 --nocapture
```

To route the physical test through a local UDP network emulator, set `DANGOFBT_TEST_HID_PROXY_PORT` to its loopback port. Forward to the next higher port on loopback and return replies to the original sender. The test reports packet rate, UDP payload bytes in both directions, estimated IPv4/UDP bandwidth, latency percentiles, and recovered batches. A VPN adds its own overhead.

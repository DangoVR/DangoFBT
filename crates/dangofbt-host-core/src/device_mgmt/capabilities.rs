//! Device controls exposed by a provider for the current connection.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use self::CapabilityAvailability::{
    Available, RequiresDesktopConsole, RequiresWiredUsb, Unsupported,
};
use super::{BootloaderDeviceKind, ProtocolFamily};

/// Whether an operation can run here, and what would make it available.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum CapabilityAvailability {
    Available,
    RequiresWiredUsb,
    RequiresDesktopConsole,
    BlockedByPolicy {
        reason: Box<str>,
    },
    #[default]
    Unsupported,
}

/// Interfaces accessible to this host, not just advertised by the USB device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelSupport {
    pub main_hid_out: bool,
    pub hid_console: bool,
    pub cdc_serial: bool,
    pub remote_forwarded: bool,
}

impl ChannelSupport {
    fn has_console(self) -> bool {
        self.hid_console || self.cdc_serial
    }
}

/// Preferred way to manage the receiver's pairing table.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum PairingCapability {
    #[default]
    None,
    FullBinary {
        max_slots: u8,
    },
    ConsoleOnly,
    ClearOnlyV3,
    PhysicalButtonOnly,
}

/// Inclusive RF channel range and whether online trackers can migrate together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ChannelCapability {
    #[default]
    None,
    LocalOnly {
        min: u8,
        max: u8,
    },
    CoordinatedAll {
        min: u8,
        max: u8,
    },
}

/// Commands the receiver can relay. Individual trackers may support fewer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteTrackerCommands {
    /// The tracker LED ping command.
    pub identify: bool,
    pub wom_sleep: bool,
    pub wom_timeout: bool,
    pub shutdown: bool,
    pub reboot: bool,
    pub unpair: bool,
    pub scan_imu: bool,
    pub fusion_reset: bool,
    pub cal_zro: bool,
    pub cal_accel: bool,
    pub cal_gyro_sens: bool,
    pub mag_toggle: bool,
    pub mag_cal: bool,
    pub mag_auto: bool,
    pub tcal_settings: bool,
    pub tcal_heat: bool,
    pub reset_scopes: bool,
    pub enter_dfu_uf2: bool,
    pub enter_dfu_ble: bool,
    #[serde(default)]
    pub test_mode: bool,
    #[serde(default)]
    pub tdma: bool,
    #[serde(default)]
    pub meow: bool,
}

/// Update paths for the receiver itself, independent of tracker OTA.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ReceiverUpdateSupport {
    SelfOta {
        app: bool,
        uf2_bootloader: bool,
    },
    WiredOnly {
        kind: BootloaderDeviceKind,
        reason: Option<Box<str>>,
    },
    #[default]
    None,
}

/// Maintenance operations on the receiver rather than its paired trackers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiverActions {
    pub reboot: bool,
    pub enter_dfu: bool,
    pub clear_all_pairings: bool,
    pub relay_diag: bool,
}

/// Receiver capabilities after interface discovery. Providers add event and firmware probe results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiverCapabilities {
    pub family: ProtocolFamily,
    pub channels: ChannelSupport,
    pub pairing: PairingCapability,
    pub channel: ChannelCapability,
    pub rssi_scan: CapabilityAvailability,
    pub auto_channel: CapabilityAvailability,
    pub tracker_events: bool,
    pub remote_tracker_commands: RemoteTrackerCommands,
    pub firmware_update: ReceiverUpdateSupport,
    pub actions: ReceiverActions,
    /// Protocol-namespaced capability metadata declared by the owning provider.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extensions: BTreeMap<Box<str>, serde_json::Value>,
}

impl ReceiverCapabilities {
    /// Starts with no controls for an external provider.
    #[must_use]
    pub fn external(source: impl Into<Box<str>>) -> Self {
        Self::read_only(ProtocolFamily::External(source.into()))
    }

    fn read_only(family: ProtocolFamily) -> Self {
        Self {
            family,
            channels: ChannelSupport::default(),
            pairing: PairingCapability::None,
            channel: ChannelCapability::None,
            rssi_scan: Unsupported,
            auto_channel: Unsupported,
            tracker_events: false,
            remote_tracker_commands: RemoteTrackerCommands::default(),
            firmware_update: ReceiverUpdateSupport::None,
            actions: ReceiverActions::default(),
            extensions: BTreeMap::new(),
        }
    }

    /// Uses the custom binary command set after a successful NOP probe.
    #[must_use]
    pub fn slime_nrf_custom(channels: ChannelSupport, max_slots: u8) -> Self {
        let mut receiver = Self::slime_nrf(ProtocolFamily::SlimeNrfCustom, channels);
        let console = if receiver.channels.has_console() {
            Available
        } else {
            RequiresDesktopConsole
        };
        receiver.rssi_scan = console.clone();
        receiver.auto_channel = console;
        if channels.main_hid_out {
            receiver.pairing = PairingCapability::FullBinary { max_slots };
            receiver.channel = ChannelCapability::CoordinatedAll { min: 0, max: 100 };
            receiver.actions = ReceiverActions {
                reboot: true,
                enter_dfu: true,
                clear_all_pairings: true,
                relay_diag: false,
            };
            receiver.remote_tracker_commands = RemoteTrackerCommands {
                identify: true,
                wom_sleep: true,
                wom_timeout: true,
                shutdown: true,
                reboot: true,
                // SlimeNRF OP_REMOVE only pops the last slot and ESB_PONG_FLAG_CLEAR only clears the tracker side.
                unpair: false,
                scan_imu: true,
                fusion_reset: true,
                cal_zro: true,
                cal_accel: true,
                cal_gyro_sens: true,
                mag_toggle: true,
                mag_cal: true,
                mag_auto: true,
                tcal_settings: true,
                tcal_heat: true,
                reset_scopes: true,
                enter_dfu_uf2: true,
                enter_dfu_ble: true,
                test_mode: true,
                tdma: true,
                meow: true,
            };
        }
        receiver
            .extensions
            .insert("slimenrf".into(), slimenrf_receiver_extension(&receiver));
        receiver
    }

    /// V3 can clear the table over HID even when pairing uses a console.
    #[must_use]
    pub fn slime_nrf_v3(channels: ChannelSupport) -> Self {
        let mut receiver = Self::slime_nrf(ProtocolFamily::SlimeNrfV3, channels);
        if channels.main_hid_out {
            receiver.actions.clear_all_pairings = true;
            if receiver.pairing == PairingCapability::PhysicalButtonOnly {
                receiver.pairing = PairingCapability::ClearOnlyV3;
            }
        }
        receiver
            .extensions
            .insert("slimenrf".into(), slimenrf_receiver_extension(&receiver));
        receiver
    }

    /// Older firmware pairs through a console or the receiver's physical button.
    #[must_use]
    pub fn slime_nrf_legacy(channels: ChannelSupport) -> Self {
        Self::slime_nrf(ProtocolFamily::SlimeNrfLegacy, channels)
    }

    fn slime_nrf(family: ProtocolFamily, mut channels: ChannelSupport) -> Self {
        if channels.remote_forwarded {
            channels.hid_console = false;
            channels.cdc_serial = false;
        }
        let mut receiver = Self::read_only(family);
        receiver.channels = channels;
        receiver.pairing = if channels.has_console() {
            PairingCapability::ConsoleOnly
        } else {
            PairingCapability::PhysicalButtonOnly
        };
        receiver
            .extensions
            .insert("slimenrf".into(), slimenrf_receiver_extension(&receiver));
        receiver
    }
}

fn slimenrf_receiver_extension(caps: &ReceiverCapabilities) -> serde_json::Value {
    let set_all_test_mode = matches!(caps.pairing, PairingCapability::FullBinary { .. })
        && caps.remote_tracker_commands.test_mode;
    let mut commands = vec!["capabilities"];
    if set_all_test_mode {
        commands.push("setAllTestMode");
    }
    serde_json::json!({
        "family": caps.family,
        "commands": commands,
        "setAllTestMode": set_all_test_mode,
        "relayDiagnostics": caps.actions.relay_diag,
    })
}

/// Current path to a tracker. Slot and port names are routing hints, not stable IDs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum TrackerLinkKind {
    WirelessViaReceiver { receiver_serial: Box<str>, slot: u8 },
    DirectUsb { port_id: Box<str> },
    WifiUdp { host: Box<str> },
    External,
}

/// Tracker power controls, including wake-on-motion sleep and its timeout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerPower {
    pub wom_sleep: bool,
    pub wom_timeout: bool,
    pub shutdown: bool,
    pub reboot: bool,
}

/// Sensor operations and their connection requirements.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerCalibrations {
    pub zro: CapabilityAvailability,
    pub accel_18pose: CapabilityAvailability,
    pub gyro_sens_auto: CapabilityAvailability,
    pub gyro_sens_manual: CapabilityAvailability,
    pub mag_cal: CapabilityAvailability,
    pub mag_toggle: CapabilityAvailability,
    pub mag_online: CapabilityAvailability,
    pub tcal_settings: CapabilityAvailability,
    pub tcal_heat: CapabilityAvailability,
    pub tcal_dump_chart: CapabilityAvailability,
}

/// Reset scopes the tracker accepts independently.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerResets {
    pub zro: bool,
    pub acc: bool,
    pub bat: bool,
    pub mag: bool,
    pub tcal: bool,
    pub fusion: bool,
    pub factory_reset: bool,
}

/// Firmware methods for one tracker. Providers enable ESB targets from fresh firmware info.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerUpdateSupport {
    pub esb_app: bool,
    pub esb_bootloader: bool,
    pub uf2: CapabilityAvailability,
    pub esp_arduino_ota: CapabilityAvailability,
    pub esp_serial: CapabilityAvailability,
}

/// Commands that put the tracker into an update mode without flashing it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DfuSupport {
    pub uf2: bool,
    pub ble: bool,
}

/// Diagnostic and radio-scheduling debug commands supported on this tracker link.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerDebugSupport {
    pub test_mode: bool,
    pub tdma: bool,
    pub meow: bool,
}

/// Controls for a specific tracker on its current link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerCapabilities {
    pub family: ProtocolFamily,
    pub link: TrackerLinkKind,
    pub identify: bool,
    pub power: TrackerPower,
    pub scan_imu: bool,
    pub unpair: bool,
    pub forget: bool,
    pub calibrations: TrackerCalibrations,
    pub resets: TrackerResets,
    pub firmware_update: TrackerUpdateSupport,
    pub enter_dfu: DfuSupport,
    #[serde(default)]
    pub debug: TrackerDebugSupport,
    pub wifi_provisioning: bool,
    /// Protocol-namespaced capability metadata declared by the owning provider.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extensions: BTreeMap<Box<str>, serde_json::Value>,
}

impl TrackerCapabilities {
    /// Read-only source such as a driver, OSC sender or VMC stream.
    #[must_use]
    pub fn external(source: impl Into<Box<str>>) -> Self {
        Self::read_only(
            ProtocolFamily::External(source.into()),
            TrackerLinkKind::External,
        )
    }

    fn read_only(family: ProtocolFamily, link: TrackerLinkKind) -> Self {
        Self {
            family,
            link,
            identify: false,
            power: TrackerPower::default(),
            scan_imu: false,
            unpair: false,
            forget: false,
            calibrations: TrackerCalibrations::default(),
            resets: TrackerResets::default(),
            firmware_update: TrackerUpdateSupport::default(),
            enter_dfu: DfuSupport::default(),
            debug: TrackerDebugSupport::default(),
            wifi_provisioning: false,
            extensions: BTreeMap::new(),
        }
    }

    /// ESP handshake capabilities. The OTA provider applies battery policy before upload.
    #[must_use]
    pub fn esp_wifi(host: impl Into<Box<str>>, has_mag: bool) -> Self {
        let link = TrackerLinkKind::WifiUdp { host: host.into() };
        let mut tracker = Self::read_only(ProtocolFamily::EspWifi, link);
        tracker.wifi_provisioning = true;
        tracker.forget = true;
        if has_mag {
            tracker.calibrations.mag_toggle = Available;
        }
        tracker.firmware_update.esp_arduino_ota = Available;
        tracker.firmware_update.esp_serial = RequiresWiredUsb;
        tracker
    }

    /// A direct tracker with an associated CDC port. Its HID interface is input-only.
    #[must_use]
    pub fn slime_nrf_usb_direct(port_id: impl Into<Box<str>>, has_mag: bool) -> Self {
        let link = TrackerLinkKind::DirectUsb {
            port_id: port_id.into(),
        };
        let mut tracker = Self::read_only(ProtocolFamily::SlimeNrfUsbDirect, link);
        tracker.calibrations = TrackerCalibrations {
            zro: Available,
            accel_18pose: Available,
            gyro_sens_auto: Available,
            gyro_sens_manual: Available,
            mag_cal: if has_mag { Available } else { Unsupported },
            mag_toggle: if has_mag { Available } else { Unsupported },
            mag_online: if has_mag { Available } else { Unsupported },
            tcal_settings: Available,
            tcal_heat: Available,
            tcal_dump_chart: Available,
        };
        tracker.firmware_update.uf2 = Available;
        tracker.enter_dfu.uf2 = true;
        tracker.debug = TrackerDebugSupport {
            test_mode: true,
            tdma: true,
            meow: true,
        };
        tracker
            .extensions
            .insert("slimenrf".into(), slimenrf_tracker_extension(&tracker));
        tracker
    }

    /// A direct USB tracker whose HID interface is input-only with no associated CDC console.
    #[must_use]
    pub fn slime_nrf_usb_hid_only(port_id: impl Into<Box<str>>, has_mag: bool) -> Self {
        let link = TrackerLinkKind::DirectUsb {
            port_id: port_id.into(),
        };
        let mut tracker = Self::read_only(ProtocolFamily::SlimeNrfUsbDirect, link);
        let mag = if has_mag {
            RequiresDesktopConsole
        } else {
            Unsupported
        };
        tracker.calibrations = TrackerCalibrations {
            zro: RequiresDesktopConsole,
            accel_18pose: RequiresDesktopConsole,
            gyro_sens_auto: RequiresDesktopConsole,
            gyro_sens_manual: RequiresDesktopConsole,
            mag_cal: mag.clone(),
            mag_toggle: mag.clone(),
            mag_online: mag,
            tcal_settings: RequiresDesktopConsole,
            tcal_heat: RequiresDesktopConsole,
            tcal_dump_chart: RequiresDesktopConsole,
        };
        tracker.firmware_update.uf2 = Available;
        tracker
    }

    /// Intersects the receiver's relay commands with the tracker's sensor report.
    #[must_use]
    pub fn wireless(
        receiver: &ReceiverCapabilities,
        receiver_serial: impl Into<Box<str>>,
        slot: u8,
        has_mag: bool,
    ) -> Self {
        let link = TrackerLinkKind::WirelessViaReceiver {
            receiver_serial: receiver_serial.into(),
            slot,
        };
        let mut tracker = Self::read_only(receiver.family.clone(), link);
        if !matches!(
            receiver.family,
            ProtocolFamily::SlimeNrfCustom
                | ProtocolFamily::SlimeNrfV3
                | ProtocolFamily::SlimeNrfLegacy
        ) {
            return tracker;
        }
        let commands = receiver.remote_tracker_commands;
        tracker.identify = commands.identify;
        tracker.power = TrackerPower {
            wom_sleep: commands.wom_sleep,
            wom_timeout: commands.wom_timeout,
            shutdown: commands.shutdown,
            reboot: commands.reboot,
        };
        tracker.scan_imu = commands.scan_imu;
        tracker.unpair = commands.unpair;
        let via_usb = |wireless| {
            if wireless {
                Available
            } else {
                RequiresWiredUsb
            }
        };
        let magnetic = |wireless| {
            if has_mag {
                via_usb(wireless)
            } else {
                Unsupported
            }
        };
        tracker.calibrations = TrackerCalibrations {
            zro: via_usb(commands.cal_zro),
            accel_18pose: via_usb(commands.cal_accel),
            gyro_sens_auto: via_usb(commands.cal_gyro_sens),
            gyro_sens_manual: via_usb(commands.cal_gyro_sens),
            mag_cal: magnetic(commands.mag_cal),
            mag_toggle: magnetic(commands.mag_toggle),
            mag_online: magnetic(commands.mag_auto),
            tcal_settings: via_usb(commands.tcal_settings),
            tcal_heat: via_usb(commands.tcal_heat),
            tcal_dump_chart: RequiresWiredUsb,
        };
        tracker.resets = TrackerResets {
            zro: commands.reset_scopes,
            acc: commands.reset_scopes,
            bat: commands.reset_scopes,
            mag: commands.reset_scopes && has_mag,
            tcal: commands.reset_scopes,
            fusion: commands.fusion_reset,
            factory_reset: false,
        };
        tracker.enter_dfu = DfuSupport {
            uf2: commands.enter_dfu_uf2,
            ble: commands.enter_dfu_ble,
        };
        tracker.debug = TrackerDebugSupport {
            test_mode: commands.test_mode,
            tdma: commands.tdma,
            meow: commands.meow,
        };
        tracker.firmware_update.uf2 = RequiresWiredUsb;
        tracker
            .extensions
            .insert("slimenrf".into(), slimenrf_tracker_extension(&tracker));
        tracker
    }
}

fn slimenrf_tracker_extension(caps: &TrackerCapabilities) -> serde_json::Value {
    let set_tcal = caps.calibrations.tcal_settings == Available;
    let set_test_mode_tps =
        caps.debug.test_mode && !matches!(caps.link, TrackerLinkKind::DirectUsb { .. });
    let mut commands = vec!["capabilities"];
    if caps.debug.meow {
        commands.push("meow");
    }
    if caps.debug.tdma {
        commands.push("setTdma");
    }
    if caps.debug.test_mode {
        commands.push("setTestMode");
    }
    if set_tcal {
        commands.push("setTcal");
    }
    serde_json::json!({
        "family": caps.family,
        "commands": commands,
        "meow": caps.debug.meow,
        "setTdma": caps.debug.tdma,
        "setTestMode": caps.debug.test_mode,
        "setTestModeTps": set_test_mode_tps,
        "setTcal": set_tcal,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{from_value, json, to_value};

    use super::{
        Available, CapabilityAvailability, ChannelCapability, ChannelSupport, DfuSupport,
        PairingCapability, ReceiverActions, ReceiverCapabilities, ReceiverUpdateSupport,
        RemoteTrackerCommands, RequiresDesktopConsole, RequiresWiredUsb, TrackerCalibrations,
        TrackerCapabilities, TrackerDebugSupport, TrackerLinkKind, TrackerPower, TrackerResets,
        TrackerUpdateSupport, Unsupported,
    };

    const MAIN: ChannelSupport = ChannelSupport {
        main_hid_out: true,
        hid_console: false,
        cdc_serial: false,
        remote_forwarded: false,
    };

    #[test]
    fn external_sources_offer_no_controls_or_update_candidates() {
        let receiver = ReceiverCapabilities::external("driver");
        assert_eq!(receiver.pairing, PairingCapability::None);
        assert_eq!(receiver.channel, ChannelCapability::None);
        assert_eq!(receiver.rssi_scan, Unsupported);
        assert_eq!(receiver.actions, ReceiverActions::default());
        assert_eq!(receiver.firmware_update, ReceiverUpdateSupport::None);
        let tracker = TrackerCapabilities::external("osc");
        assert_eq!(tracker.link, TrackerLinkKind::External);
        assert!(!tracker.identify && !tracker.scan_imu && !tracker.wifi_provisioning);
        assert!(!tracker.unpair && !tracker.forget);
        assert_eq!(tracker.power, TrackerPower::default());
        assert_eq!(tracker.resets, TrackerResets::default());
        assert_eq!(tracker.calibrations, TrackerCalibrations::default());
        assert_eq!(tracker.enter_dfu, DfuSupport::default());
        assert_eq!(tracker.debug, TrackerDebugSupport::default());
        assert_eq!(tracker.firmware_update, TrackerUpdateSupport::default());
    }

    #[test]
    fn wifi_uses_forget_and_esp_updates_without_radio_commands() {
        let tracker = TrackerCapabilities::esp_wifi("192.0.2.1", false);
        assert!(tracker.forget && tracker.wifi_provisioning);
        assert!(!tracker.unpair && !tracker.identify && !tracker.scan_imu);
        assert_eq!(tracker.calibrations, TrackerCalibrations::default());
        assert_eq!(tracker.firmware_update.esp_arduino_ota, Available);
        assert_eq!(tracker.firmware_update.esp_serial, RequiresWiredUsb);
        assert_eq!(tracker.firmware_update.uf2, Unsupported);
        assert_eq!(tracker.debug, TrackerDebugSupport::default());
        assert!(!tracker.firmware_update.esb_app);
        let magnetic = TrackerCapabilities::esp_wifi("192.0.2.1", true);
        assert_eq!(magnetic.calibrations.mag_toggle, Available);
        assert_eq!(magnetic.calibrations.mag_cal, Unsupported);
    }

    #[test]
    fn forwarded_main_hid_keeps_radio_controls_but_not_local_consoles() {
        let receiver = ReceiverCapabilities::slime_nrf_custom(
            ChannelSupport {
                remote_forwarded: true,
                hid_console: true,
                cdc_serial: true,
                ..MAIN
            },
            12,
        );
        assert!(!receiver.channels.hid_console && !receiver.channels.cdc_serial);
        assert_eq!(receiver.rssi_scan, RequiresDesktopConsole);
        assert_eq!(receiver.auto_channel, RequiresDesktopConsole);
        assert_eq!(
            receiver.pairing,
            PairingCapability::FullBinary { max_slots: 12 }
        );
        assert_eq!(
            receiver.channel,
            ChannelCapability::CoordinatedAll { min: 0, max: 100 }
        );
        assert!(receiver.actions.clear_all_pairings);
        assert!(!receiver.tracker_events);
        assert!(!receiver.remote_tracker_commands.unpair);
        assert!(
            receiver.remote_tracker_commands.test_mode
                && receiver.remote_tracker_commands.tdma
                && receiver.remote_tracker_commands.meow
        );
        assert_eq!(receiver.firmware_update, ReceiverUpdateSupport::None);

        let tracker = TrackerCapabilities::wireless(&receiver, "rx", 2, false);
        assert!(tracker.identify && !tracker.unpair && tracker.scan_imu);
        assert!(tracker.power.wom_sleep && tracker.power.wom_timeout && tracker.power.shutdown);
        assert_eq!(
            tracker.debug,
            TrackerDebugSupport {
                test_mode: true,
                tdma: true,
                meow: true,
            }
        );
        assert_eq!(tracker.calibrations.zro, Available);
        assert_eq!(tracker.calibrations.accel_18pose, Available);
        assert_eq!(tracker.calibrations.gyro_sens_manual, Available);
        assert_eq!(tracker.calibrations.tcal_dump_chart, RequiresWiredUsb);
        assert_eq!(tracker.calibrations.mag_toggle, Unsupported);
        assert!(!tracker.resets.mag && !tracker.resets.factory_reset);
        assert!(!tracker.firmware_update.esb_bootloader);
        assert!(tracker.enter_dfu.uf2);
    }

    #[test]
    fn desktop_consoles_enable_scan_but_do_not_replace_hid_commands() {
        for channels in [
            ChannelSupport {
                hid_console: true,
                ..MAIN
            },
            ChannelSupport {
                cdc_serial: true,
                ..MAIN
            },
        ] {
            let mut receiver = ReceiverCapabilities::slime_nrf_custom(channels, 8);
            assert_eq!(receiver.rssi_scan, Available);
            assert_eq!(receiver.auto_channel, Available);
            receiver.remote_tracker_commands.cal_accel = false;
            let tracker = TrackerCapabilities::wireless(&receiver, "rx", 0, true);
            assert_eq!(tracker.calibrations.accel_18pose, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.mag_online, Available);
            assert!(tracker.resets.mag);

            let console_only = ReceiverCapabilities::slime_nrf_custom(
                ChannelSupport {
                    main_hid_out: false,
                    ..channels
                },
                8,
            );
            assert_eq!(console_only.pairing, PairingCapability::ConsoleOnly);
            assert_eq!(console_only.channel, ChannelCapability::None);
            assert_eq!(
                console_only.remote_tracker_commands,
                RemoteTrackerCommands::default()
            );
        }
        let main_only = ReceiverCapabilities::slime_nrf_custom(MAIN, 8);
        assert_eq!(main_only.rssi_scan, RequiresDesktopConsole);
        assert_eq!(main_only.auto_channel, RequiresDesktopConsole);
    }

    #[test]
    fn v3_clear_and_legacy_pairing_do_not_imply_wireless_maintenance() {
        let cdc = ChannelSupport {
            cdc_serial: true,
            ..MAIN
        };
        let hid_console = ChannelSupport {
            hid_console: true,
            ..MAIN
        };
        let v3 = ReceiverCapabilities::slime_nrf_v3(MAIN);
        assert_eq!(v3.pairing, PairingCapability::ClearOnlyV3);
        let v3_console = ReceiverCapabilities::slime_nrf_v3(cdc);
        assert_eq!(v3_console.pairing, PairingCapability::ConsoleOnly);
        assert!(v3_console.actions.clear_all_pairings);
        let passive = ReceiverCapabilities::slime_nrf_legacy(ChannelSupport::default());
        assert_eq!(passive.pairing, PairingCapability::PhysicalButtonOnly);
        let forwarded_legacy = ReceiverCapabilities::slime_nrf_legacy(ChannelSupport {
            remote_forwarded: true,
            hid_console: true,
            cdc_serial: true,
            ..MAIN
        });
        assert_eq!(
            forwarded_legacy.pairing,
            PairingCapability::PhysicalButtonOnly
        );
        for receiver in [v3, v3_console, passive, forwarded_legacy] {
            assert_eq!(
                receiver.remote_tracker_commands,
                RemoteTrackerCommands::default()
            );
            assert_eq!(receiver.rssi_scan, Unsupported);
            let tracker = TrackerCapabilities::wireless(&receiver, "rx", 3, false);
            assert!(!tracker.identify && !tracker.unpair);
            assert_eq!(tracker.debug, TrackerDebugSupport::default());
            assert_eq!(tracker.calibrations.zro, RequiresWiredUsb);
            assert_eq!(tracker.firmware_update.uf2, RequiresWiredUsb);
            assert!(!tracker.firmware_update.esb_app && !tracker.firmware_update.esb_bootloader);
        }

        for channels in [cdc, hid_console] {
            let legacy = ReceiverCapabilities::slime_nrf_legacy(channels);
            assert_eq!(legacy.pairing, PairingCapability::ConsoleOnly);
            assert_eq!(legacy.channel, ChannelCapability::None);
            assert_eq!(legacy.rssi_scan, Unsupported);
            assert_eq!(legacy.auto_channel, Unsupported);
            assert!(!legacy.tracker_events);
            assert_eq!(legacy.actions, ReceiverActions::default());
            assert_eq!(
                legacy.remote_tracker_commands,
                RemoteTrackerCommands::default()
            );
            let tracker = TrackerCapabilities::wireless(&legacy, "rx", 3, true);
            assert!(!tracker.identify && !tracker.scan_imu && !tracker.unpair);
            assert_eq!(tracker.power, TrackerPower::default());
            assert_eq!(tracker.calibrations.zro, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.accel_18pose, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.gyro_sens_auto, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.gyro_sens_manual, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.mag_cal, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.mag_toggle, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.mag_online, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.tcal_settings, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.tcal_heat, RequiresWiredUsb);
            assert_eq!(tracker.calibrations.tcal_dump_chart, RequiresWiredUsb);
            assert_eq!(tracker.resets, TrackerResets::default());
            assert_eq!(tracker.enter_dfu, DfuSupport::default());
            assert_eq!(tracker.debug, TrackerDebugSupport::default());
            assert_eq!(tracker.firmware_update.uf2, RequiresWiredUsb);
            assert!(!tracker.firmware_update.esb_app && !tracker.firmware_update.esb_bootloader);
        }
    }

    #[test]
    fn direct_cdc_supports_calibration_and_uf2_without_radio_controls() {
        let tracker = TrackerCapabilities::slime_nrf_usb_direct("COM4", false);
        assert_eq!(tracker.calibrations.zro, Available);
        assert_eq!(tracker.calibrations.accel_18pose, Available);
        assert_eq!(tracker.calibrations.gyro_sens_auto, Available);
        assert_eq!(tracker.calibrations.tcal_dump_chart, Available);
        assert_eq!(tracker.calibrations.mag_cal, Unsupported);
        assert_eq!(tracker.firmware_update.uf2, Available);
        assert!(tracker.enter_dfu.uf2);
        assert_eq!(
            tracker.debug,
            TrackerDebugSupport {
                test_mode: true,
                tdma: true,
                meow: true,
            }
        );
        assert!(!tracker.unpair && !tracker.firmware_update.esb_app);
        assert_eq!(tracker.power, TrackerPower::default());
    }

    #[test]
    fn snapshot_json_uses_camel_case_for_commands_links_and_probe_results() {
        let mut receiver = ReceiverCapabilities::slime_nrf_custom(MAIN, 8);
        receiver.firmware_update = ReceiverUpdateSupport::SelfOta {
            app: true,
            uf2_bootloader: false,
        };
        let value = to_value(&receiver).unwrap();
        assert_eq!(value["pairing"], json!({"fullBinary": {"maxSlots": 8}}));
        assert_eq!(value["channels"]["mainHidOut"], true);
        assert_eq!(value["remoteTrackerCommands"]["unpair"], false);
        assert_eq!(value["remoteTrackerCommands"]["enterDfuUf2"], true);
        assert_eq!(value["remoteTrackerCommands"]["testMode"], true);
        assert_eq!(value["remoteTrackerCommands"]["tdma"], true);
        assert_eq!(value["remoteTrackerCommands"]["meow"], true);
        assert_eq!(value["firmwareUpdate"]["selfOta"]["uf2Bootloader"], false);
        assert_eq!(from_value::<ReceiverCapabilities>(value).unwrap(), receiver);

        let mut tracker = TrackerCapabilities::wireless(&receiver, "rx", 4, false);
        tracker.calibrations.tcal_heat = CapabilityAvailability::BlockedByPolicy {
            reason: "external power required".into(),
        };
        let value = to_value(&tracker).unwrap();
        assert_eq!(
            value["link"],
            json!({"wirelessViaReceiver": {"receiverSerial": "rx", "slot": 4}})
        );
        assert_eq!(value["unpair"], false);
        assert_eq!(
            value["debug"],
            json!({"testMode": true, "tdma": true, "meow": true})
        );
        assert_eq!(value["calibrations"]["accel18pose"], "available");
        assert_eq!(value["calibrations"]["tcalDumpChart"], "requiresWiredUsb");
        assert_eq!(
            value["calibrations"]["tcalHeat"],
            json!({"blockedByPolicy": {"reason": "external power required"}})
        );
        assert_eq!(from_value::<TrackerCapabilities>(value).unwrap(), tracker);
    }

    #[test]
    fn slimenrf_capabilities_populate_extensions_and_non_slimenrf_omit_them() {
        let external_rx = ReceiverCapabilities::external("driver");
        assert!(external_rx.extensions.is_empty());
        assert!(to_value(&external_rx).unwrap().get("extensions").is_none());

        let external_tr = TrackerCapabilities::external("osc");
        assert!(external_tr.extensions.is_empty());
        assert!(to_value(&external_tr).unwrap().get("extensions").is_none());

        let wifi_tr = TrackerCapabilities::esp_wifi("192.0.2.1", true);
        assert!(wifi_tr.extensions.is_empty());
        assert!(to_value(&wifi_tr).unwrap().get("extensions").is_none());

        let custom_rx = ReceiverCapabilities::slime_nrf_custom(MAIN, 16);
        assert_eq!(
            custom_rx.extensions.get("slimenrf"),
            Some(&json!({
                "family": "slimeNrfCustom",
                "commands": ["capabilities", "setAllTestMode"],
                "setAllTestMode": true,
                "relayDiagnostics": false,
            }))
        );

        let console_only_rx = ReceiverCapabilities::slime_nrf_custom(
            ChannelSupport {
                hid_console: true,
                ..Default::default()
            },
            16,
        );
        assert_eq!(
            console_only_rx.extensions.get("slimenrf"),
            Some(&json!({
                "family": "slimeNrfCustom",
                "commands": ["capabilities"],
                "setAllTestMode": false,
                "relayDiagnostics": false,
            }))
        );

        let v3_rx = ReceiverCapabilities::slime_nrf_v3(MAIN);
        assert_eq!(
            v3_rx.extensions.get("slimenrf"),
            Some(&json!({
                "family": "slimeNrfV3",
                "commands": ["capabilities"],
                "setAllTestMode": false,
                "relayDiagnostics": false,
            }))
        );

        let legacy_rx = ReceiverCapabilities::slime_nrf_legacy(MAIN);
        assert_eq!(
            legacy_rx.extensions.get("slimenrf"),
            Some(&json!({
                "family": "slimeNrfLegacy",
                "commands": ["capabilities"],
                "setAllTestMode": false,
                "relayDiagnostics": false,
            }))
        );

        let wireless_custom = TrackerCapabilities::wireless(&custom_rx, "rx", 1, true);
        assert_eq!(
            wireless_custom.extensions.get("slimenrf"),
            Some(&json!({
                "family": "slimeNrfCustom",
                "commands": ["capabilities", "meow", "setTdma", "setTestMode", "setTcal"],
                "meow": true,
                "setTdma": true,
                "setTestMode": true,
                "setTestModeTps": true,
                "setTcal": true,
            }))
        );

        let wireless_legacy = TrackerCapabilities::wireless(&legacy_rx, "rx", 1, true);
        assert_eq!(
            wireless_legacy.extensions.get("slimenrf"),
            Some(&json!({
                "family": "slimeNrfLegacy",
                "commands": ["capabilities"],
                "meow": false,
                "setTdma": false,
                "setTestMode": false,
                "setTestModeTps": false,
                "setTcal": false,
            }))
        );

        let direct_usb = TrackerCapabilities::slime_nrf_usb_direct("COM4", false);
        assert_eq!(
            direct_usb.extensions.get("slimenrf"),
            Some(&json!({
                "family": "slimeNrfUsbDirect",
                "commands": ["capabilities", "meow", "setTdma", "setTestMode", "setTcal"],
                "meow": true,
                "setTdma": true,
                "setTestMode": true,
                "setTestModeTps": false,
                "setTcal": true,
            }))
        );

        let hid_only = TrackerCapabilities::slime_nrf_usb_hid_only("usb-1", true);
        assert!(hid_only.extensions.is_empty());
        assert!(to_value(&hid_only).unwrap().get("extensions").is_none());
        assert_eq!(hid_only.debug, TrackerDebugSupport::default());
        assert!(!hid_only.enter_dfu.uf2);
        assert_eq!(hid_only.firmware_update.uf2, Available);
        assert_eq!(hid_only.calibrations.zro, RequiresDesktopConsole);
        assert_eq!(hid_only.calibrations.mag_cal, RequiresDesktopConsole);
        let hid_only_no_mag = TrackerCapabilities::slime_nrf_usb_hid_only("usb-1", false);
        assert!(hid_only_no_mag.extensions.is_empty());
        assert_eq!(hid_only_no_mag.calibrations.mag_cal, Unsupported);

        // Older snapshots lacking the `extensions` key still deserialize cleanly.
        let mut legacy_wire = to_value(&custom_rx).unwrap();
        legacy_wire.as_object_mut().unwrap().remove("extensions");
        let parsed: ReceiverCapabilities = from_value(legacy_wire).unwrap();
        assert!(parsed.extensions.is_empty());
    }
}

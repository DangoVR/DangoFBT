//! Android runtime services: foreground service, wake/multicast locks, app data path,
//! and USB Host (OTG) SlimeNRF HID receiver bridge.

#![cfg(target_os = "android")]

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Once};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use dangofbt_host::hid_receiver::{
    HidDeviceTransport, HidReceiverError, HidReceiverExit, HidReceiverLoop,
};
use dangofbt_host::{EngineHandle, RunningServer};
use dangofbt_protocol::hid::HID_REPORT_SIZE;
use nsh_platform_android::jni::{
    JNIEnv, NativeMethod,
    objects::{GlobalRef, JByteArray, JClass, JObject, JObjectArray, JString, JValue},
};

const SERVICE_CLASS: &str = "dev.dangovr.dangofbt.android.TrackingForegroundService";
const USB_BRIDGE_CLASS: &str = "dev.dangovr.dangofbt.android.UsbOtgBridge";
const USB_SCAN_INTERVAL: Duration = Duration::from_secs(1);

/// Returns a local reference to the Android application `Context` registered by NSH in `ndk-context`.
pub(crate) fn app_context<'local>(
    env: &mut JNIEnv<'local>,
) -> nsh_platform_android::jni::errors::Result<JObject<'local>> {
    let raw = ndk_context::android_context().context();
    if raw.is_null() {
        return Err(nsh_platform_android::jni::errors::Error::NullPtr(
            "ndk-context Android application Context is null",
        ));
    }
    // SAFETY: NSH registers a process-lived global `android.content.Context` reference via `ndk-context`.
    let borrowed = unsafe { JObject::from_raw(raw.cast()) };
    env.new_local_ref(&borrowed)
}

/// Loads an app-bundled Java class through `Context.getClassLoader().loadClass(...)`,
/// which succeeds from both the Android UI thread and Rust-spawned worker threads.
pub(crate) fn load_app_class<'local>(
    env: &mut JNIEnv<'local>,
    context: &JObject<'_>,
    binary_name: &str,
) -> nsh_platform_android::jni::errors::Result<JClass<'local>> {
    let loader = env
        .call_method(context, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
        .l()?;
    let class_name = env.new_string(binary_name)?;
    let loaded = env
        .call_method(
            &loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[JValue::Object(&class_name)],
        )?
        .l()?;
    Ok(JClass::from(loaded))
}

/// Returns Android's app-private files directory (`Context.getFilesDir()`) as a fallback
/// when `nsh_core::data_dir()` is not yet populated.
pub(crate) fn files_dir() -> Option<PathBuf> {
    nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let dir = env
            .call_method(&context, "getFilesDir", "()Ljava/io/File;", &[])?
            .l()?;
        if dir.is_null() {
            return Ok(None);
        }
        let abs = env
            .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        if abs.is_null() {
            return Ok(None);
        }
        let text = String::from(env.get_string(&JString::from(abs))?);
        Ok((!text.is_empty()).then(|| PathBuf::from(text)))
    })
    .ok()
    .flatten()
}

/// Returns the Android system/app UI BCP-47 locale tag (e.g. `zh-Hans-CN`, `zh-CN`, `en-US`).
pub(crate) fn system_locale_tag() -> Option<String> {
    nsh_platform_android::with_env(|env| {
        if let Ok(context) = app_context(env) {
            if let Ok(res) = env
                .call_method(
                    &context,
                    "getResources",
                    "()Landroid/content/res/Resources;",
                    &[],
                )
                .and_then(|v| v.l())
                && !res.is_null()
                && let Ok(cfg) = env
                    .call_method(
                        &res,
                        "getConfiguration",
                        "()Landroid/content/res/Configuration;",
                        &[],
                    )
                    .and_then(|v| v.l())
                && !cfg.is_null()
                && let Ok(list) = env
                    .call_method(&cfg, "getLocales", "()Landroid/os/LocaleList;", &[])
                    .and_then(|v| v.l())
                && !list.is_null()
                && let Ok(first) = env
                    .call_method(&list, "get", "(I)Ljava/util/Locale;", &[JValue::Int(0)])
                    .and_then(|v| v.l())
                && !first.is_null()
                && let Ok(tag_obj) = env
                    .call_method(&first, "toLanguageTag", "()Ljava/lang/String;", &[])
                    .and_then(|v| v.l())
                && !tag_obj.is_null()
            {
                let tag = String::from(env.get_string(&JString::from(tag_obj))?);
                if !tag.trim().is_empty() {
                    return Ok(Some(tag));
                }
            }
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
        }
        let default_locale = env
            .call_static_method(
                "java/util/Locale",
                "getDefault",
                "()Ljava/util/Locale;",
                &[],
            )?
            .l()?;
        if default_locale.is_null() {
            return Ok(None);
        }
        let tag_obj = env
            .call_method(
                &default_locale,
                "toLanguageTag",
                "()Ljava/lang/String;",
                &[],
            )?
            .l()?;
        if tag_obj.is_null() {
            return Ok(None);
        }
        let tag = String::from(env.get_string(&JString::from(tag_obj))?);
        Ok((!tag.trim().is_empty()).then_some(tag))
    })
    .ok()
    .flatten()
}

struct AndroidPlatformGuard {
    usb_otg: Option<AndroidUsbOtgSupervisor>,
}

impl dangofbt_native_core::hooks::MobilePlatformGuard for AndroidPlatformGuard {
    fn shutdown(self: Box<Self>) {
        if let Some(usb_otg) = self.usb_otg {
            usb_otg.stop();
        }
        stop_foreground_service();
    }
}

struct AndroidMobileHooks;

impl dangofbt_native_core::hooks::MobilePlatformHooks for AndroidMobileHooks {
    fn config_dir_override(&self) -> Option<PathBuf> {
        files_dir().map(|dir| dir.join("dangofbt"))
    }

    fn system_locale_tag(&self) -> Option<String> {
        system_locale_tag()
    }

    fn on_server_started(
        &self,
        server: &RunningServer,
        disable_hid: bool,
    ) -> Option<Box<dyn dangofbt_native_core::hooks::MobilePlatformGuard>> {
        start_foreground_service();
        let usb_otg = (!disable_hid).then(|| AndroidUsbOtgSupervisor::start(server));
        Some(Box::new(AndroidPlatformGuard { usb_otg }))
    }

    fn local_network_granted(&self) -> bool {
        local_network_granted()
    }

    fn battery_optimization_ignored(&self) -> bool {
        battery_optimization_ignored()
    }

    fn foreground_service_running(&self) -> bool {
        foreground_service_running()
    }

    fn request_battery_optimization_on_main_thread(&self) -> Result<(), String> {
        request_battery_optimization_on_main_thread()
    }

    fn forwarding_window_on_main_thread(&self, keep_awake: Option<bool>) -> Result<(), String> {
        forwarding_window_on_main_thread(keep_awake)
    }
}

pub(crate) fn register_mobile_hooks() {
    let _ = dangofbt_native_core::hooks::register_mobile_hooks(Arc::new(AndroidMobileHooks));
}

extern "system" fn service_native_request_shutdown(_env: JNIEnv<'_>, _class: JClass<'_>) {
    let _ = dangofbt_native_core::runtime_singleton::shutdown_runtime();
}

fn ensure_service_native_methods(
    env: &mut JNIEnv<'_>,
    class: &JClass<'_>,
) -> nsh_platform_android::jni::errors::Result<()> {
    static REGISTERED: Once = Once::new();
    let mut err_slot = None;
    REGISTERED.call_once(|| {
        let methods = [NativeMethod {
            name: "nativeRequestShutdown".into(),
            sig: "()V".into(),
            fn_ptr: service_native_request_shutdown as *mut std::ffi::c_void,
        }];
        if let Err(err) = env.register_native_methods(class, &methods) {
            err_slot = Some(err);
        } else if let Err(err) =
            env.call_static_method(class, "markNativeHookRegistered", "()V", &[])
        {
            err_slot = Some(err);
        }
    });
    match err_slot {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

/// Starts the same-process Android `TrackingForegroundService` (CPU wake lock + Wi-Fi multicast lock).
pub(crate) fn start_foreground_service() {
    let result = nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let class = load_app_class(env, &context, SERVICE_CLASS)?;
        let _ = ensure_service_native_methods(env, &class);
        env.call_static_method(
            &class,
            "start",
            "(Landroid/content/Context;)Z",
            &[JValue::Object(&context)],
        )?;
        Ok(())
    });
    if let Err(err) = result {
        log::warn!("android: failed to start TrackingForegroundService: {err}");
    }
}

/// Updates the ongoing Android foreground-service notification text, Exit button label, and
/// live connected tracker count (used to auto-exit on task removal when 0 trackers are connected).
pub(crate) fn update_foreground_notification(
    connected_count: u32,
    relaying: bool,
    title: &str,
    body: &str,
    exit_label: &str,
) {
    let result = nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let class = load_app_class(env, &context, SERVICE_CLASS)?;
        let _ = ensure_service_native_methods(env, &class);
        let j_title = env.new_string(title)?;
        let j_body = env.new_string(body)?;
        let j_exit = env.new_string(exit_label)?;
        let count = i32::try_from(connected_count).unwrap_or(i32::MAX);
        env.call_static_method(
            &class,
            "updateStatus",
            "(Landroid/content/Context;IZLjava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
            &[
                JValue::Object(&context),
                JValue::Int(count),
                JValue::Bool(relaying.into()),
                JValue::Object(&j_title),
                JValue::Object(&j_body),
                JValue::Object(&j_exit),
            ],
        )?;
        Ok(())
    });
    if let Err(err) = result {
        log::warn!("android: failed to update TrackingForegroundService notification: {err}");
    }
}

pub(crate) fn local_network_granted() -> bool {
    nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let class = load_app_class(env, &context, SERVICE_CLASS)?;
        env.call_static_method(
            &class,
            "localNetworkGranted",
            "(Landroid/content/Context;)Z",
            &[JValue::Object(&context)],
        )?
        .z()
    })
    .unwrap_or(false)
}

pub(crate) fn battery_optimization_ignored() -> bool {
    nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let class = load_app_class(env, &context, SERVICE_CLASS)?;
        env.call_static_method(
            &class,
            "isIgnoringBatteryOptimizations",
            "(Landroid/content/Context;)Z",
            &[JValue::Object(&context)],
        )?
        .z()
    })
    .unwrap_or(false)
}

pub(crate) fn foreground_service_running() -> bool {
    nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let class = load_app_class(env, &context, SERVICE_CLASS)?;
        env.call_static_method(&class, "isRunning", "()Z", &[])?.z()
    })
    .unwrap_or(false)
}

fn request_battery_optimization_on_main_thread() -> Result<(), String> {
    nsh_platform_android::with_env(|env| {
        let activity = nsh_platform_android::presenting_activity(env)?.ok_or(
            nsh_platform_android::jni::errors::Error::NullPtr("missing Android activity"),
        )?;
        let class = load_app_class(env, activity.as_obj(), SERVICE_CLASS)?;
        env.call_static_method(
            &class,
            "requestIgnoreBatteryOptimizations",
            "(Landroid/app/Activity;)V",
            &[JValue::Object(activity.as_obj())],
        )?;
        Ok(())
    })
    .map_err(|err| err.to_string())
}

/// NSH exposes the presenting Activity only inside a main-thread operation.
fn forwarding_window_on_main_thread(keep_awake: Option<bool>) -> Result<(), String> {
    nsh_platform_android::with_env(|env| {
        let activity = nsh_platform_android::presenting_activity(env)?.ok_or(
            nsh_platform_android::jni::errors::Error::NullPtr("missing Android activity"),
        )?;
        let class = load_app_class(env, activity.as_obj(), SERVICE_CLASS)?;
        let activity = JValue::Object(activity.as_obj());
        if let Some(on) = keep_awake {
            env.call_static_method(
                &class,
                "keepScreenOn",
                "(Landroid/app/Activity;Z)V",
                &[activity, JValue::Bool(on.into())],
            )?;
        } else {
            env.call_static_method(
                &class,
                "requestLocalNetwork",
                "(Landroid/app/Activity;)V",
                &[activity],
            )?;
        }
        Ok(())
    })
    .map_err(|err| err.to_string())
}

/// Stops the Android `TrackingForegroundService` and releases its locks.
pub(crate) fn stop_foreground_service() {
    let result = nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let class = load_app_class(env, &context, SERVICE_CLASS)?;
        env.call_static_method(
            class,
            "stop",
            "(Landroid/content/Context;)V",
            &[JValue::Object(&context)],
        )?;
        Ok(())
    });
    if let Err(err) = result {
        log::warn!("android: failed to stop TrackingForegroundService: {err}");
    }
}

#[derive(Debug, Clone)]
struct UsbDeviceEntry {
    device_name: String,
    vid: u16,
    pid: u16,
    serial: Option<String>,
    product: Option<String>,
    manufacturer: Option<String>,
    has_permission: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct UsbDeviceFingerprint {
    vid: u16,
    pid: u16,
    serial: Option<String>,
}

impl UsbDeviceEntry {
    fn fingerprint(&self) -> UsbDeviceFingerprint {
        UsbDeviceFingerprint {
            vid: self.vid,
            pid: self.pid,
            serial: self.serial.clone(),
        }
    }

    fn is_direct_tracker(&self) -> bool {
        matches!(
            dangofbt_protocol::hid::classify_slimenrf_hid_device(
                self.vid,
                self.pid,
                self.product.as_deref()
            ),
            Some(dangofbt_protocol::hid::SlimeNrfHidRole::DirectTracker)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UsbWorkerOutcome {
    Done,
    NonDataChannel,
}

struct UsbWorkerEntry {
    is_direct_tracker: bool,
    fingerprint: UsbDeviceFingerprint,
    probe_confirmed: Option<Arc<AtomicBool>>,
    stop: Arc<AtomicBool>,
    handle: JoinHandle<UsbWorkerOutcome>,
}

/// Background USB OTG SlimeNRF HID supervisor feeding permitted receivers into `RunningServer`.
pub(crate) struct AndroidUsbOtgSupervisor {
    stop: Arc<AtomicBool>,
    scanner: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for AndroidUsbOtgSupervisor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AndroidUsbOtgSupervisor")
            .field("running", &self.scanner.is_some())
            .finish()
    }
}

impl AndroidUsbOtgSupervisor {
    pub(crate) fn start(server: &RunningServer) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let engine = server.handle();
        let receiver_loop = Arc::new(HidReceiverLoop::new(server));
        let direct_tracker_loop =
            Arc::new(HidReceiverLoop::new(server).with_empty_read_limit(None));
        let thread_stop = Arc::clone(&stop);
        let scanner = thread::Builder::new()
            .name("dangofbt-android-usb-otg".into())
            .spawn(move || {
                run_usb_otg_scanner(engine, receiver_loop, direct_tracker_loop, thread_stop);
            })
            .ok();
        Self { stop, scanner }
    }

    pub(crate) fn stop(mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.scanner.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for AndroidUsbOtgSupervisor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.scanner.take() {
            let _ = handle.join();
        }
    }
}

fn run_usb_otg_scanner(
    engine: EngineHandle,
    receiver_loop: Arc<HidReceiverLoop>,
    direct_tracker_loop: Arc<HidReceiverLoop>,
    stop: Arc<AtomicBool>,
) {
    let mut active: HashMap<String, UsbWorkerEntry> = HashMap::new();
    let mut non_data_devices: HashMap<String, UsbDeviceFingerprint> = HashMap::new();
    let mut confirmed_data_devices: HashMap<String, UsbDeviceFingerprint> = HashMap::new();
    while !stop.load(Ordering::Acquire) {
        let trackers_over_hid = engine.persistent_snapshot().settings().trackers_over_hid();
        if !trackers_over_hid {
            for entry in active.values() {
                if entry.is_direct_tracker {
                    entry.stop.store(true, Ordering::Release);
                }
            }
        }
        for (name, entry) in &mut active {
            if entry
                .probe_confirmed
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::Acquire))
            {
                entry.probe_confirmed = None;
                non_data_devices.remove(name);
                confirmed_data_devices.insert(name.clone(), entry.fingerprint.clone());
            }
        }
        for (name, entry) in active.extract_if(|_, entry| entry.handle.is_finished()) {
            if entry
                .probe_confirmed
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::Acquire))
            {
                non_data_devices.remove(&name);
                confirmed_data_devices.insert(name.clone(), entry.fingerprint.clone());
            }
            if matches!(entry.handle.join(), Ok(UsbWorkerOutcome::NonDataChannel)) {
                confirmed_data_devices.remove(&name);
                non_data_devices.insert(name, entry.fingerprint);
            }
        }

        let devices = list_supported_usb_devices(trackers_over_hid);
        let mut present_devices: HashMap<String, UsbDeviceFingerprint> =
            HashMap::with_capacity(devices.len());
        for dev in devices {
            let fingerprint = dev.fingerprint();
            present_devices.insert(dev.device_name.clone(), fingerprint.clone());
            if active.contains_key(&dev.device_name) {
                continue;
            }
            if !dev.has_permission {
                request_usb_permission(&dev.device_name);
                continue;
            }
            if let Some(cached) = non_data_devices.get(&dev.device_name) {
                if cached == &fingerprint {
                    continue;
                }
                non_data_devices.remove(&dev.device_name);
            }
            let already_confirmed = match confirmed_data_devices.get(&dev.device_name) {
                Some(cached) if cached == &fingerprint => true,
                Some(_) => {
                    confirmed_data_devices.remove(&dev.device_name);
                    false
                }
                None => false,
            };
            let worker_stop = Arc::new(AtomicBool::new(false));
            let thread_stop = Arc::clone(&worker_stop);
            let global_stop = Arc::clone(&stop);
            let probe_confirmed = (!already_confirmed).then(|| Arc::new(AtomicBool::new(false)));
            let worker_confirmed = probe_confirmed.clone();
            let is_direct = dev.is_direct_tracker();
            let receiver = if is_direct {
                Arc::clone(&direct_tracker_loop)
            } else {
                Arc::clone(&receiver_loop)
            };
            let key = dev.device_name.clone();
            let forwarding = engine.hid_forwarding();
            if let Ok(handle) = thread::Builder::new()
                .name("dangofbt-android-hid".into())
                .spawn(move || {
                    run_usb_hid_worker(
                        dev,
                        receiver,
                        forwarding,
                        worker_confirmed,
                        thread_stop,
                        global_stop,
                    )
                })
            {
                active.insert(
                    key,
                    UsbWorkerEntry {
                        is_direct_tracker: is_direct,
                        fingerprint,
                        probe_confirmed,
                        stop: worker_stop,
                        handle,
                    },
                );
            }
        }
        non_data_devices.retain(|name, fp| present_devices.get(name) == Some(fp));
        confirmed_data_devices.retain(|name, fp| {
            active
                .get(name)
                .is_some_and(|entry| entry.fingerprint == *fp)
                || present_devices.get(name) == Some(fp)
        });

        for _ in 0..10 {
            if stop.load(Ordering::Acquire) {
                break;
            }
            thread::sleep(USB_SCAN_INTERVAL / 10);
        }
    }

    for (_, entry) in active {
        entry.stop.store(true, Ordering::Release);
        let _ = entry.handle.join();
    }
}

fn run_usb_hid_worker(
    device: UsbDeviceEntry,
    receiver: Arc<HidReceiverLoop>,
    forwarding: Arc<dangofbt_host::hid_forward::Forwarding>,
    probe_confirmed: Option<Arc<AtomicBool>>,
    worker_stop: Arc<AtomicBool>,
    global_stop: Arc<AtomicBool>,
) -> UsbWorkerOutcome {
    let Ok(transport) = UsbOtgHidTransport::open(&device) else {
        return UsbWorkerOutcome::Done;
    };
    let mut loop_runner = (*receiver).clone();
    if transport.non_default_usage_page
        && let Some(confirmed) = probe_confirmed
    {
        loop_runner = loop_runner.with_non_data_probe(confirmed);
    }
    match loop_runner.run_routed(
        transport,
        || worker_stop.load(Ordering::Acquire) || global_stop.load(Ordering::Acquire),
        Some(forwarding.as_ref()),
    ) {
        Ok(HidReceiverExit::NonDataChannel) => {
            log::info!(
                "android usb-otg HID {} produced no parseable SlimeNRF data; ignoring until reconnect",
                device.device_name
            );
            UsbWorkerOutcome::NonDataChannel
        }
        Ok(HidReceiverExit::Stopped | HidReceiverExit::Reopen) => UsbWorkerOutcome::Done,
        Err(HidReceiverError::Io(err)) => {
            log::info!("android usb-otg HID {} closed: {err}", device.device_name);
            UsbWorkerOutcome::Done
        }
        Err(HidReceiverError::Ingress(err)) => {
            log::warn!("android usb-otg HID ingress stopped: {err}");
            UsbWorkerOutcome::Done
        }
        Err(err) => {
            log::warn!("android usb-otg HID {} error: {err}", device.device_name);
            UsbWorkerOutcome::Done
        }
    }
}

fn list_supported_usb_devices(trackers_over_hid: bool) -> Vec<UsbDeviceEntry> {
    let result = nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let class = load_app_class(env, &context, USB_BRIDGE_CLASS)?;
        let raw = env
            .call_static_method(
                class,
                "listSupportedDevices",
                "(Landroid/content/Context;Z)[Ljava/lang/String;",
                &[
                    JValue::Object(&context),
                    JValue::Bool(u8::from(trackers_over_hid)),
                ],
            )?
            .l()?;
        if raw.is_null() {
            return Ok(Vec::new());
        }
        let array = JObjectArray::from(raw);
        let len = env.get_array_length(&array)?;
        let mut out = Vec::with_capacity(len.max(0) as usize);
        for index in 0..len {
            let elem = env.get_object_array_element(&array, index)?;
            if elem.is_null() {
                continue;
            }
            let row = String::from(env.get_string(&JString::from(elem))?);
            if let Some(parsed) = parse_usb_row(&row) {
                out.push(parsed);
            }
        }
        Ok(out)
    });
    result.unwrap_or_default()
}

fn parse_usb_row(row: &str) -> Option<UsbDeviceEntry> {
    let mut parts = row.split('\t');
    let device_name = parts.next()?.trim().to_owned();
    if device_name.is_empty() {
        return None;
    }
    let vid = parts.next()?.parse::<u16>().ok()?;
    let pid = parts.next()?.parse::<u16>().ok()?;
    let non_empty = |s: Option<&str>| {
        s.map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    };
    let serial = non_empty(parts.next());
    let product = non_empty(parts.next());
    let manufacturer = non_empty(parts.next());
    let has_permission = parts.next() == Some("1");
    Some(UsbDeviceEntry {
        device_name,
        vid,
        pid,
        serial,
        product,
        manufacturer,
        has_permission,
    })
}

fn request_usb_permission(device_name: &str) {
    let _ = nsh_platform_android::with_env(|env| {
        let context = app_context(env)?;
        let class = load_app_class(env, &context, USB_BRIDGE_CLASS)?;
        let name = env.new_string(device_name)?;
        env.call_static_method(
            class,
            "requestPermissionIfNeeded",
            "(Landroid/content/Context;Ljava/lang/String;)V",
            &[JValue::Object(&context), JValue::Object(&name)],
        )?;
        Ok(())
    });
}

struct UsbOtgHidTransport {
    handle: i32,
    non_default_usage_page: bool,
    usb_ids: (u16, u16),
    serial: Option<String>,
    product: Option<String>,
    manufacturer: Option<String>,
    bridge_class: GlobalRef,
    app_ctx: GlobalRef,
    // Owned by this USB worker only. Never shared with a second physical open.
    read_buffer: GlobalRef,
}

impl UsbOtgHidTransport {
    fn open(device: &UsbDeviceEntry) -> io::Result<Self> {
        let opened = nsh_platform_android::with_env(|env| {
            let context = app_context(env)?;
            let class = load_app_class(env, &context, USB_BRIDGE_CLASS)?;
            let name = env.new_string(&device.device_name)?;
            let array = env.new_byte_array(HID_REPORT_SIZE as i32)?;
            let read_buffer = env.new_global_ref(array)?;
            let bridge_class = env.new_global_ref(&class)?;
            let app_ctx = env.new_global_ref(&context)?;
            let handle = env
                .call_static_method(
                    &class,
                    "openDevice",
                    "(Landroid/content/Context;Ljava/lang/String;)I",
                    &[JValue::Object(&context), JValue::Object(&name)],
                )?
                .i()?;
            if handle <= 0 {
                return Ok(None);
            }
            let non_default_usage_page = match env
                .call_static_method(
                    &class,
                    "isNonDefaultUsagePage",
                    "(I)Z",
                    &[JValue::Int(handle)],
                )
                .and_then(|value| value.z())
            {
                Ok(flag) => flag,
                Err(err) => {
                    let _ = env.exception_clear();
                    let _ = env.call_static_method(
                        &class,
                        "closeDevice",
                        "(I)V",
                        &[JValue::Int(handle)],
                    );
                    return Err(err);
                }
            };
            Ok(Some((
                handle,
                non_default_usage_page,
                bridge_class,
                app_ctx,
                read_buffer,
            )))
        })
        .map_err(|err| io::Error::other(format!("JNI openDevice failed: {err}")))?;

        let Some((handle, non_default_usage_page, bridge_class, app_ctx, read_buffer)) = opened
        else {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "could not open USB OTG HID device",
            ));
        };
        Ok(Self {
            handle,
            non_default_usage_page,
            usb_ids: (device.vid, device.pid),
            serial: device.serial.clone(),
            product: device.product.clone(),
            manufacturer: device.manufacturer.clone(),
            bridge_class,
            app_ctx,
            read_buffer,
        })
    }
}

impl Drop for UsbOtgHidTransport {
    fn drop(&mut self) {
        let handle = self.handle;
        let class_ref = &self.bridge_class;
        let _ = nsh_platform_android::with_env(|env| {
            env.call_static_method(
                <&JClass<'_>>::from(class_ref.as_obj()),
                "closeDevice",
                "(I)V",
                &[JValue::Int(handle)],
            )?;
            Ok(())
        });
    }
}

impl HidDeviceTransport for UsbOtgHidTransport {
    fn read_report(
        &mut self,
        buf: &mut [u8; HID_REPORT_SIZE],
        timeout: Duration,
    ) -> io::Result<usize> {
        let timeout_ms = i32::try_from(timeout.as_millis()).unwrap_or(100).max(1);
        let handle = self.handle;
        let class_ref = &self.bridge_class;
        let ctx_ref = &self.app_ctx;
        let read_res = nsh_platform_android::with_env(|env| {
            let jbuf = <&JByteArray<'_>>::from(self.read_buffer.as_obj());
            let count = env
                .call_static_method(
                    <&JClass<'_>>::from(class_ref.as_obj()),
                    "readReport",
                    "(Landroid/content/Context;I[BI)I",
                    &[
                        JValue::Object(ctx_ref.as_obj()),
                        JValue::Int(handle),
                        JValue::Object(jbuf),
                        JValue::Int(timeout_ms),
                    ],
                )?
                .i()?;
            if count > 0 {
                let copy_len = (count as usize).min(HID_REPORT_SIZE);
                let mut signed = [0_i8; HID_REPORT_SIZE];
                env.get_byte_array_region(jbuf, 0, &mut signed[..copy_len])?;
                for (dst, src) in buf[..copy_len].iter_mut().zip(&signed[..copy_len]) {
                    *dst = *src as u8;
                }
            }
            Ok(count)
        })
        .map_err(|err| io::Error::other(format!("JNI readReport failed: {err}")))?;

        if read_res < 0 {
            Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "USB OTG HID device disconnected",
            ))
        } else {
            Ok((read_res as usize).min(HID_REPORT_SIZE))
        }
    }

    fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
        let handle = self.handle;
        let class_ref = &self.bridge_class;
        let written = nsh_platform_android::with_env(|env| {
            let jbuf = env.byte_array_from_slice(buf)?;
            env.call_static_method(
                <&JClass<'_>>::from(class_ref.as_obj()),
                "writeReport",
                "(I[B)I",
                &[JValue::Int(handle), JValue::Object(&jbuf)],
            )?
            .i()
        })
        .map_err(|err| io::Error::other(format!("JNI writeReport failed: {err}")))?;

        if written == -2 {
            Err(io::ErrorKind::Unsupported.into())
        } else if written < 0 {
            Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "USB OTG HID write failed",
            ))
        } else {
            Ok(written as usize)
        }
    }

    fn usb_ids(&self) -> Option<(u16, u16)> {
        Some(self.usb_ids)
    }

    fn serial_number(&self) -> Option<&str> {
        self.serial.as_deref()
    }

    fn product_string(&self) -> Option<&str> {
        self.product.as_deref()
    }

    fn manufacturer_string(&self) -> Option<&str> {
        self.manufacturer.as_deref()
    }
}

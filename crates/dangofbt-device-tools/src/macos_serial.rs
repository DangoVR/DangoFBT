//! macOS IOKit USB interface description lookup for composite CDC-ACM devices.

use std::collections::HashMap;
use std::ffi::CStr;
use std::num::NonZeroU32;
use std::ptr;

use core_foundation::base::{CFType, TCFType};
use core_foundation::data::{CFData, CFDataRef};
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use dangofbt_protocol::serial_ota::SerialDeviceKind;
use io_kit_sys::keys::kIOServicePlane;
use io_kit_sys::ret::kIOReturnSuccess;
use io_kit_sys::serial::keys::kIOSerialBSDServiceValue;
use io_kit_sys::types::io_object_t;
use io_kit_sys::{
    IOIteratorIsValid, IOIteratorNext, IOObjectConformsTo, IOObjectRelease,
    IORegistryEntryCreateCFProperty, IORegistryEntryGetChildIterator,
    IORegistryEntryGetParentEntry, IORegistryEntryGetRegistryEntryID, IOServiceGetMatchingServices,
    IOServiceMatching, kIOMasterPortDefault,
};
use serialport::{SerialPortInfo, SerialPortType};

use crate::macos_usb_cdc;

unsafe extern "C" {
    fn dangofbt_copy_usb_configuration(service: io_object_t, configuration: u8) -> CFDataRef;
}

type Configurations = HashMap<(u64, u8), Option<CFData>>;

pub(crate) fn resolve_usb_interfaces(ports: &[SerialPortInfo]) -> Vec<Option<String>> {
    let has_receiver = ports.iter().any(|port| match &port.port_type {
        SerialPortType::UsbPort(usb) => {
            SerialDeviceKind::from_usb_ids(usb.vid, usb.pid) == SerialDeviceKind::SlimeNrfReceiver
        }
        _ => false,
    });
    if !has_receiver {
        return vec![None; ports.len()];
    }

    let lookup = scan_receiver_interfaces().unwrap_or_default();
    ports
        .iter()
        .map(|port| {
            lookup
                .get(&port.port_name)
                .and_then(|value| value.as_deref())
                .map(str::to_owned)
        })
        .collect()
}

fn scan_receiver_interfaces() -> Option<HashMap<String, Option<String>>> {
    let mut iterator = 0;
    // SAFETY: `kIOSerialBSDServiceValue` is a static C string; `IOServiceGetMatchingServices`
    // consumes the matching dictionary and initializes `iterator` on success.
    let result = unsafe {
        let matching = IOServiceMatching(kIOSerialBSDServiceValue);
        if matching.is_null() {
            return None;
        }
        IOServiceGetMatchingServices(kIOMasterPortDefault, matching.cast_const(), &mut iterator)
    };
    let mut services = Objects::new(iterator).filter(|_| result == kIOReturnSuccess)?;
    let mut configurations = Configurations::new();
    let mut descriptions: HashMap<String, Option<String>> = HashMap::new();

    for service in &mut services {
        let Some(description) = resolve_service_interface(&service, &mut configurations) else {
            continue;
        };
        for key in ["IOCalloutDevice", "IODialinDevice"] {
            if let Some(path) = service.string(key) {
                descriptions
                    .entry(path)
                    .and_modify(|existing| *existing = None)
                    .or_insert_with(|| Some(description.clone()));
            }
        }
    }
    services.is_valid().then_some(descriptions)
}

fn resolve_service_interface(
    service: &Object,
    configurations: &mut Configurations,
) -> Option<String> {
    let mut interface = None;
    for parent in std::iter::successors(service.parent(), Object::parent) {
        if interface.is_none() && parent.is_usb_interface() {
            interface = Some(parent);
        } else if parent.conforms_to(c"IOUSBHostDevice") || parent.conforms_to(c"IOUSBDevice") {
            let vid = parent.number::<u16>("idVendor")?;
            let pid = parent.number::<u16>("idProduct")?;
            if SerialDeviceKind::from_usb_ids(vid, pid) != SerialDeviceKind::SlimeNrfReceiver {
                return None;
            }
            let interface = interface.as_ref()?;
            let number = interface.number::<u8>("bInterfaceNumber")?;
            return receiver_description(&parent, interface, number, configurations);
        }
    }
    None
}

fn receiver_description(
    device: &Object,
    interface: &Object,
    number: u8,
    configurations: &mut Configurations,
) -> Option<String> {
    match interface.number::<u8>("bInterfaceClass")? {
        0x02 if interface.number::<u8>("bInterfaceSubClass") == Some(0x02) => {
            described_interface(interface, interface.number::<u8>("iInterface")?)
        }
        0x0a => {
            let configuration = interface.number::<u8>("bConfigurationValue")?;
            let key = (device.id()?, configuration);
            let cached = configurations
                .entry(key)
                .or_insert_with(|| device.configuration(configuration))
                .as_ref()?;
            let control = macos_usb_cdc::control_interface(cached.bytes(), number)?;
            let mut children = device.children()?;
            let mut siblings = children.by_ref().filter(|sibling| {
                sibling.is_usb_interface()
                    && sibling.number::<u8>("bConfigurationValue") == Some(configuration)
                    && sibling.number::<u8>("bInterfaceNumber") == Some(control.number)
                    && sibling.number::<u8>("bAlternateSetting") == Some(0)
            });
            let sibling = siblings.next()?;
            if siblings.next().is_some()
                || !children.is_valid()
                || sibling.number::<u8>("iInterface") != Some(control.string_index)
                || sibling.number::<u8>("bInterfaceClass") != Some(0x02)
                || sibling.number::<u8>("bInterfaceSubClass") != Some(0x02)
            {
                return None;
            }
            described_interface(&sibling, control.string_index)
        }
        _ => None,
    }
}

fn described_interface(interface: &Object, string_index: u8) -> Option<String> {
    if string_index == 0 {
        return None;
    }
    interface
        .string("kUSBString")
        .or_else(|| interface.string("USB Interface Name"))
}

struct Object(NonZeroU32);

impl Object {
    fn new(raw: io_object_t) -> Option<Self> {
        NonZeroU32::new(raw).map(Self)
    }

    fn raw(&self) -> io_object_t {
        self.0.get()
    }

    fn id(&self) -> Option<u64> {
        let mut id = 0;
        // SAFETY: `self` retains a valid registry entry and `id` is writable output storage.
        (unsafe { IORegistryEntryGetRegistryEntryID(self.raw(), &mut id) } == kIOReturnSuccess)
            .then_some(id)
    }

    fn conforms_to(&self, class: &CStr) -> bool {
        // SAFETY: `self` retains a valid IOKit object and IOKit only reads `class`.
        unsafe { IOObjectConformsTo(self.raw(), class.as_ptr().cast_mut()) != 0 }
    }

    fn is_usb_interface(&self) -> bool {
        self.conforms_to(c"IOUSBHostInterface") || self.conforms_to(c"IOUSBInterface")
    }

    fn parent(&self) -> Option<Self> {
        let mut parent = 0;
        // SAFETY: `self` and `kIOServicePlane` are valid; IOKit returns an owned right on success.
        let result =
            unsafe { IORegistryEntryGetParentEntry(self.raw(), kIOServicePlane, &mut parent) };
        if result != kIOReturnSuccess {
            return None;
        }
        Self::new(parent)
    }

    fn children(&self) -> Option<Objects> {
        let mut iterator = 0;
        // SAFETY: `self` is live, IOKit treats `kIOServicePlane` as const, and `iterator` receives an owned right.
        let result = unsafe {
            IORegistryEntryGetChildIterator(self.raw(), kIOServicePlane.cast_mut(), &mut iterator)
        };
        if result != kIOReturnSuccess {
            return None;
        }
        Objects::new(iterator)
    }

    fn property(&self, key: &'static str) -> Option<CFType> {
        let key = CFString::from_static_string(key);
        // SAFETY: `self` is retained and `key` stays live; non-null results follow the Create Rule.
        let value = unsafe {
            IORegistryEntryCreateCFProperty(self.raw(), key.as_concrete_TypeRef(), ptr::null(), 0)
        };
        if value.is_null() {
            return None;
        }
        // SAFETY: `value` is a non-null Core Foundation object owned under the Create Rule.
        Some(unsafe { CFType::wrap_under_create_rule(value) })
    }

    fn string(&self, key: &'static str) -> Option<String> {
        let value = self.property(key)?.downcast_into::<CFString>()?.to_string();
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    fn number<T: TryFrom<i64>>(&self, key: &'static str) -> Option<T> {
        T::try_from(self.property(key)?.downcast_into::<CFNumber>()?.to_i64()?).ok()
    }

    fn configuration(&self, value: u8) -> Option<CFData> {
        // SAFETY: `self` retains a valid USB device service; the C helper returns NULL or a Create-Rule CFDataRef.
        let data = unsafe { dangofbt_copy_usb_configuration(self.raw(), value) };
        if data.is_null() {
            return None;
        }
        // SAFETY: `data` is a non-null Core Foundation object owned under the Create Rule.
        Some(unsafe { CFData::wrap_under_create_rule(data) })
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: each `Object` uniquely owns one IOKit send right.
        unsafe { IOObjectRelease(self.raw()) };
    }
}

struct Objects(Object);

impl Objects {
    fn new(raw: io_object_t) -> Option<Self> {
        Object::new(raw).map(Self)
    }

    fn is_valid(&self) -> bool {
        // SAFETY: `self.0` retains a live IOKit iterator.
        unsafe { IOIteratorIsValid(self.0.raw()) != 0 }
    }
}

impl Iterator for Objects {
    type Item = Object;

    fn next(&mut self) -> Option<Self::Item> {
        // SAFETY: `self.0` retains a live IOKit iterator; nonzero results are retained objects.
        Object::new(unsafe { IOIteratorNext(self.0.raw()) })
    }
}

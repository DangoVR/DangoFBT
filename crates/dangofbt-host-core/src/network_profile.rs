//! Windows Public Network Profile detection via COM `INetworkListManager`.
//!
//! Matches upstream `dev.slimevr.desktop.networkprofile`: enumerates active network
//! connections and reports connected adapters whose category is `NLM_NETWORK_CATEGORY_PUBLIC` (0).

/// Queries connected public network adapter names on Windows, or returns `None` on platforms
/// without Windows Network List Manager support.
#[must_use]
pub fn query_public_networks() -> Option<Box<[Option<Box<str>>]>> {
    #[cfg(windows)]
    {
        windows_impl::enumerate_public_networks()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
mod windows_impl {
    use std::ffi::c_void;
    use std::ptr;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    // CLSID_NetworkListManager = {DCB00C01-570F-4A9B-8D69-199FDBA5723B}
    const CLSID_NETWORK_LIST_MANAGER: Guid = Guid {
        data1: 0xdcb0_0c01,
        data2: 0x570f,
        data3: 0x4a9b,
        data4: [0x8d, 0x69, 0x19, 0x9f, 0xdb, 0xa5, 0x72, 0x3b],
    };

    // IID_INetworkListManager = {DCB00000-570F-4A9B-8D69-199FDBA5723B}
    const IID_INETWORK_LIST_MANAGER: Guid = Guid {
        data1: 0xdcb0_0000,
        data2: 0x570f,
        data3: 0x4a9b,
        data4: [0x8d, 0x69, 0x19, 0x9f, 0xdb, 0xa5, 0x72, 0x3b],
    };

    const COINIT_MULTITHREADED: u32 = 0;
    const CLSCTX_ALL: u32 = 23;
    const RPC_E_CHANGED_MODE: i32 = 0x8001_0106_u32 as i32;
    const NLM_NETWORK_CATEGORY_PUBLIC: i32 = 0;

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
        fn CoUninitialize();
        fn CoCreateInstance(
            rclsid: *const Guid,
            unk_outer: *mut c_void,
            cls_context: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> i32;
    }

    #[link(name = "oleaut32")]
    unsafe extern "system" {
        fn SysStringLen(bstr: *const u16) -> u32;
        fn SysFreeString(bstr: *mut u16);
    }

    struct ComInitGuard {
        should_uninit: bool,
    }

    impl ComInitGuard {
        fn init() -> Option<Self> {
            // SAFETY: Passing null reserved pointer and COINIT_MULTITHREADED is valid on any thread.
            let hr = unsafe { CoInitializeEx(ptr::null_mut(), COINIT_MULTITHREADED) };
            if hr >= 0 {
                Some(Self {
                    should_uninit: true,
                })
            } else if hr == RPC_E_CHANGED_MODE {
                // Thread already initialized COM in STA mode; INetworkListManager supports both.
                Some(Self {
                    should_uninit: false,
                })
            } else {
                None
            }
        }
    }

    impl Drop for ComInitGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                // SAFETY: Paired with a successful CoInitializeEx on the same thread.
                unsafe { CoUninitialize() };
            }
        }
    }

    struct ComPtr(*mut c_void);

    impl ComPtr {
        unsafe fn vtable_fn(&self, index: usize) -> *const c_void {
            // SAFETY: Caller guarantees `self.0` is a non-null COM interface pointer whose
            // first field points to a valid vtable with at least `index + 1` entries.
            unsafe {
                let vtable = *(self.0 as *const *const *const c_void);
                *vtable.add(index)
            }
        }
    }

    impl Drop for ComPtr {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: Every COM interface inherits IUnknown with Release at vtable slot 2.
                unsafe {
                    let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                        std::mem::transmute(self.vtable_fn(2));
                    release(self.0);
                }
            }
        }
    }

    pub(super) fn enumerate_public_networks() -> Option<Box<[Option<Box<str>>]>> {
        let _com = ComInitGuard::init()?;
        let mut mgr_raw: *mut c_void = ptr::null_mut();
        // SAFETY: Valid CLSID/IID pointers and stack output pointer for INetworkListManager.
        let hr = unsafe {
            CoCreateInstance(
                &CLSID_NETWORK_LIST_MANAGER,
                ptr::null_mut(),
                CLSCTX_ALL,
                &IID_INETWORK_LIST_MANAGER,
                &mut mgr_raw,
            )
        };
        if hr < 0 || mgr_raw.is_null() {
            return None;
        }
        let mgr = ComPtr(mgr_raw);

        // INetworkListManager::GetNetworkConnections is IDispatch vtable slot 9.
        let mut enum_raw: *mut c_void = ptr::null_mut();
        // SAFETY: `mgr` is a live INetworkListManager COM interface; slot 9 is GetNetworkConnections.
        let hr = unsafe {
            let get_conns: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                std::mem::transmute(mgr.vtable_fn(9));
            get_conns(mgr.0, &mut enum_raw)
        };
        if hr < 0 || enum_raw.is_null() {
            return None;
        }
        let enumerator = ComPtr(enum_raw);

        let mut public_names: Vec<Option<Box<str>>> = Vec::new();
        // Bound iteration as a safeguard against misbehaving providers.
        for _ in 0..128 {
            let mut conn_raw: *mut c_void = ptr::null_mut();
            let mut fetched: u32 = 0;
            // IEnumNetworkConnections::Next is IDispatch vtable slot 8.
            // SAFETY: `enumerator` is a live IEnumNetworkConnections interface; slot 8 is Next.
            let hr = unsafe {
                let next_fn: unsafe extern "system" fn(
                    *mut c_void,
                    u32,
                    *mut *mut c_void,
                    *mut u32,
                ) -> i32 = std::mem::transmute(enumerator.vtable_fn(8));
                next_fn(enumerator.0, 1, &mut conn_raw, &mut fetched)
            };
            if hr < 0 || fetched == 0 || conn_raw.is_null() {
                break;
            }
            let conn = ComPtr(conn_raw);

            // INetworkConnection::GetNetwork is IDispatch vtable slot 7.
            let mut net_raw: *mut c_void = ptr::null_mut();
            // SAFETY: `conn` is a live INetworkConnection interface; slot 7 is GetNetwork.
            let hr = unsafe {
                let get_net: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                    std::mem::transmute(conn.vtable_fn(7));
                get_net(conn.0, &mut net_raw)
            };
            if hr < 0 || net_raw.is_null() {
                continue;
            }
            let network = ComPtr(net_raw);

            // INetwork::get_IsConnected is IDispatch vtable slot 16 (VARIANT_BOOL).
            let mut is_connected: i16 = 0;
            // SAFETY: `network` is a live INetwork interface; slot 16 is get_IsConnected.
            let hr_conn = unsafe {
                let is_conn_fn: unsafe extern "system" fn(*mut c_void, *mut i16) -> i32 =
                    std::mem::transmute(network.vtable_fn(16));
                is_conn_fn(network.0, &mut is_connected)
            };
            if hr_conn < 0 || is_connected == 0 {
                continue;
            }

            // INetwork::GetCategory is IDispatch vtable slot 18.
            let mut category: i32 = -1;
            // SAFETY: `network` is a live INetwork interface; slot 18 is GetCategory.
            let hr_cat = unsafe {
                let get_cat_fn: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 =
                    std::mem::transmute(network.vtable_fn(18));
                get_cat_fn(network.0, &mut category)
            };
            if hr_cat < 0 || category != NLM_NETWORK_CATEGORY_PUBLIC {
                continue;
            }

            // INetwork::GetName is IDispatch vtable slot 7 (returns BSTR).
            let mut bstr: *mut u16 = ptr::null_mut();
            // SAFETY: `network` is a live INetwork interface; slot 7 is GetName.
            let hr_name = unsafe {
                let get_name_fn: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32 =
                    std::mem::transmute(network.vtable_fn(7));
                get_name_fn(network.0, &mut bstr)
            };
            let name = if hr_name >= 0 && !bstr.is_null() {
                // SAFETY: `bstr` was allocated by INetwork::GetName as a valid OLE BSTR;
                // we read `SysStringLen(bstr)` UTF-16 code units and free it via SysFreeString.
                unsafe {
                    let len = SysStringLen(bstr) as usize;
                    let slice = std::slice::from_raw_parts(bstr, len);
                    let text = String::from_utf16_lossy(slice).trim().to_owned();
                    SysFreeString(bstr);
                    (!text.is_empty()).then(|| text.into_boxed_str())
                }
            } else {
                None
            };
            public_names.push(name);
        }

        // Deduplicate multiple connections belonging to the same network profile.
        let mut deduped: Vec<Option<Box<str>>> = Vec::with_capacity(public_names.len());
        for item in public_names {
            if !deduped.contains(&item) {
                deduped.push(item);
            }
        }
        Some(deduped.into_boxed_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_public_networks_matches_platform_capability() {
        let result = query_public_networks();
        #[cfg(not(windows))]
        assert!(result.is_none());
        #[cfg(windows)]
        let _ = result;
    }
}

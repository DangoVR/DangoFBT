package dev.dangovr.dangofbt.android;

import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.hardware.usb.UsbConstants;
import android.hardware.usb.UsbDevice;
import android.hardware.usb.UsbDeviceConnection;
import android.hardware.usb.UsbEndpoint;
import android.hardware.usb.UsbInterface;
import android.hardware.usb.UsbManager;
import android.os.Build;
import android.os.SystemClock;
import android.util.Log;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Android USB Host (OTG) bridge for SlimeNRF HID receivers and direct trackers.
 */
public final class UsbOtgBridge {
    private static final String TAG = "DangoFBTUsbOtg";
    private static final String ACTION_USB_PERMISSION = "dev.dangovr.dangofbt.android.USB_PERMISSION";

    private static final int SLIMENRF_VID = 0x1209;
    private static final int SLIMENRF_RECEIVER_PID = 0x7690;
    private static final int SLIMENRF_RECEIVER_BOOTLOADER_PID = 0x7691;
    private static final int SLIMENRF_DIRECT_TRACKER_PID = 0x7692;
    private static final int SLIMENRF_TRACKER_BOOTLOADER_PID = 0x7693;
    private static final int SLIMENRF_MAIN_USAGE_PAGE = 0x0001;
    private static final int SLIMENRF_DATA_COLLECT_USAGE_PAGE = 0xFF00;
    private static final int SLIMENRF_CONSOLE_USAGE_PAGE = 0xFF01;
    private static final int GESTURES_D2XX_VID = 0x4E76;
    private static final int GESTURES_D2XX_PID_BASE = 0xD200;
    private static final int GESTURES_D2XX_PID_MASK = 0xFF00;

    private static final long PRESENCE_CHECK_INTERVAL_MS = 100L;

    private static final class ClaimedInterface {
        final UsbInterface usbInterface;
        final boolean nonDefaultUsagePage;

        ClaimedInterface(UsbInterface usbInterface, boolean nonDefaultUsagePage) {
            this.usbInterface = usbInterface;
            this.nonDefaultUsagePage = nonDefaultUsagePage;
        }
    }

    private static final class OpenHidHandle {
        final String deviceName;
        final UsbManager manager;
        final UsbDeviceConnection connection;
        final UsbInterface usbInterface;
        final UsbEndpoint inEndpoint;
        final UsbEndpoint outEndpoint;
        final boolean nonDefaultUsagePage;
        long lastPresenceCheckMs;

        OpenHidHandle(
            String deviceName,
            UsbManager manager,
            UsbDeviceConnection connection,
            UsbInterface usbInterface,
            UsbEndpoint inEndpoint,
            UsbEndpoint outEndpoint,
            boolean nonDefaultUsagePage
        ) {
            this.deviceName = deviceName;
            this.manager = manager;
            this.connection = connection;
            this.usbInterface = usbInterface;
            this.inEndpoint = inEndpoint;
            this.outEndpoint = outEndpoint;
            this.nonDefaultUsagePage = nonDefaultUsagePage;
            this.lastPresenceCheckMs = SystemClock.elapsedRealtime();
        }
    }

    private static final AtomicInteger NEXT_HANDLE = new AtomicInteger(1);
    private static final Map<Integer, OpenHidHandle> OPEN_HANDLES = new HashMap<>();
    private static final Set<String> REQUESTED_PERMISSIONS = new HashSet<>();
    private static boolean receiverRegistered = false;

    private UsbOtgBridge() {}

    static boolean isReceiverProductName(String product) {
        if (product == null || product.isEmpty()) {
            return false;
        }
        String lower = product.toLowerCase(java.util.Locale.ROOT);
        if (lower.contains("receiver")) {
            return true;
        }
        return lower.contains("dongle") && !lower.contains("tracker");
    }

    static int parseTopLevelUsagePage(byte[] desc, int len) {
        if (desc == null || len <= 0 || len > desc.length) {
            return -1;
        }
        int offset = 0;
        while (offset < len) {
            int prefix = desc[offset] & 0xFF;
            if (prefix == 0xFE) {
                if (offset + 2 >= len) {
                    return -1;
                }
                int dataLen = desc[offset + 1] & 0xFF;
                int next = offset + 3 + dataLen;
                if (next > len) {
                    return -1;
                }
                offset = next;
            } else {
                int itemType = (prefix >> 2) & 0x03;
                int itemTag = (prefix >> 4) & 0x0F;
                if (itemType == 0x03) {
                    return -1;
                }
                int sizeCode = prefix & 0x03;
                int dataLen = sizeCode == 3 ? 4 : sizeCode;
                int next = offset + 1 + dataLen;
                if (next > len) {
                    return -1;
                }
                if (itemType == 0x01 && itemTag == 0x00) {
                    if (dataLen == 1) {
                        return desc[offset + 1] & 0xFF;
                    }
                    if (dataLen >= 2) {
                        return (desc[offset + 1] & 0xFF) | ((desc[offset + 2] & 0xFF) << 8);
                    }
                    return 0;
                }
                offset = next;
            }
        }
        return -1;
    }

    public static boolean isSupportedHid(int vid, int pid, boolean trackersOverHid) {
        boolean isReceiver = (vid == SLIMENRF_VID
            && (pid == SLIMENRF_RECEIVER_PID
                || pid == SLIMENRF_RECEIVER_BOOTLOADER_PID
                || pid == SLIMENRF_TRACKER_BOOTLOADER_PID))
            || (vid == GESTURES_D2XX_VID && (pid & GESTURES_D2XX_PID_MASK) == GESTURES_D2XX_PID_BASE);
        boolean isDirectTracker = trackersOverHid && vid == SLIMENRF_VID && pid == SLIMENRF_DIRECT_TRACKER_PID;
        return isReceiver || isDirectTracker;
    }

    private static boolean isSupportedDevice(int vid, int pid, String product, boolean trackersOverHid) {
        return isSupportedHid(vid, pid, trackersOverHid)
            || (vid == SLIMENRF_VID && pid == SLIMENRF_DIRECT_TRACKER_PID && isReceiverProductName(product));
    }

    private static boolean hasHidInterface(UsbDevice device) {
        for (int i = 0; i < device.getInterfaceCount(); i++) {
            if (device.getInterface(i).getInterfaceClass() == UsbConstants.USB_CLASS_HID) {
                return true;
            }
        }
        return false;
    }

    /**
     * Returns tab-delimited rows:
     * deviceName\tvid\tpid\tserial\tproduct\tmanufacturer\thasPermission
     */
    public static String[] listSupportedDevices(Context context, boolean trackersOverHid) {
        if (context == null) {
            return new String[0];
        }
        UsbManager manager = (UsbManager) context.getApplicationContext().getSystemService(Context.USB_SERVICE);
        if (manager == null) {
            return new String[0];
        }
        HashMap<String, UsbDevice> devices;
        try {
            devices = manager.getDeviceList();
        } catch (Throwable error) {
            Log.w(TAG, "USB device enumeration failed", error);
            return new String[0];
        }
        if (devices == null || devices.isEmpty()) {
            synchronized (REQUESTED_PERMISSIONS) {
                REQUESTED_PERMISSIONS.clear();
            }
            return new String[0];
        }
        synchronized (REQUESTED_PERMISSIONS) {
            REQUESTED_PERMISSIONS.retainAll(devices.keySet());
        }
        List<String> rows = new ArrayList<>();
        for (UsbDevice device : devices.values()) {
            int vid = device.getVendorId();
            int pid = device.getProductId();
            String rawProduct = device.getProductName();
            if (!isSupportedDevice(vid, pid, rawProduct, trackersOverHid)) {
                continue;
            }
            // SlimeNRF UF2 bootloaders share 0x7691/0x7693 but expose only CDC/MSC, never HID.
            if (vid == SLIMENRF_VID && !hasHidInterface(device)) {
                continue;
            }
            boolean permitted = manager.hasPermission(device);
            String serial = "";
            if (permitted) {
                try {
                    String rawSerial = device.getSerialNumber();
                    if (rawSerial != null) {
                        serial = sanitizeField(rawSerial);
                    }
                } catch (SecurityException ignored) {
                }
            }
            String product = sanitizeField(rawProduct);
            String manufacturer = sanitizeField(device.getManufacturerName());
            rows.add(
                sanitizeField(device.getDeviceName()) + "\t"
                    + vid + "\t"
                    + pid + "\t"
                    + serial + "\t"
                    + product + "\t"
                    + manufacturer + "\t"
                    + (permitted ? "1" : "0")
            );
        }
        return rows.toArray(new String[0]);
    }

    public static void requestPermissionIfNeeded(Context context, String deviceName) {
        if (context == null || deviceName == null || deviceName.isEmpty()) {
            return;
        }
        Context app = context.getApplicationContext();
        UsbManager manager = (UsbManager) app.getSystemService(Context.USB_SERVICE);
        if (manager == null) {
            return;
        }
        UsbDevice device = manager.getDeviceList().get(deviceName);
        if (device == null || manager.hasPermission(device)) {
            return;
        }
        synchronized (REQUESTED_PERMISSIONS) {
            if (!REQUESTED_PERMISSIONS.add(deviceName)) {
                return;
            }
            ensurePermissionReceiver(app);
        }
        try {
            Intent intent = new Intent(ACTION_USB_PERMISSION);
            intent.setPackage(app.getPackageName());
            int flags = PendingIntent.FLAG_UPDATE_CURRENT;
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                flags |= PendingIntent.FLAG_MUTABLE;
            }
            PendingIntent pending = PendingIntent.getBroadcast(app, device.getDeviceId(), intent, flags);
            manager.requestPermission(device, pending);
        } catch (Throwable error) {
            Log.w(TAG, "USB OTG permission request failed for " + deviceName, error);
        }
    }

    public static int openDevice(Context context, String deviceName) {
        if (context == null || deviceName == null || deviceName.isEmpty()) {
            return -1;
        }
        Context app = context.getApplicationContext();
        UsbManager manager = (UsbManager) app.getSystemService(Context.USB_SERVICE);
        if (manager == null) {
            return -1;
        }
        UsbDevice device = manager.getDeviceList().get(deviceName);
        if (device == null || !manager.hasPermission(device)) {
            return -1;
        }
        List<UsbInterface> candidates = collectCandidateInterfaces(device);
        if (candidates.isEmpty()) {
            return -1;
        }
        UsbDeviceConnection connection = manager.openDevice(device);
        if (connection == null) {
            return -1;
        }
        ClaimedInterface claimed = claimTrackingInterface(device, connection, candidates);
        if (claimed == null) {
            connection.close();
            return -1;
        }
        UsbInterface chosen = claimed.usbInterface;
        UsbEndpoint inEp = findEndpoint(chosen, UsbConstants.USB_DIR_IN);
        UsbEndpoint outEp = findEndpoint(chosen, UsbConstants.USB_DIR_OUT);
        if (inEp == null) {
            try {
                connection.releaseInterface(chosen);
            } catch (Throwable ignored) {
            }
            connection.close();
            return -1;
        }
        int handle = NEXT_HANDLE.getAndIncrement();
        synchronized (OPEN_HANDLES) {
            OPEN_HANDLES.put(
                handle,
                new OpenHidHandle(
                    deviceName,
                    manager,
                    connection,
                    chosen,
                    inEp,
                    outEp,
                    claimed.nonDefaultUsagePage
                )
            );
        }
        return handle;
    }

    public static boolean isNonDefaultUsagePage(int handle) {
        OpenHidHandle entry;
        synchronized (OPEN_HANDLES) {
            entry = OPEN_HANDLES.get(handle);
        }
        return entry != null && entry.nonDefaultUsagePage;
    }

    /**
     * Reads one HID report. Returns >0 bytes read, 0 on timeout, or -1 if disconnected/closed.
     */
    public static int readReport(Context context, int handle, byte[] buffer, int timeoutMs) {
        OpenHidHandle entry;
        synchronized (OPEN_HANDLES) {
            entry = OPEN_HANDLES.get(handle);
        }
        if (entry == null || buffer == null || buffer.length == 0) {
            return -1;
        }
        int n = entry.connection.bulkTransfer(entry.inEndpoint, buffer, buffer.length, Math.max(1, timeoutMs));
        if (n >= 0) {
            return n;
        }
        long nowMs = SystemClock.elapsedRealtime();
        if (nowMs - entry.lastPresenceCheckMs < PRESENCE_CHECK_INTERVAL_MS) {
            return 0;
        }
        entry.lastPresenceCheckMs = nowMs;
        UsbManager manager = entry.manager != null
            ? entry.manager
            : (context != null
                ? (UsbManager) context.getApplicationContext().getSystemService(Context.USB_SERVICE)
                : null);
        if (manager != null && manager.getDeviceList().containsKey(entry.deviceName)) {
            return 0;
        }
        return -1;
    }

    public static int writeReport(int handle, byte[] data) {
        OpenHidHandle entry;
        synchronized (OPEN_HANDLES) {
            entry = OPEN_HANDLES.get(handle);
        }
        if (entry == null || data == null || data.length == 0) {
            return -1;
        }
        if (entry.outEndpoint != null) {
            return entry.connection.bulkTransfer(entry.outEndpoint, data, data.length, 250);
        }
        // Fallback: HID class SET_REPORT (Output report type = 0x02, unnumbered report ID 0).
        // `data` is already the pure 64-byte USB output payload.
        int transferred = entry.connection.controlTransfer(
            0x21,
            0x09,
            0x0200,
            entry.usbInterface.getId(),
            data,
            data.length,
            250
        );
        // An input-only receiver can reject SET_REPORT without disconnecting.
        return transferred >= 0 ? transferred : -2;
    }

    public static void closeDevice(int handle) {
        OpenHidHandle entry;
        synchronized (OPEN_HANDLES) {
            entry = OPEN_HANDLES.remove(handle);
        }
        if (entry == null) {
            return;
        }
        try {
            entry.connection.releaseInterface(entry.usbInterface);
        } catch (Throwable ignored) {
        }
        try {
            entry.connection.close();
        } catch (Throwable ignored) {
        }
    }

    private static UsbEndpoint findEndpoint(UsbInterface iface, int direction) {
        for (int i = 0; i < iface.getEndpointCount(); i++) {
            UsbEndpoint ep = iface.getEndpoint(i);
            int type = ep.getType();
            if (type != UsbConstants.USB_ENDPOINT_XFER_INT && type != UsbConstants.USB_ENDPOINT_XFER_BULK) {
                continue;
            }
            if (ep.getDirection() == direction) {
                return ep;
            }
        }
        return null;
    }

    private static List<UsbInterface> collectCandidateInterfaces(UsbDevice device) {
        List<UsbInterface> hidInterfaces = new ArrayList<>();
        for (int i = 0; i < device.getInterfaceCount(); i++) {
            UsbInterface iface = device.getInterface(i);
            if (iface.getInterfaceClass() == UsbConstants.USB_CLASS_HID
                && findEndpoint(iface, UsbConstants.USB_DIR_IN) != null) {
                hidInterfaces.add(iface);
            }
        }
        if (!hidInterfaces.isEmpty()) {
            return hidInterfaces;
        }
        // Never fall back to CDC/MSC interface 0 on SlimeNRF devices (e.g. UF2 bootloaders).
        if (device.getVendorId() != SLIMENRF_VID && device.getInterfaceCount() > 0) {
            UsbInterface iface0 = device.getInterface(0);
            if (findEndpoint(iface0, UsbConstants.USB_DIR_IN) != null) {
                hidInterfaces.add(iface0);
            }
        }
        return hidInterfaces;
    }

    private static ClaimedInterface claimTrackingInterface(
        UsbDevice device,
        UsbDeviceConnection connection,
        List<UsbInterface> candidates
    ) {
        if (device.getVendorId() != SLIMENRF_VID) {
            UsbInterface first = candidates.get(0);
            return connection.claimInterface(first, true)
                ? new ClaimedInterface(first, false)
                : null;
        }
        byte[] descBuf = new byte[256];
        UsbInterface fallback = null;
        int fallbackUsagePage = -1;
        UsbInterface dataPageFallback = null;
        UsbInterface consolePageFallback = null;
        for (UsbInterface iface : candidates) {
            if (!connection.claimInterface(iface, true)) {
                continue;
            }
            int descLen = connection.controlTransfer(
                0x81,
                0x06,
                0x2200,
                iface.getId(),
                descBuf,
                descBuf.length,
                250
            );
            int usagePage = descLen > 0 ? parseTopLevelUsagePage(descBuf, descLen) : -1;
            if (usagePage == SLIMENRF_MAIN_USAGE_PAGE) {
                return new ClaimedInterface(iface, false);
            }
            if (usagePage == SLIMENRF_DATA_COLLECT_USAGE_PAGE) {
                if (dataPageFallback == null) {
                    dataPageFallback = iface;
                }
            } else if (usagePage == SLIMENRF_CONSOLE_USAGE_PAGE) {
                if (consolePageFallback == null) {
                    consolePageFallback = iface;
                }
            } else if (fallback == null) {
                fallback = iface;
                fallbackUsagePage = usagePage;
            }
            try {
                connection.releaseInterface(iface);
            } catch (Throwable ignored) {
            }
        }
        UsbInterface chosen;
        boolean nonDefaultUsagePage;
        if (fallback != null) {
            chosen = fallback;
            nonDefaultUsagePage = fallbackUsagePage > 0;
        } else if (dataPageFallback != null) {
            chosen = dataPageFallback;
            nonDefaultUsagePage = true;
        } else {
            chosen = consolePageFallback;
            nonDefaultUsagePage = true;
        }
        if (chosen != null && connection.claimInterface(chosen, true)) {
            return new ClaimedInterface(chosen, nonDefaultUsagePage);
        }
        return null;
    }

    private static void ensurePermissionReceiver(Context app) {
        if (receiverRegistered) {
            return;
        }
        receiverRegistered = true;
        BroadcastReceiver receiver = new BroadcastReceiver() {
            @Override
            public void onReceive(Context context, Intent intent) {
                if (intent == null || !ACTION_USB_PERMISSION.equals(intent.getAction())) {
                    return;
                }
                boolean granted = intent.getBooleanExtra(UsbManager.EXTRA_PERMISSION_GRANTED, false);
                Log.i(TAG, "USB OTG permission response: granted=" + granted);
            }
        };
        IntentFilter filter = new IntentFilter(ACTION_USB_PERMISSION);
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                app.registerReceiver(receiver, filter, Context.RECEIVER_NOT_EXPORTED);
            } else {
                app.registerReceiver(receiver, filter);
            }
        } catch (Throwable error) {
            Log.w(TAG, "Unable to register USB OTG permission receiver", error);
        }
    }

    private static String sanitizeField(String value) {
        if (value == null) {
            return "";
        }
        return value.replace('\t', ' ').replace('\n', ' ').replace('\r', ' ');
    }
}

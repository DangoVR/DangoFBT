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
    private static final int SLIMENRF_DIRECT_TRACKER_PID = 0x7692;
    private static final int GESTURES_D2XX_VID = 0x4E76;
    private static final int GESTURES_D2XX_PID_BASE = 0xD200;
    private static final int GESTURES_D2XX_PID_MASK = 0xFF00;
    private static final String CONSOLE_INTERFACE_NAME = "SlimeNRF Console";

    private static final long PRESENCE_CHECK_INTERVAL_MS = 100L;

    private static final class OpenHidHandle {
        final String deviceName;
        final UsbManager manager;
        final UsbDeviceConnection connection;
        final UsbInterface usbInterface;
        final UsbEndpoint inEndpoint;
        final UsbEndpoint outEndpoint;
        long lastPresenceCheckMs;

        OpenHidHandle(
            String deviceName,
            UsbManager manager,
            UsbDeviceConnection connection,
            UsbInterface usbInterface,
            UsbEndpoint inEndpoint,
            UsbEndpoint outEndpoint
        ) {
            this.deviceName = deviceName;
            this.manager = manager;
            this.connection = connection;
            this.usbInterface = usbInterface;
            this.inEndpoint = inEndpoint;
            this.outEndpoint = outEndpoint;
            this.lastPresenceCheckMs = SystemClock.elapsedRealtime();
        }
    }

    private static final AtomicInteger NEXT_HANDLE = new AtomicInteger(1);
    private static final Map<Integer, OpenHidHandle> OPEN_HANDLES = new HashMap<>();
    private static final Set<String> REQUESTED_PERMISSIONS = new HashSet<>();
    private static boolean receiverRegistered = false;

    private UsbOtgBridge() {}

    public static boolean isSupportedHid(int vid, int pid, boolean trackersOverHid) {
        boolean isReceiver = (vid == SLIMENRF_VID && pid == SLIMENRF_RECEIVER_PID)
            || (vid == GESTURES_D2XX_VID && (pid & GESTURES_D2XX_PID_MASK) == GESTURES_D2XX_PID_BASE);
        boolean isDirectTracker = trackersOverHid && vid == SLIMENRF_VID && pid == SLIMENRF_DIRECT_TRACKER_PID;
        return isReceiver || isDirectTracker;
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
            if (!isSupportedHid(vid, pid, trackersOverHid)) {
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
            String product = sanitizeField(device.getProductName());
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
        UsbInterface chosen = selectHidInterface(device);
        if (chosen == null) {
            return -1;
        }
        UsbEndpoint inEp = null;
        UsbEndpoint outEp = null;
        for (int i = 0; i < chosen.getEndpointCount(); i++) {
            UsbEndpoint ep = chosen.getEndpoint(i);
            int type = ep.getType();
            if (type != UsbConstants.USB_ENDPOINT_XFER_INT && type != UsbConstants.USB_ENDPOINT_XFER_BULK) {
                continue;
            }
            if (ep.getDirection() == UsbConstants.USB_DIR_IN && inEp == null) {
                inEp = ep;
            } else if (ep.getDirection() == UsbConstants.USB_DIR_OUT && outEp == null) {
                outEp = ep;
            }
        }
        if (inEp == null) {
            return -1;
        }
        UsbDeviceConnection connection = manager.openDevice(device);
        if (connection == null) {
            return -1;
        }
        if (!connection.claimInterface(chosen, true)) {
            connection.close();
            return -1;
        }
        int handle = NEXT_HANDLE.getAndIncrement();
        synchronized (OPEN_HANDLES) {
            OPEN_HANDLES.put(handle, new OpenHidHandle(deviceName, manager, connection, chosen, inEp, outEp));
        }
        return handle;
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

    private static UsbInterface selectHidInterface(UsbDevice device) {
        UsbInterface best = null;
        int bestTier = Integer.MAX_VALUE;
        int bestId = Integer.MAX_VALUE;

        for (int i = 0; i < device.getInterfaceCount(); i++) {
            UsbInterface iface = device.getInterface(i);
            if (iface.getInterfaceClass() != UsbConstants.USB_CLASS_HID) {
                continue;
            }
            boolean hasIn = false;
            boolean hasOut = false;
            for (int e = 0; e < iface.getEndpointCount(); e++) {
                UsbEndpoint ep = iface.getEndpoint(e);
                int type = ep.getType();
                if (type != UsbConstants.USB_ENDPOINT_XFER_INT
                    && type != UsbConstants.USB_ENDPOINT_XFER_BULK) {
                    continue;
                }
                if (ep.getDirection() == UsbConstants.USB_DIR_IN) {
                    hasIn = true;
                } else if (ep.getDirection() == UsbConstants.USB_DIR_OUT) {
                    hasOut = true;
                }
            }
            boolean isConsole = CONSOLE_INTERFACE_NAME.equals(iface.getName());
            int tier;
            if (!isConsole && hasIn && hasOut) {
                tier = 0;
            } else if (!isConsole && hasIn) {
                tier = 1;
            } else if (!isConsole) {
                tier = 2;
            } else if (hasIn && hasOut) {
                tier = 3;
            } else {
                tier = 4;
            }
            int id = iface.getId();
            if (best == null || tier < bestTier || (tier == bestTier && id < bestId)) {
                best = iface;
                bestTier = tier;
                bestId = id;
            }
        }
        if (best != null) {
            return best;
        }
        return device.getInterfaceCount() > 0 ? device.getInterface(0) : null;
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

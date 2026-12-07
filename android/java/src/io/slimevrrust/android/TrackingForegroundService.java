package io.slimevrrust.android;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.net.wifi.WifiManager;
import android.os.Build;
import android.os.IBinder;
import android.os.PowerManager;
import android.util.Log;

/**
 * Same-process foreground service keeping the Rust tracking server active in
 * background while holding CPU partial wake and Wi-Fi multicast locks.
 */
public final class TrackingForegroundService extends Service {
    private static final String TAG = "SlimeVRService";
    private static final String CHANNEL_ID = "slimevr_tracking";
    private static final int NOTIFICATION_ID = 0x534C5652;
    private static final String ACTION_START = "io.slimevrrust.android.ACTION_START_TRACKING";
    private static final String ACTION_STOP = "io.slimevrrust.android.ACTION_STOP_TRACKING";

    private static volatile boolean running = false;

    private PowerManager.WakeLock wakeLock;
    private WifiManager.MulticastLock multicastLock;

    public static boolean isRunning() {
        return running;
    }

    public static boolean start(Context context) {
        if (context == null) {
            return false;
        }
        Context app = context.getApplicationContext();
        Intent intent = new Intent(app, TrackingForegroundService.class);
        intent.setAction(ACTION_START);
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                app.startForegroundService(intent);
            } else {
                app.startService(intent);
            }
            return true;
        } catch (Throwable error) {
            Log.w(TAG, "Failed to start tracking foreground service", error);
            return false;
        }
    }

    public static void stop(Context context) {
        if (context == null) {
            return;
        }
        Context app = context.getApplicationContext();
        try {
            app.stopService(new Intent(app, TrackingForegroundService.class));
        } catch (Throwable error) {
            Log.w(TAG, "Failed to stop tracking foreground service", error);
        }
    }

    @Override
    public void onCreate() {
        super.onCreate();
        ensureNotificationChannel();
        acquireLocks();
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent != null && ACTION_STOP.equals(intent.getAction())) {
            stopSelf();
            return START_NOT_STICKY;
        }
        try {
            Notification notification = buildNotification();
            if (Build.VERSION.SDK_INT >= 34) {
                startForeground(
                    NOTIFICATION_ID,
                    notification,
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
                );
            } else {
                startForeground(NOTIFICATION_ID, notification);
            }
            running = true;
        } catch (Throwable error) {
            Log.w(TAG, "Failed to promote tracking service to foreground", error);
        }
        return START_STICKY;
    }

    @Override
    public void onDestroy() {
        running = false;
        releaseLocks();
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    private void ensureNotificationChannel() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            return;
        }
        NotificationManager manager = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
        if (manager == null || manager.getNotificationChannel(CHANNEL_ID) != null) {
            return;
        }
        NotificationChannel channel = new NotificationChannel(
            CHANNEL_ID,
            "SlimeVR Tracking",
            NotificationManager.IMPORTANCE_LOW
        );
        channel.setDescription("Keeps SlimeVR tracker networking and solver running in the background.");
        channel.setShowBadge(false);
        manager.createNotificationChannel(channel);
    }

    private Notification buildNotification() {
        Notification.Builder builder = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
            ? new Notification.Builder(this, CHANNEL_ID)
            : new Notification.Builder(this);
        int smallIcon = getApplicationInfo().icon;
        if (smallIcon == 0) {
            smallIcon = android.R.drawable.stat_sys_data_bluetooth;
        }
        builder
            .setSmallIcon(smallIcon)
            .setContentTitle("SlimeVR-Rust")
            .setContentText("Tracking service active")
            .setOngoing(true);
        Intent launch = getPackageManager().getLaunchIntentForPackage(getPackageName());
        if (launch != null) {
            launch.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
            int pendingFlags = PendingIntent.FLAG_UPDATE_CURRENT;
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                pendingFlags |= PendingIntent.FLAG_IMMUTABLE;
            }
            PendingIntent pending = PendingIntent.getActivity(this, 0, launch, pendingFlags);
            builder.setContentIntent(pending);
        }
        return builder.build();
    }

    private void acquireLocks() {
        try {
            PowerManager pm = (PowerManager) getSystemService(Context.POWER_SERVICE);
            if (pm != null && wakeLock == null) {
                PowerManager.WakeLock lock = pm.newWakeLock(
                    PowerManager.PARTIAL_WAKE_LOCK,
                    "SlimeVR-Rust:Tracking"
                );
                lock.setReferenceCounted(false);
                lock.acquire();
                wakeLock = lock;
            }
        } catch (Throwable error) {
            Log.w(TAG, "Unable to acquire partial wake lock", error);
        }
        try {
            WifiManager wm = (WifiManager) getApplicationContext().getSystemService(Context.WIFI_SERVICE);
            if (wm != null && multicastLock == null) {
                WifiManager.MulticastLock lock = wm.createMulticastLock("SlimeVR-Rust:Multicast");
                lock.setReferenceCounted(false);
                lock.acquire();
                multicastLock = lock;
            }
        } catch (Throwable error) {
            Log.w(TAG, "Unable to acquire Wi-Fi multicast lock", error);
        }
    }

    private void releaseLocks() {
        if (wakeLock != null) {
            try {
                if (wakeLock.isHeld()) {
                    wakeLock.release();
                }
            } catch (Throwable ignored) {
            }
            wakeLock = null;
        }
        if (multicastLock != null) {
            try {
                if (multicastLock.isHeld()) {
                    multicastLock.release();
                }
            } catch (Throwable ignored) {
            }
            multicastLock = null;
        }
    }
}

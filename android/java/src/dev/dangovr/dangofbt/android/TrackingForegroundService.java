package dev.dangovr.dangofbt.android;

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
import android.os.Process;
import android.util.Log;

import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Same-process foreground service keeping the Rust tracking server active in
 * background while holding CPU partial wake and Wi-Fi multicast locks.
 *
 * Shows an ongoing notification with the live connected tracker count and an
 * Exit action that shuts down the Rust runtime and terminates the process.
 */
public final class TrackingForegroundService extends Service {
    private static final String TAG = "DangoFBTService";
    private static final String CHANNEL_ID = "dangofbt_tracking";
    private static final int NOTIFICATION_ID = 0x44474642;
    private static final int REQUEST_OPEN_APP = 0;
    private static final int REQUEST_EXIT_APP = 1;

    private static final String ACTION_START = "dev.dangovr.dangofbt.android.ACTION_START_TRACKING";
    private static final String ACTION_UPDATE = "dev.dangovr.dangofbt.android.ACTION_UPDATE_TRACKING";
    private static final String ACTION_STOP = "dev.dangovr.dangofbt.android.ACTION_STOP_TRACKING";
    private static final String ACTION_EXIT = "dev.dangovr.dangofbt.android.ACTION_EXIT_APP";

    private static volatile boolean running = false;
    private static volatile boolean nativeExitHookRegistered = false;
    private static volatile int connectedTrackerCount = 0;
    private static volatile String notificationTitle = "DangoFBT";
    private static volatile String notificationBody = "Tracking service active";
    private static volatile String exitActionLabel = "Exit";
    private static final AtomicBoolean exiting = new AtomicBoolean(false);

    private PowerManager.WakeLock wakeLock;
    private WifiManager.MulticastLock multicastLock;

    /** Registered from Rust via JNI RegisterNatives to cleanly flush & stop the server. */
    private static native void nativeRequestShutdown();

    public static void markNativeHookRegistered() {
        nativeExitHookRegistered = true;
    }

    public static boolean isRunning() {
        return running;
    }

    public static boolean start(Context context) {
        if (context == null) {
            return false;
        }
        exiting.set(false);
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

    public static void updateStatus(
        Context context,
        int connectedCount,
        String title,
        String body,
        String exitLabel
    ) {
        connectedTrackerCount = Math.max(0, connectedCount);
        if (title != null && !title.trim().isEmpty()) {
            notificationTitle = title;
        }
        if (body != null && !body.trim().isEmpty()) {
            notificationBody = body;
        }
        if (exitLabel != null && !exitLabel.trim().isEmpty()) {
            exitActionLabel = exitLabel;
        }
        if (context == null || exiting.get()) {
            return;
        }
        Context app = context.getApplicationContext();
        if (!running) {
            start(app);
            return;
        }
        try {
            Intent intent = new Intent(app, TrackingForegroundService.class);
            intent.setAction(ACTION_UPDATE);
            app.startService(intent);
        } catch (Throwable error) {
            // Fall back to direct notification refresh if background startService is restricted.
            try {
                NotificationManager manager = (NotificationManager) app.getSystemService(Context.NOTIFICATION_SERVICE);
                if (manager != null) {
                    manager.notify(NOTIFICATION_ID, buildNotificationFor(app));
                }
            } catch (Throwable ignored) {
                Log.w(TAG, "Failed to refresh tracking notification", error);
            }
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
        ensureNotificationChannel(this);
        acquireLocks();
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        String action = intent != null ? intent.getAction() : ACTION_START;
        if (ACTION_EXIT.equals(action)) {
            performCleanExit();
            return START_NOT_STICKY;
        }
        if (ACTION_STOP.equals(action)) {
            stopForegroundCompat();
            stopSelf();
            return START_NOT_STICKY;
        }
        if (ACTION_UPDATE.equals(action) && running) {
            refreshNotification();
            return START_NOT_STICKY;
        }
        promoteToForeground();
        return START_NOT_STICKY;
    }

    @Override
    public void onTaskRemoved(Intent rootIntent) {
        super.onTaskRemoved(rootIntent);
        // When no trackers are connected, swiping the app away cleanly shuts down the server
        // and releases wake/multicast locks so the phone does not drain battery in the background.
        if (connectedTrackerCount <= 0) {
            Log.i(TAG, "App task removed with 0 connected trackers; exiting cleanly.");
            performCleanExit();
        }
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

    private void promoteToForeground() {
        try {
            Notification notification = buildNotificationFor(this);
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
    }

    private void refreshNotification() {
        try {
            NotificationManager manager = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
            if (manager != null) {
                ensureNotificationChannel(this);
                manager.notify(NOTIFICATION_ID, buildNotificationFor(this));
            }
        } catch (Throwable error) {
            Log.w(TAG, "Failed to update tracking notification", error);
        }
    }

    private void stopForegroundCompat() {
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
                stopForeground(STOP_FOREGROUND_REMOVE);
            } else {
                stopForeground(true);
            }
        } catch (Throwable ignored) {
        }
        try {
            NotificationManager manager = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
            if (manager != null) {
                manager.cancel(NOTIFICATION_ID);
            }
        } catch (Throwable ignored) {
        }
    }

    private void performCleanExit() {
        if (!exiting.compareAndSet(false, true)) {
            return;
        }
        running = false;
        stopForegroundCompat();
        releaseLocks();
        stopSelf();

        Thread shutdownThread = new Thread(() -> {
            if (nativeExitHookRegistered) {
                try {
                    nativeRequestShutdown();
                } catch (Throwable error) {
                    Log.w(TAG, "Native runtime shutdown failed during exit", error);
                }
            }
            try {
                Process.killProcess(Process.myPid());
            } finally {
                System.exit(0);
            }
        }, "dangofbt-android-exit");
        shutdownThread.setDaemon(true);
        shutdownThread.start();
    }

    private static void ensureNotificationChannel(Context context) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            return;
        }
        NotificationManager manager = (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (manager == null || manager.getNotificationChannel(CHANNEL_ID) != null) {
            return;
        }
        NotificationChannel channel = new NotificationChannel(
            CHANNEL_ID,
            "DangoFBT Tracking",
            NotificationManager.IMPORTANCE_LOW
        );
        channel.setDescription("Shows connected trackers and keeps background tracking running.");
        channel.setShowBadge(false);
        manager.createNotificationChannel(channel);
    }

    private static Notification buildNotificationFor(Context context) {
        ensureNotificationChannel(context);
        Notification.Builder builder = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
            ? new Notification.Builder(context, CHANNEL_ID)
            : new Notification.Builder(context);
        int smallIcon = context.getApplicationInfo().icon;
        if (smallIcon == 0) {
            smallIcon = android.R.drawable.stat_sys_data_bluetooth;
        }
        builder
            .setSmallIcon(smallIcon)
            .setContentTitle(notificationTitle)
            .setContentText(notificationBody)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setCategory(Notification.CATEGORY_SERVICE);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
            builder.setVisibility(Notification.VISIBILITY_PUBLIC);
        }
        if (Build.VERSION.SDK_INT >= 31) {
            builder.setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE);
        }

        int pendingFlags = PendingIntent.FLAG_UPDATE_CURRENT;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            pendingFlags |= PendingIntent.FLAG_IMMUTABLE;
        }

        Intent launch = context.getPackageManager().getLaunchIntentForPackage(context.getPackageName());
        if (launch != null) {
            launch.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
            PendingIntent openPending = PendingIntent.getActivity(context, REQUEST_OPEN_APP, launch, pendingFlags);
            builder.setContentIntent(openPending);
        }

        Intent exitIntent = new Intent(context, TrackingForegroundService.class);
        exitIntent.setAction(ACTION_EXIT);
        PendingIntent exitPending = PendingIntent.getService(context, REQUEST_EXIT_APP, exitIntent, pendingFlags);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            builder.addAction(new Notification.Action.Builder(null, exitActionLabel, exitPending).build());
        } else {
            builder.addAction(0, exitActionLabel, exitPending);
        }

        return builder.build();
    }

    private void acquireLocks() {
        try {
            PowerManager pm = (PowerManager) getSystemService(Context.POWER_SERVICE);
            if (pm != null && wakeLock == null) {
                PowerManager.WakeLock lock = pm.newWakeLock(
                    PowerManager.PARTIAL_WAKE_LOCK,
                    "DangoFBT:Tracking"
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
                WifiManager.MulticastLock lock = wm.createMulticastLock("DangoFBT:Multicast");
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

package io.slimevrrust.android;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.os.SystemClock;
import android.view.Choreographer;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewParent;

import java.nio.ByteBuffer;

/**
 * Native Android view presenting SlimeVR 3D skeleton and IMU previews with
 * touch orbit, two-finger pinch zoom/pan, double-tap camera reset, and
 * Choreographer-paced demand rendering.
 */
public final class ViewportCanvasView extends View {
    private static final long TICK_INTERVAL_MS = 33L;
    private static final long DOUBLE_TAP_WINDOW_MS = 300L;

    private long nativeHandle;
    private Bitmap bitmap;
    private final Paint paint = new Paint(Paint.FILTER_BITMAP_FLAG);
    private final RectF dstRect = new RectF();
    private boolean attached = false;
    private long lastTickMs = 0L;

    private boolean trackingSingle = false;
    private boolean trackingMulti = false;
    private float lastX = 0f;
    private float lastY = 0f;
    private float downX = 0f;
    private float downY = 0f;
    private boolean movedSinceDown = false;
    private long lastTapUpMs = 0L;
    private float lastTapUpX = 0f;
    private float lastTapUpY = 0f;
    private float lastPinchDist = 0f;
    private float lastMidX = 0f;
    private float lastMidY = 0f;

    private final Choreographer.FrameCallback frameCallback = new Choreographer.FrameCallback() {
        @Override
        public void doFrame(long frameTimeNanos) {
            if (!attached || nativeHandle == 0L) {
                return;
            }
            long now = SystemClock.uptimeMillis();
            if (now - lastTickMs >= TICK_INTERVAL_MS) {
                lastTickMs = now;
                int w = getWidth();
                int h = getHeight();
                if (w > 0 && h > 0) {
                    float density = getResources().getDisplayMetrics().density;
                    nativeOnTick(nativeHandle, w, h, density > 0f ? density : 1f);
                }
            }
            Choreographer.getInstance().postFrameCallback(this);
        }
    };

    public ViewportCanvasView(Context context, long nativeHandle) {
        super(context);
        this.nativeHandle = nativeHandle;
        setContentDescription("3D tracking preview");
        setClickable(true);
        setFocusable(true);
    }

    public void updateRgbaFrame(byte[] rgba, int width, int height) {
        if (rgba == null || width <= 0 || height <= 0 || rgba.length < width * height * 4) {
            return;
        }
        if (bitmap == null || bitmap.getWidth() != width || bitmap.getHeight() != height) {
            if (bitmap != null) {
                bitmap.recycle();
            }
            bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        }
        bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(rgba, 0, width * height * 4));
        invalidate();
    }

    public void clearFrame() {
        if (bitmap != null) {
            bitmap.recycle();
            bitmap = null;
            invalidate();
        }
    }

    public void requestImmediateTick() {
        if (!attached || nativeHandle == 0L) {
            return;
        }
        lastTickMs = 0L;
        int w = getWidth();
        int h = getHeight();
        if (w > 0 && h > 0) {
            float density = getResources().getDisplayMetrics().density;
            nativeOnTick(nativeHandle, w, h, density > 0f ? density : 1f);
        }
    }

    public void detachNative() {
        attached = false;
        nativeHandle = 0L;
        Choreographer.getInstance().removeFrameCallback(frameCallback);
        clearFrame();
    }

    @Override
    protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        attached = true;
        lastTickMs = 0L;
        if (nativeHandle != 0L) {
            nativeOnAttachChanged(nativeHandle, true);
            Choreographer.getInstance().postFrameCallback(frameCallback);
        }
    }

    @Override
    protected void onDetachedFromWindow() {
        attached = false;
        Choreographer.getInstance().removeFrameCallback(frameCallback);
        if (nativeHandle != 0L) {
            nativeOnAttachChanged(nativeHandle, false);
        }
        super.onDetachedFromWindow();
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldw, int oldh) {
        super.onSizeChanged(w, h, oldw, oldh);
        if (attached && nativeHandle != 0L && w > 0 && h > 0) {
            lastTickMs = 0L;
            float density = getResources().getDisplayMetrics().density;
            nativeOnTick(nativeHandle, w, h, density > 0f ? density : 1f);
        }
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        if (bitmap == null || bitmap.isRecycled()) {
            return;
        }
        int vw = getWidth();
        int vh = getHeight();
        if (vw <= 0 || vh <= 0) {
            return;
        }
        dstRect.set(0f, 0f, vw, vh);
        canvas.drawBitmap(bitmap, null, dstRect, paint);
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        if (nativeHandle == 0L) {
            return super.onTouchEvent(event);
        }
        float density = Math.max(1f, getResources().getDisplayMetrics().density);
        float heightDp = Math.max(1f, getHeight() / density);
        float tapSlopPx = 18f * density;

        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN: {
                requestParentNoIntercept(true);
                trackingSingle = true;
                trackingMulti = false;
                lastX = event.getX();
                lastY = event.getY();
                downX = lastX;
                downY = lastY;
                movedSinceDown = false;
                return true;
            }
            case MotionEvent.ACTION_POINTER_DOWN: {
                if (event.getPointerCount() >= 2) {
                    requestParentNoIntercept(true);
                    trackingSingle = false;
                    trackingMulti = true;
                    movedSinceDown = true;
                    lastPinchDist = spacing(event);
                    lastMidX = midpointX(event);
                    lastMidY = midpointY(event);
                }
                return true;
            }
            case MotionEvent.ACTION_MOVE: {
                if (trackingMulti && event.getPointerCount() >= 2) {
                    float dist = spacing(event);
                    float midX = midpointX(event);
                    float midY = midpointY(event);
                    float distDeltaDp = (dist - lastPinchDist) / density;
                    if (Math.abs(distDeltaDp) > 0.25f) {
                        nativeOnZoom(nativeHandle, distDeltaDp * 2.2f);
                    }
                    float dxDp = (midX - lastMidX) / density;
                    float dyDp = (midY - lastMidY) / density;
                    if (Math.abs(dxDp) > 0.1f || Math.abs(dyDp) > 0.1f) {
                        nativeOnPan(nativeHandle, dxDp, dyDp, heightDp);
                    }
                    lastPinchDist = dist;
                    lastMidX = midX;
                    lastMidY = midY;
                    requestImmediateTick();
                    return true;
                }
                if (trackingSingle && event.getPointerCount() == 1) {
                    float x = event.getX();
                    float y = event.getY();
                    if (Math.hypot(x - downX, y - downY) > tapSlopPx) {
                        movedSinceDown = true;
                    }
                    float dxDp = (x - lastX) / density;
                    float dyDp = (y - lastY) / density;
                    lastX = x;
                    lastY = y;
                    if (Math.abs(dxDp) > 0.1f || Math.abs(dyDp) > 0.1f) {
                        nativeOnOrbit(nativeHandle, dxDp, dyDp, heightDp);
                        requestImmediateTick();
                    }
                    return true;
                }
                return true;
            }
            case MotionEvent.ACTION_POINTER_UP: {
                if (event.getPointerCount() <= 2) {
                    trackingMulti = false;
                    int remaining = event.getActionIndex() == 0 ? 1 : 0;
                    if (remaining < event.getPointerCount()) {
                        trackingSingle = true;
                        lastX = event.getX(remaining);
                        lastY = event.getY(remaining);
                    }
                }
                return true;
            }
            case MotionEvent.ACTION_UP: {
                requestParentNoIntercept(false);
                if (trackingSingle && !movedSinceDown) {
                    long now = SystemClock.uptimeMillis();
                    float x = event.getX();
                    float y = event.getY();
                    if (now - lastTapUpMs <= DOUBLE_TAP_WINDOW_MS
                        && Math.hypot(x - lastTapUpX, y - lastTapUpY) <= tapSlopPx * 2f) {
                        lastTapUpMs = 0L;
                        nativeOnResetCamera(nativeHandle);
                        requestImmediateTick();
                    } else {
                        lastTapUpMs = now;
                        lastTapUpX = x;
                        lastTapUpY = y;
                    }
                }
                trackingSingle = false;
                trackingMulti = false;
                return true;
            }
            case MotionEvent.ACTION_CANCEL: {
                requestParentNoIntercept(false);
                trackingSingle = false;
                trackingMulti = false;
                return true;
            }
            default:
                return super.onTouchEvent(event);
        }
    }

    private void requestParentNoIntercept(boolean disallow) {
        ViewParent parent = getParent();
        if (parent != null) {
            parent.requestDisallowInterceptTouchEvent(disallow);
        }
    }

    private static float spacing(MotionEvent event) {
        float dx = event.getX(0) - event.getX(1);
        float dy = event.getY(0) - event.getY(1);
        return (float) Math.hypot(dx, dy);
    }

    private static float midpointX(MotionEvent event) {
        return 0.5f * (event.getX(0) + event.getX(1));
    }

    private static float midpointY(MotionEvent event) {
        return 0.5f * (event.getY(0) + event.getY(1));
    }

    private static native void nativeOnTick(long handle, int widthPx, int heightPx, float density);
    private static native void nativeOnAttachChanged(long handle, boolean attached);
    private static native void nativeOnOrbit(long handle, float dxDp, float dyDp, float heightDp);
    private static native void nativeOnPan(long handle, float dxDp, float dyDp, float heightDp);
    private static native void nativeOnZoom(long handle, float deltaDp);
    private static native void nativeOnResetCamera(long handle);
}

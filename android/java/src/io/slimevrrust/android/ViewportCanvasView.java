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
    private static final float MIN_PINCH_SPAN_DP = 16f;
    private static final float ORBIT_SLOP_DP = 3f;
    private static final float PINCH_SLOP_DP = 3f;
    private static final float PAN_SLOP_DP = 8f;
    private static final float MIN_FRAME_PINCH_RATIO = 0.5f;
    private static final float MAX_FRAME_PINCH_RATIO = 2.0f;

    private long nativeHandle;
    private Bitmap bitmap;
    private final Paint paint = new Paint(Paint.FILTER_BITMAP_FLAG);
    private final RectF dstRect = new RectF();
    private boolean attached = false;
    private long lastTickMs = 0L;

    private boolean trackingSingle = false;
    private boolean orbitActive = false;
    private boolean trackingMulti = false;
    private int singlePointerId = MotionEvent.INVALID_POINTER_ID;
    private int multiPointerId0 = MotionEvent.INVALID_POINTER_ID;
    private int multiPointerId1 = MotionEvent.INVALID_POINTER_ID;
    private float lastX = 0f;
    private float lastY = 0f;
    private float downX = 0f;
    private float downY = 0f;
    private boolean movedSinceDown = false;
    private long lastTapUpMs = 0L;
    private float lastTapUpX = 0f;
    private float lastTapUpY = 0f;
    private float lastPinchDist = 0f;
    private float pinchStartDist = 0f;
    private float prevEventSpan = 0f;
    private boolean pinchActive = false;
    private float lastMidX = 0f;
    private float lastMidY = 0f;
    private float prevEventMidX = 0f;
    private float prevEventMidY = 0f;
    private float panAccumX = 0f;
    private float panAccumY = 0f;
    private boolean panActive = false;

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
                clearMultiTouch();
                trackingSingle = true;
                orbitActive = false;
                singlePointerId = event.getPointerId(0);
                lastX = event.getX(0);
                lastY = event.getY(0);
                downX = lastX;
                downY = lastY;
                movedSinceDown = false;
                return true;
            }
            case MotionEvent.ACTION_POINTER_DOWN: {
                if (event.getPointerCount() >= 2) {
                    requestParentNoIntercept(true);
                    trackingSingle = false;
                    orbitActive = false;
                    singlePointerId = MotionEvent.INVALID_POINTER_ID;
                    movedSinceDown = true;
                    if (!trackingMulti) {
                        beginMultiTouch(event, 0, 1);
                    }
                }
                return true;
            }
            case MotionEvent.ACTION_MOVE: {
                if (trackingMulti && event.getPointerCount() >= 2) {
                    int idx0 = event.findPointerIndex(multiPointerId0);
                    int idx1 = event.findPointerIndex(multiPointerId1);
                    if (idx0 < 0 || idx1 < 0) {
                        beginMultiTouch(event, 0, 1);
                        return true;
                    }
                    float dist = spacing(event, idx0, idx1);
                    float midX = midpointX(event, idx0, idx1);
                    float midY = midpointY(event, idx0, idx1);
                    float minSpanPx = MIN_PINCH_SPAN_DP * density;
                    float pinchSlopPx = PINCH_SLOP_DP * density;
                    float panSlopPx = PAN_SLOP_DP * density;
                    float spanStepPx = Math.abs(dist - prevEventSpan);
                    float stepMidDx = midX - prevEventMidX;
                    float stepMidDy = midY - prevEventMidY;
                    float midStepPx = (float) Math.hypot(stepMidDx, stepMidDy);
                    prevEventSpan = dist;
                    prevEventMidX = midX;
                    prevEventMidY = midY;

                    boolean changed = false;

                    if (dist >= minSpanPx) {
                        if (lastPinchDist < minSpanPx) {
                            lastPinchDist = dist;
                            pinchStartDist = dist;
                        } else {
                            if (!pinchActive && Math.abs(dist - pinchStartDist) >= pinchSlopPx) {
                                pinchActive = true;
                            }
                            if (pinchActive) {
                                float spanRatio = dist / lastPinchDist;
                                spanRatio = Math.max(
                                    MIN_FRAME_PINCH_RATIO,
                                    Math.min(MAX_FRAME_PINCH_RATIO, spanRatio)
                                );
                                if (Math.abs(spanRatio - 1f) > 1e-4f) {
                                    nativeOnPinch(nativeHandle, spanRatio);
                                    lastPinchDist = dist;
                                    changed = true;
                                }
                            }
                        }
                    }

                    if (!panActive) {
                        if (midStepPx > spanStepPx * 0.75f) {
                            panAccumX += stepMidDx;
                            panAccumY += stepMidDy;
                        } else if (spanStepPx > 1.5f * density) {
                            panAccumX = 0f;
                            panAccumY = 0f;
                        }
                        lastMidX = midX;
                        lastMidY = midY;
                        if (Math.hypot(panAccumX, panAccumY) >= panSlopPx) {
                            panActive = true;
                        }
                    } else {
                        float dxDp = (midX - lastMidX) / density;
                        float dyDp = (midY - lastMidY) / density;
                        if (Math.abs(dxDp) > 0.05f || Math.abs(dyDp) > 0.05f) {
                            nativeOnPan(nativeHandle, dxDp, dyDp, heightDp);
                            lastMidX = midX;
                            lastMidY = midY;
                            changed = true;
                        }
                    }

                    if (changed) {
                        requestImmediateTick();
                    }
                    return true;
                }
                if (trackingSingle && event.getPointerCount() == 1) {
                    int idx = event.findPointerIndex(singlePointerId);
                    if (idx < 0) {
                        singlePointerId = event.getPointerId(0);
                        lastX = event.getX(0);
                        lastY = event.getY(0);
                        return true;
                    }
                    float x = event.getX(idx);
                    float y = event.getY(idx);
                    double travelPx = Math.hypot(x - downX, y - downY);
                    if (travelPx > tapSlopPx) {
                        movedSinceDown = true;
                    }
                    if (!orbitActive) {
                        if (travelPx < ORBIT_SLOP_DP * density) {
                            return true;
                        }
                        orbitActive = true;
                        lastX = x;
                        lastY = y;
                        return true;
                    }
                    float dxDp = (x - lastX) / density;
                    float dyDp = (y - lastY) / density;
                    if (Math.abs(dxDp) > 0.05f || Math.abs(dyDp) > 0.05f) {
                        lastX = x;
                        lastY = y;
                        nativeOnOrbit(nativeHandle, dxDp, dyDp, heightDp);
                        requestImmediateTick();
                    }
                    return true;
                }
                return true;
            }
            case MotionEvent.ACTION_POINTER_UP: {
                int liftedIndex = event.getActionIndex();
                int liftedId = event.getPointerId(liftedIndex);
                int remainingCount = event.getPointerCount() - 1;
                if (remainingCount >= 2) {
                    if (liftedId == multiPointerId0 || liftedId == multiPointerId1) {
                        int first = -1;
                        int second = -1;
                        for (int i = 0; i < event.getPointerCount(); i++) {
                            if (i == liftedIndex) {
                                continue;
                            }
                            if (first < 0) {
                                first = i;
                            } else {
                                second = i;
                                break;
                            }
                        }
                        if (first >= 0 && second >= 0) {
                            beginMultiTouch(event, first, second);
                        }
                    }
                } else {
                    clearMultiTouch();
                    trackingSingle = false;
                    orbitActive = false;
                    singlePointerId = MotionEvent.INVALID_POINTER_ID;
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
                clearMultiTouch();
                trackingSingle = false;
                orbitActive = false;
                singlePointerId = MotionEvent.INVALID_POINTER_ID;
                return true;
            }
            case MotionEvent.ACTION_CANCEL: {
                requestParentNoIntercept(false);
                clearMultiTouch();
                trackingSingle = false;
                orbitActive = false;
                singlePointerId = MotionEvent.INVALID_POINTER_ID;
                return true;
            }
            default:
                return super.onTouchEvent(event);
        }
    }

    private void beginMultiTouch(MotionEvent event, int idx0, int idx1) {
        trackingMulti = true;
        multiPointerId0 = event.getPointerId(idx0);
        multiPointerId1 = event.getPointerId(idx1);
        float dist = spacing(event, idx0, idx1);
        float midX = midpointX(event, idx0, idx1);
        float midY = midpointY(event, idx0, idx1);
        lastPinchDist = dist;
        pinchStartDist = dist;
        prevEventSpan = dist;
        pinchActive = false;
        lastMidX = midX;
        lastMidY = midY;
        prevEventMidX = midX;
        prevEventMidY = midY;
        panAccumX = 0f;
        panAccumY = 0f;
        panActive = false;
    }

    private void clearMultiTouch() {
        trackingMulti = false;
        multiPointerId0 = MotionEvent.INVALID_POINTER_ID;
        multiPointerId1 = MotionEvent.INVALID_POINTER_ID;
        pinchActive = false;
        panActive = false;
        panAccumX = 0f;
        panAccumY = 0f;
    }

    private void requestParentNoIntercept(boolean disallow) {
        ViewParent parent = getParent();
        if (parent != null) {
            parent.requestDisallowInterceptTouchEvent(disallow);
        }
    }

    private static float spacing(MotionEvent event, int idx0, int idx1) {
        float dx = event.getX(idx0) - event.getX(idx1);
        float dy = event.getY(idx0) - event.getY(idx1);
        return (float) Math.hypot(dx, dy);
    }

    private static float midpointX(MotionEvent event, int idx0, int idx1) {
        return 0.5f * (event.getX(idx0) + event.getX(idx1));
    }

    private static float midpointY(MotionEvent event, int idx0, int idx1) {
        return 0.5f * (event.getY(idx0) + event.getY(idx1));
    }

    private static native void nativeOnTick(long handle, int widthPx, int heightPx, float density);
    private static native void nativeOnAttachChanged(long handle, boolean attached);
    private static native void nativeOnOrbit(long handle, float dxDp, float dyDp, float heightDp);
    private static native void nativeOnPan(long handle, float dxDp, float dyDp, float heightDp);
    private static native void nativeOnPinch(long handle, float spanRatio);
    private static native void nativeOnResetCamera(long handle);
}

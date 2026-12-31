package quad_native;

import android.view.Surface;

/**
 * Functions of miniquad, the library under macroquad. Package, class and method names are fixed
 * by miniquad and must not change.
 */
public class QuadNative {
    // Values for `phase` in surfaceOnTouch.
    public static final int TOUCH_MOVE = 0;
    public static final int TOUCH_UP = 1;
    public static final int TOUCH_DOWN = 2;
    public static final int TOUCH_CANCEL = 3;

    public static native void activityOnCreate(Object activity);
    public static native void activityOnResume();
    public static native void activityOnPause();
    public static native void activityOnDestroy();

    public static native void surfaceOnSurfaceCreated(Surface surface);
    public static native void surfaceOnSurfaceDestroyed(Surface surface);
    public static native void surfaceOnSurfaceChanged(Surface surface, int width, int height);
    public static native void surfaceOnTouch(int id, int phase, float x, float y);
    public static native void surfaceOnKeyDown(int keycode);
    public static native void surfaceOnKeyUp(int keycode);
    public static native void surfaceOnCharacter(int character);
}

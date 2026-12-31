package io.github.xirzaterkin.bouncyballmerge;

import android.app.Activity;
import android.media.AudioManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.Process;
import android.system.ErrnoException;
import android.system.Os;
import android.util.Log;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowManager.LayoutParams;

import java.util.Locale;

import quad_native.QuadNative;

/**
 * The Android app around the game: a full-screen picture for Rust to draw on. It passes on
 * touches and tells Rust when the app goes to the background or comes back.
 */
public class MainActivity extends Activity implements SurfaceHolder.Callback {
    /** In the background, miniquad keeps running and uses battery, so quit after this time. */
    private static final long BACKGROUND_LIMIT_MS = 2 * 60 * 1000;

    private GameAudio audio;
    private GameVibration vibration;

    private final Handler handler = new Handler(Looper.getMainLooper());
    private final Runnable exit = this::finishAndRemoveTask;

    static {
        System.loadLibrary("softball");
    }

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(LayoutParams.FLAG_KEEP_SCREEN_ON);
        useAreaAroundCamera();
        setContentView(createGameView());
        setVolumeControlStream(AudioManager.STREAM_MUSIC);
        audio = new GameAudio(this);
        vibration = new GameVibration(this);
        try {
            // Tells src/save.rs where to put the save file.
            Os.setenv("SOFTBALL_DIR", getFilesDir().getPath(), true);
            // Tells src/text/mod.rs the language of the phone.
            Os.setenv("SOFTBALL_LANG", Locale.getDefault().getLanguage(), true);
        } catch (ErrnoException e) {
            Log.w("softball", "Cannot pass on the save folder or the language", e);
        }
        QuadNative.activityOnCreate(this);
    }

    private SurfaceView createGameView() {
        SurfaceView view = new SurfaceView(this) {
            @Override
            public boolean onTouchEvent(MotionEvent event) {
                forwardTouch(event);
                return true;
            }
        };
        view.getHolder().addCallback(this);
        return view;
    }

    // ---- Called from Rust (src/android.rs) by name ----
    // Names and arguments must match on both sides. These run on the game's own thread.

    /** Volume and pitch in percent. A volume or power of 0 means it is turned off in the settings. */
    public void merge(int sound, int pitch, int volume, int shakeMs, int shakePower) {
        audio.playMerge(sound, pitch, volume);
        vibration.merge(shakeMs, shakePower);
    }

    /** wall: 1 for a wall or the floor, 0 for a ball. heavy: 1 for a hard hit. Volume in thousandths. */
    public void bump(int wall, int heavy, int pitch, int volume) {
        audio.playBump(wall != 0, heavy != 0, pitch, volume);
    }

    /** blast: 0 when the ball starts to charge up, 1 when it blows up. */
    public void finale(int blast, int pitch, int volume, int shakeMs, int vibrate) {
        audio.playFinale(blast != 0, pitch, volume);
        if (vibrate != 0) {
            vibration.finale(blast != 0, shakeMs);
        }
    }

    /** Stops the sound and vibration of the big blast. */
    public void hush() {
        audio.stopFinale();
        vibration.stop();
    }

    /** Volume in percent, 0 stops the music. */
    public void music(int volume) {
        runOnUiThread(() -> audio.setMusicVolume(volume));
    }

    /** Called by miniquad itself. Without this method the app crashes. The game is always full-screen. */
    public void setFullScreen(boolean fullscreen) {
        runOnUiThread(this::hideSystemBars);
    }

    // ---- Screen ----

    private void useAreaAroundCamera() {
        if (Build.VERSION.SDK_INT >= 28) {
            LayoutParams params = getWindow().getAttributes();
            params.layoutInDisplayCutoutMode = LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(params);
        }
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused) {
            hideSystemBars();
        }
    }

    /** With the bars visible, a drag from the edge of the screen would mean "back". */
    @SuppressWarnings("deprecation")
    private void hideSystemBars() {
        getWindow().getDecorView().setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        QuadNative.surfaceOnSurfaceCreated(holder.getSurface());
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        QuadNative.surfaceOnSurfaceChanged(holder.getSurface(), width, height);
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        QuadNative.surfaceOnSurfaceDestroyed(holder.getSurface());
    }

    // ---- Touch ----

    private static void forwardTouch(MotionEvent event) {
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN:
                forwardFinger(event, event.getActionIndex(), QuadNative.TOUCH_DOWN);
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                forwardFinger(event, event.getActionIndex(), QuadNative.TOUCH_UP);
                break;
            case MotionEvent.ACTION_MOVE:
                forwardAllFingers(event, QuadNative.TOUCH_MOVE);
                break;
            case MotionEvent.ACTION_CANCEL:
                forwardAllFingers(event, QuadNative.TOUCH_CANCEL);
                break;
            default:
                break;
        }
    }

    private static void forwardAllFingers(MotionEvent event, int phase) {
        for (int i = 0; i < event.getPointerCount(); i++) {
            forwardFinger(event, i, phase);
        }
    }

    private static void forwardFinger(MotionEvent event, int index, int phase) {
        QuadNative.surfaceOnTouch(
                event.getPointerId(index), phase, event.getX(index), event.getY(index));
    }

    // ---- Foreground and background ----

    @Override
    protected void onStart() {
        super.onStart();
        handler.removeCallbacks(exit);
    }

    @Override
    protected void onResume() {
        super.onResume();
        QuadNative.activityOnResume();
        audio.setInFront(true);
    }

    @Override
    protected void onPause() {
        super.onPause();
        QuadNative.activityOnPause();
        audio.setInFront(false);
    }

    @Override
    protected void onStop() {
        super.onStop();
        handler.postDelayed(exit, BACKGROUND_LIMIT_MS);
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        // macroquad cannot start twice in the same process, so end the process.
        Process.killProcess(Process.myPid());
    }
}

package com.ccrstech.openandroiddex.wmd;

import android.app.KeyguardManager;
import android.graphics.PixelFormat;
import android.graphics.Point;
import android.graphics.Rect;
import android.hardware.display.DisplayManager;
import android.hardware.display.VirtualDisplay;
import android.media.Image;
import android.media.ImageReader;
import android.os.IBinder;
import android.os.SystemClock;
import android.view.Display;
import android.view.Surface;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.Collections;
import java.util.Set;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** The lock screen on an app's display, and the credential prompt on the phone's own. */
final class AppKeyguard {
    private static final Pattern BOUNCER_SHOWING = Pattern.compile("(?:mBouncerShowing|bouncerShowing)\\s*[:=]\\s*true");
    private static final String UNLOCK_ACTIVITY = WmDaemon.LAUNCHER + "/.AppUnlockActivity";
    private static final long CREDENTIAL_WAIT_MS = 2400;

    private AppKeyguard() {}

    private static boolean showing() {
        return Boolean.TRUE.equals(Refl.callSig(Wm.windowManager(), "isKeyguardLocked", new Class<?>[0]));
    }

    /** A locked phone isn't enough: look at the visible windows on each display. */
    static Set<Integer> blockedDisplays() throws IOException, InterruptedException {
        if (!showing()) return Collections.emptySet();
        return windows("windows").blocked;
    }

    private static WindowDump windows(String option) throws IOException, InterruptedException {
        Process dump = new ProcessBuilder("dumpsys", "-t", "1", "window", option)
                .redirectErrorStream(true).start();
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(dump.getInputStream(), StandardCharsets.UTF_8))) {
            WindowDump windows = WindowDump.read(reader);
            if (dump.waitFor() != 0) throw new IOException("window manager did not list its windows");
            return windows;
        } finally {
            dump.destroy();
        }
    }

    private static boolean bouncerShowing(String host) throws IOException, InterruptedException {
        if (WindowDump.isBouncer(host)) return true;
        // The notification shade also owns the clock and swipe screen. System UI must say
        // its credential view (the bouncer) is up before the shade counts as a prompt.
        Process dump = new ProcessBuilder("dumpsys", "-t", "1", "activity", "service",
                "com.android.systemui/.SystemUIService", "NotificationShadeWindowController",
                "NotificationShadeWindowControllerImpl", "StatusBarWindowController")
                .redirectErrorStream(true).start();
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(dump.getInputStream(), StandardCharsets.UTF_8))) {
            boolean visible = false;
            for (String line; (line = reader.readLine()) != null;) {
                if (line.contains("DUMP TIMEOUT")) return false;
                visible |= BOUNCER_SHOWING.matcher(line.trim()).matches();
            }
            return dump.waitFor() == 0 && visible;
        } finally {
            dump.destroy();
        }
    }

    /**
     * The credential prompt a Phone display is opened for: the window taking
     * the password, and whether Android hides it from pictures.
     */
    static final class Prompt {
        final String host;
        final boolean secure;

        Prompt(String host, boolean secure) {
            this.host = host;
            this.secure = secure;
        }
    }

    /** After dismissal has had a chance, check both displays and the normal primary-display capture. */
    static Prompt awaitCredentialMirror(int appDisplay, BooleanSupplier current) throws IOException, InterruptedException {
        KeyguardManager keyguard = PhoneContext.get().getSystemService(KeyguardManager.class);
        if (keyguard == null || !keyguard.isDeviceSecure()) return null;
        long until = SystemClock.uptimeMillis() + CREDENTIAL_WAIT_MS;
        SystemClock.sleep(400);
        while (current.getAsBoolean() && showing() && SystemClock.uptimeMillis() < until) {
            WindowDump before = windows("-a");
            if (!before.blocked.contains(appDisplay)) return null;
            String host = before.credentialHost;
            boolean secure = before.credentialSecure;
            // A secure prompt is black in the mirror (MIUI marks its bouncer so), but
            // the Phone display still takes the password: open it anyway.
            if (host != null && bouncerShowing(host) && current.getAsBoolean() && (secure || mirrorHasPicture())) {
                // Authentication or a window transition may have happened during capture.
                if (sameCredentialWindow(appDisplay, host, secure) && current.getAsBoolean()) return new Prompt(host, secure);
            }
            SystemClock.sleep(200);
        }
        return null;
    }

    static boolean credentialStillVisible(int appDisplay, Prompt prompt) throws IOException, InterruptedException {
        return sameCredentialWindow(appDisplay, prompt.host, prompt.secure);
    }

    private static boolean sameCredentialWindow(int appDisplay, String host, boolean secure) throws IOException, InterruptedException {
        if (!showing() || litDisplay() == null) return false;
        WindowDump windows = windows("-a");
        return windows.blocked.contains(appDisplay) && host.equals(windows.credentialHost) && bouncerShowing(host)
                && (secure || mirrorHasPicture());
    }

    private static Display litDisplay() {
        DisplayManager manager = PhoneContext.get().getSystemService(DisplayManager.class);
        Display primary = manager == null ? null : manager.getDisplay(Display.DEFAULT_DISPLAY);
        return primary != null && primary.getState() == Display.STATE_ON ? primary : null;
    }

    private static boolean mirrorHasPicture() {
        Display primary = litDisplay();
        if (primary == null) return false;
        Point size = new Point();
        primary.getRealSize(size);
        if (size.x <= 0 || size.y <= 0) return false;
        // A small, non-secure mirror of the same display as Phone display. The frames stay
        // on the phone and are discarded; a blacked-out stream never opens a PC window.
        int longest = Math.max(size.x, size.y);
        int width = Math.max(2, 512 * size.x / longest);
        int height = Math.max(2, 512 * size.y / longest);
        try (ImageReader reader = ImageReader.newInstance(width, height, PixelFormat.RGBA_8888, 2)) {
            Runnable release = mirror(primary, size, width, height, reader.getSurface());
            try {
                long until = SystemClock.uptimeMillis() + 450;
                do {
                    try (Image image = reader.acquireLatestImage()) {
                        if (image != null && hasContrast(image)) return true;
                    }
                    SystemClock.sleep(25);
                } while (SystemClock.uptimeMillis() < until);
                return false;
            } finally {
                release.run();
            }
        }
    }

    private static Runnable mirror(Display primary, Point size, int width, int height, Surface surface) {
        String name = "Phone display check";
        Class<?>[] signature = {String.class, int.class, int.class, int.class, Surface.class};
        if (Refl.hasMethod(DisplayManager.class, "createVirtualDisplay", signature)) {
            try {
                VirtualDisplay mirror = (VirtualDisplay) Refl.callStatic(DisplayManager.class, "createVirtualDisplay",
                        signature, name, width, height, Display.DEFAULT_DISPLAY, surface);
                if (mirror != null) return mirror::release;
            } catch (RuntimeException ignored) {
                // Older builds can have the method but reject this form of mirroring.
            }
        }
        // The older compositor API also mirrors the primary layer stack without secure content.
        Class<?> sc = Refl.cls("android.view.SurfaceControl");
        IBinder token = (IBinder) Refl.callStatic(sc, "createDisplay",
                new Class<?>[]{String.class, boolean.class}, name, false);
        Runnable release = () -> Refl.callStatic(sc, "destroyDisplay", new Class<?>[]{IBinder.class}, token);
        try {
            Refl.callStatic(sc, "openTransaction", new Class<?>[0]);
            try {
                Refl.callStatic(sc, "setDisplaySurface", new Class<?>[]{IBinder.class, Surface.class}, token, surface);
                Refl.callStatic(sc, "setDisplayProjection", new Class<?>[]{IBinder.class, int.class, Rect.class, Rect.class},
                        token, 0, new Rect(0, 0, size.x, size.y), new Rect(0, 0, width, height));
                Refl.callStatic(sc, "setDisplayLayerStack", new Class<?>[]{IBinder.class, int.class},
                        token, Refl.call(primary, "getLayerStack"));
            } finally {
                Refl.callStatic(sc, "closeTransaction", new Class<?>[0]);
            }
            return release;
        } catch (RuntimeException e) {
            release.run();
            throw e;
        }
    }

    private static boolean hasContrast(Image image) {
        Image.Plane plane = image.getPlanes()[0];
        ByteBuffer pixels = plane.getBuffer();
        int stride = plane.getPixelStride();
        int row = plane.getRowStride();
        int w = image.getWidth(), h = image.getHeight();
        int edges = 0;
        // Ignore the status/navigation bars and the bottom of the screen: an IME can
        // still draw there even if the credential field above it has been blanked.
        for (int y = h / 8; y < h * 7 / 10; y += 2) {
            for (int x = w / 10 + 2; x < w * 9 / 10; x++) {
                int here = y * row + x * stride;
                int left = here - 2 * stride;
                for (int c = 0; c < 3; c++) {
                    if (Math.abs((pixels.get(here + c) & 255) - (pixels.get(left + c) & 255)) >= 32) {
                        if (++edges >= 12) return true;
                        break;
                    }
                }
            }
        }
        return false;
    }

    /** Android dismisses a swipe-only or trusted lock, or asks for authentication on the phone. */
    static boolean requestDismiss() throws IOException, InterruptedException {
        if (!showing()) return true;
        String result = AppTasks.exec(3, "cmd", "activity", "start-activity", "--display", "0", "-n", UNLOCK_ACTIVITY);
        if (result.contains("Starting: Intent") && !result.contains("Error") && !result.contains("Exception")) {
            return true;
        }
        // Standalone app windows can run without the launcher APK. Use the platform's
        // own dismissal request in that case too, without installing anything on a locked phone.
        Process request = new ProcessBuilder("wm", "dismiss-keyguard").redirectErrorStream(true).start();
        try {
            return request.waitFor(2, TimeUnit.SECONDS) && request.exitValue() == 0;
        } finally {
            request.destroy();
        }
    }
}

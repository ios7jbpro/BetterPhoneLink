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
import android.view.WindowManager.LayoutParams;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.util.Collections;
import java.util.HashSet;
import java.util.Set;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** The lock screen on an app's display, and the credential prompt on the phone's own. */
final class AppKeyguard {
    private static final Pattern DISPLAY = Pattern.compile("\\bmDisplayId=(\\d+)\\b");
    private static final Pattern TYPE = Pattern.compile("\\bty=(?:KEYGUARD_DIALOG|2009)\\b");
    private static final Pattern FLAGS = Pattern.compile("(?:^|\\s)fl=([^}]+)");
    private static final Pattern SECURE = Pattern.compile("\\b(?:FLAG_)?SECURE\\b");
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

    private static final class Windows {
        final Set<Integer> blocked = new HashSet<>();
        String credentialHost;
    }

    private static Windows windows(String option) throws IOException, InterruptedException {
        Process dump = new ProcessBuilder("dumpsys", "-t", "1", "window", option)
                .redirectErrorStream(true).start();
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(dump.getInputStream(), StandardCharsets.UTF_8))) {
            Windows windows = readWindows(reader);
            if (dump.waitFor() != 0) throw new IOException("window manager did not list its windows");
            return windows;
        } finally {
            dump.destroy();
        }
    }

    private static Windows readWindows(BufferedReader reader) throws IOException {
        Windows windows = new Windows();
        boolean primary = false;
        String focus = "";
        boolean credentialFocused = false;
        String bouncer = null;
        int display = -1;
        boolean window = false;
        String name = "";
        String flags = null;
        boolean systemUi = false;
        boolean presentation = false;
        boolean obscured = false;
        boolean onScreen = false;
        boolean listed = false;
        for (String line; (line = reader.readLine()) != null;) {
            line = line.trim();
            if (line.contains("DUMP TIMEOUT")) throw new IOException("window manager timed out");
            if (line.startsWith("WINDOW MANAGER WINDOWS")) listed = true;
            if (!listed && line.startsWith("Display: ")) {
                Matcher id = DISPLAY.matcher(line);
                primary = id.find() && id.group(1).equals("0");
            } else if (!listed && primary && line.startsWith("mCurrentFocus=")) {
                focus = line.substring("mCurrentFocus=".length());
                primary = false;
            }
            if (line.startsWith("Window #")) {
                window = true;
                display = -1;
                int nameAt = focus.startsWith("Window{") ? line.indexOf(" Window{") : -1;
                name = nameAt >= 0 && line.endsWith("}:") ? line.substring(nameAt + 1, line.length() - 1) : "";
                flags = null;
                systemUi = presentation = obscured = onScreen = false;
            } else if (window && line.startsWith("mDisplayId=")) {
                Matcher id = DISPLAY.matcher(line);
                if (id.find()) display = Integer.parseInt(id.group(1));
            } else if (window && line.startsWith("mOwnerUid=")) {
                systemUi = line.contains(" package=com.android.systemui ");
            } else if (window && line.startsWith("mAttrs=")) {
                presentation = TYPE.matcher(line).find();
                if (display == 0 && !name.isEmpty()) flags = flags(line);
            } else if (window && display == 0 && flags == null && line.startsWith("fl=")) {
                flags = flags(line);
            } else if (window && (line.contains(" mObscured=true") || line.startsWith("mObscured=true"))) {
                obscured = true;
            } else if (window && line.equals("isOnScreen=true")) {
                onScreen = true;
            } else if (window && line.startsWith("isVisible=")) {
                if (systemUi && onScreen && line.equals("isVisible=true")) {
                    if (display > 0 && presentation && !obscured) windows.blocked.add(display);
                    if (display == 0 && !name.isEmpty()) {
                        boolean separate = presentation && separateBouncer(name);
                        if (name.equals(focus) && (separate || shade(name))) {
                            credentialFocused = true;
                            if (!obscured && unprotected(flags)) windows.credentialHost = name;
                        }
                        if (separate && bouncer == null) {
                            // Some phones draw the bouncer over the shade while the shade keeps focus.
                            bouncer = !obscured && unprotected(flags) ? name : "";
                        }
                    }
                }
                window = false;
            }
        }
        if (!listed) throw new IOException("window manager did not list its windows");
        if (credentialFocused && bouncer != null) windows.credentialHost = bouncer.isEmpty() ? null : bouncer;
        return windows;
    }

    private static String flags(String line) {
        Matcher flags = FLAGS.matcher(line);
        return flags.find() ? flags.group(1).trim() : null;
    }

    private static boolean unprotected(String flags) {
        if (flags == null || flags.isEmpty()) return false;
        // WindowManager prints names on some builds and a hexadecimal mask on others.
        String first = flags.split("\\s+", 2)[0];
        if (first.matches("(?:0x)?[0-9a-fA-F]{1,8}")) {
            return (Long.parseLong(first.startsWith("0x") ? first.substring(2) : first, 16)
                    & LayoutParams.FLAG_SECURE) == 0;
        }
        return first.matches("[A-Z][A-Z0-9_]*") && !SECURE.matcher(flags).find();
    }

    private static boolean separateBouncer(String focus) {
        return focus.endsWith(" Bouncer}") || focus.endsWith(" KeyguardBouncer}");
    }

    private static boolean shade(String focus) {
        return focus.endsWith(" NotificationShade}") || focus.endsWith(" StatusBar}");
    }

    private static boolean bouncerShowing(String host) throws IOException, InterruptedException {
        if (separateBouncer(host)) return true;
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

    /** After dismissal has had a chance, check both displays and the normal primary-display capture. */
    static String awaitCredentialMirror(int appDisplay, BooleanSupplier current) throws IOException, InterruptedException {
        KeyguardManager keyguard = PhoneContext.get().getSystemService(KeyguardManager.class);
        if (keyguard == null || !keyguard.isDeviceSecure()) return null;
        long until = SystemClock.uptimeMillis() + CREDENTIAL_WAIT_MS;
        SystemClock.sleep(400);
        while (current.getAsBoolean() && showing() && SystemClock.uptimeMillis() < until) {
            Windows before = windows("-a");
            if (!before.blocked.contains(appDisplay)) return null;
            String host = before.credentialHost;
            if (host != null && bouncerShowing(host) && current.getAsBoolean() && mirrorHasPicture()) {
                // Authentication or a window transition may have happened during capture.
                if (sameCredentialWindow(appDisplay, host) && current.getAsBoolean()) return host;
            }
            SystemClock.sleep(200);
        }
        return null;
    }

    static boolean credentialStillVisible(int appDisplay, String host) throws IOException, InterruptedException {
        return sameCredentialWindow(appDisplay, host) && mirrorHasPicture();
    }

    private static boolean sameCredentialWindow(int appDisplay, String host) throws IOException, InterruptedException {
        if (!showing() || litDisplay() == null) return false;
        Windows windows = windows("-a");
        return windows.blocked.contains(appDisplay) && host.equals(windows.credentialHost) && bouncerShowing(host);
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

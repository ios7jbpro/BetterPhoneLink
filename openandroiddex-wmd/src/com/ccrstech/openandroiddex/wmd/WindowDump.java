package com.ccrstech.openandroiddex.wmd;

import java.io.BufferedReader;
import java.io.IOException;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * What a {@code dumpsys window} listing says about the lock screen: which app
 * displays System UI covers, and the window Android is taking a credential in.
 *
 * <p>Pure text, with no Android classes, so a captured dump can be checked on a
 * computer ({@code test/apps-keyguard-test.mjs}) as well as against a phone.
 */
final class WindowDump {
    private static final Pattern DISPLAY = Pattern.compile("\\bmDisplayId=(\\d+)\\b");
    private static final Pattern TYPE = Pattern.compile("\\bty=(?:KEYGUARD_DIALOG|2009)\\b");
    private static final Pattern FLAGS = Pattern.compile("(?:^|\\s)fl=([^}]+)");
    private static final Pattern SECURE = Pattern.compile("\\b(?:FLAG_)?SECURE\\b");
    /** WindowManager.LayoutParams.FLAG_SECURE: Android hides this window from pictures. */
    static final long FLAG_SECURE = 0x00002000;

    /** App displays (not the phone's own) whose lock screen is up. */
    final Set<Integer> blocked = new HashSet<>();
    /** The window taking the credential, or null when Android is not asking for one. */
    String credentialHost;
    /**
     * Android hides that window from pictures. A mirror of it is black, but
     * input still reaches it: the password is typed blind.
     */
    boolean credentialSecure;

    private WindowDump() {}

    /** Read one {@code dumpsys window [-a|windows]} listing. */
    static WindowDump read(BufferedReader reader) throws IOException {
        WindowDump windows = new WindowDump();
        boolean primary = false;
        String focus = "";
        boolean credentialFocused = false;
        String bouncer = null;
        boolean bouncerSecure = false;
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
                    boolean secure = !unprotected(flags);
                    if (display > 0 && presentation && !obscured) windows.blocked.add(display);
                    if (display == 0 && !name.isEmpty()) {
                        boolean separate = presentation && isBouncer(name);
                        if (name.equals(focus) && (separate || shade(name))) {
                            credentialFocused = true;
                            if (!obscured) {
                                windows.credentialHost = name;
                                windows.credentialSecure = secure;
                            }
                        }
                        if (separate && bouncer == null) {
                            // Some phones draw the bouncer over the shade while the shade keeps focus.
                            bouncer = obscured ? "" : name;
                            bouncerSecure = secure;
                        }
                    }
                }
                window = false;
            }
        }
        if (!listed) throw new IOException("window manager did not list its windows");
        if (credentialFocused && bouncer != null) {
            windows.credentialHost = bouncer.isEmpty() ? null : bouncer;
            windows.credentialSecure = !bouncer.isEmpty() && bouncerSecure;
        }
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
            return (Long.parseLong(first.startsWith("0x") ? first.substring(2) : first, 16) & FLAG_SECURE) == 0;
        }
        return first.matches("[A-Z][A-Z0-9_]*") && !SECURE.matcher(flags).find();
    }

    static boolean isBouncer(String focus) {
        return focus.endsWith(" Bouncer}") || focus.endsWith(" KeyguardBouncer}");
    }

    private static boolean shade(String focus) {
        return focus.endsWith(" NotificationShade}") || focus.endsWith(" StatusBar}");
    }
}

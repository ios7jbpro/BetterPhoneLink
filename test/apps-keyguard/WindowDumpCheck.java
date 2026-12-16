package com.ccrstech.openandroiddex.wmd;

import java.io.BufferedReader;
import java.io.FileInputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

/**
 * Runs {@link WindowDump} over captured {@code dumpsys window} listings:
 * {@code WindowDumpCheck <dump> <credential host or -> <secure true|false> ...}
 */
public final class WindowDumpCheck {
    public static void main(String[] args) throws Exception {
        int failed = 0;
        for (int i = 0; i + 2 < args.length; i += 3) {
            String file = args[i];
            String wantedHost = args[i + 1].equals("-") ? null : args[i + 1];
            boolean wantedSecure = Boolean.parseBoolean(args[i + 2]);
            WindowDump dump;
            try (BufferedReader reader = new BufferedReader(
                    new InputStreamReader(new FileInputStream(file), StandardCharsets.UTF_8))) {
                dump = WindowDump.read(reader);
            }
            boolean hostOk = wantedHost == null ? dump.credentialHost == null : wantedHost.equals(dump.credentialHost);
            boolean secureOk = dump.credentialSecure == wantedSecure;
            String said = file + ": host=" + (dump.credentialHost == null ? "-" : dump.credentialHost)
                    + " secure=" + dump.credentialSecure + " blocked=" + dump.blocked;
            if (hostOk && secureOk) {
                System.out.println("ok " + said);
            } else {
                System.out.println("FAIL " + said + " (wanted host=" + (wantedHost == null ? "-" : wantedHost)
                        + " secure=" + wantedSecure + ")");
                failed++;
            }
        }
        System.out.println(failed == 0 ? "done" : "done " + failed + " failed");
        System.exit(failed == 0 ? 0 : 1);
    }
}

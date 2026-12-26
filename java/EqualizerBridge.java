package org.waveletrust;

import android.media.audiofx.Equalizer;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.util.Locale;

public final class EqualizerBridge {
    public static void main(String[] args) {
        Equalizer eq = null;
        boolean enabledByUs = false;
        try {
            int session = Integer.parseInt(args[0]);
            int priority = args.length > 1 && args[1].equals("101") ? 101 : 0;
            eq = new Equalizer(priority, session);
            if (!eq.hasControl()) {
                System.out.println("ERR control busy");
                return;
            }
            System.out.println("OK ready");
            BufferedReader input = new BufferedReader(new InputStreamReader(System.in));
            String line;
            while ((line = input.readLine()) != null) {
                try {
                    String[] parts = line.trim().split("\\s+");
                    if (parts[0].equals("quit")) break;
                    if (!eq.hasControl()) {
                        System.out.println("ERR control busy");
                        continue;
                    }
                    if (parts[0].equals("caps")) {
                        short[] range = eq.getBandLevelRange();
                        int count = eq.getNumberOfBands();
                        StringBuilder result = new StringBuilder("CAPS " + range[0] + " " + range[1]);
                        for (short i = 0; i < count; i++) result.append(" ").append(eq.getCenterFreq(i));
                        System.out.println(result);
                        continue;
                    }
                    if (parts[0].equals("on") || parts[0].equals("off")) {
                        boolean on = parts[0].equals("on");
                        int status = eq.setEnabled(on);
                        if (status != 0) throw new IllegalStateException("effect " + status);
                        enabledByUs = on;
                    } else if (parts[0].equals("band") && parts.length == 3) {
                        eq.setBandLevel(Short.parseShort(parts[1]), Short.parseShort(parts[2]));
                    } else throw new IllegalArgumentException("command");
                    System.out.println("OK");
                } catch (RuntimeException e) {
                    System.out.println("ERR effect " + e.getClass().getSimpleName());
                }
            }
        } catch (RuntimeException | java.io.IOException e) {
            System.out.println("ERR init " + e.getClass().getSimpleName());
        } finally {
            if (eq != null) {
                try { if (enabledByUs && eq.hasControl()) eq.setEnabled(false); }
                catch (RuntimeException ignored) {}
                eq.release();
            }
        }
    }
}

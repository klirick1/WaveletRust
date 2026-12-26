package org.waveletrust;

import android.media.audiofx.DynamicsProcessing;
import java.io.BufferedReader;
import java.io.InputStreamReader;

public final class EqualizerBridge {
    private static float cutoff(int index) {
        return (float)(20.0 * Math.pow(1000.0, index / 30.0));
    }

    public static void main(String[] args) {
        DynamicsProcessing dp = null;
        boolean enabledByUs = false;
        try {
            int session = Integer.parseInt(args[0]);
            int priority = args.length > 1 && args[1].equals("101") ? 101 : 0;
            DynamicsProcessing.Config config = new DynamicsProcessing.Config.Builder(
                DynamicsProcessing.VARIANT_FAVOR_FREQUENCY_RESOLUTION, 2,
                true, 31, false, 0, false, 0, false).build();
            dp = new DynamicsProcessing(priority, session, config);
            if (!dp.hasControl()) { System.out.println("ERR control busy"); return; }
            for (int i = 0; i < 31; i++)
                dp.setPreEqBandAllChannelsTo(i, new DynamicsProcessing.EqBand(true, cutoff(i), 0));
            System.out.println("OK ready");
            BufferedReader input = new BufferedReader(new InputStreamReader(System.in));
            String line;
            while ((line = input.readLine()) != null) {
                try {
                    String[] parts = line.trim().split("\\s+");
                    if (parts[0].equals("quit")) break;
                    if (!dp.hasControl()) { System.out.println("ERR control busy"); continue; }
                    if (parts[0].equals("caps")) {
                        int count = dp.getPreEqByChannelIndex(0).getBandCount();
                        StringBuilder caps = new StringBuilder("CAPS -1500 1500");
                        for (int i = 0; i < count; i++) caps.append(" ").append(Math.round(cutoff(i) * 1000));
                        System.out.println(caps);
                        continue;
                    }
                    if (parts[0].equals("on") || parts[0].equals("off")) {
                        boolean on = parts[0].equals("on");
                        int status = dp.setEnabled(on);
                        if (status != 0) throw new IllegalStateException("effect " + status);
                        enabledByUs = on;
                    } else if (parts[0].equals("band") && parts.length == 3) {
                        int index = Integer.parseInt(parts[1]);
                        int mb = Integer.parseInt(parts[2]);
                        if (index < 0 || index >= 31 || mb < -1500 || mb > 1500) throw new IllegalArgumentException();
                        dp.setPreEqBandAllChannelsTo(index, new DynamicsProcessing.EqBand(true, cutoff(index), mb / 100.0f));
                    } else throw new IllegalArgumentException("command");
                    System.out.println("OK");
                } catch (RuntimeException e) { System.out.println("ERR effect " + e.getClass().getSimpleName()); }
            }
        } catch (RuntimeException | java.io.IOException e) {
            System.out.println("ERR init " + e.getClass().getSimpleName());
        } finally {
            if (dp != null) {
                try { if (enabledByUs && dp.hasControl()) dp.setEnabled(false); }
                catch (RuntimeException ignored) {}
                dp.release();
            }
        }
    }
}

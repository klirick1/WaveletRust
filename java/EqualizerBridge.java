package org.waveletrust;

import android.media.audiofx.DynamicsProcessing;
import android.media.audiofx.Virtualizer;
import android.media.audiofx.PresetReverb;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.io.IOException;
import java.io.BufferedReader;
import java.io.InputStreamReader;

public final class EqualizerBridge {
    private static void diagnostic(String name, String value) {
        // Keep the latest value per metric. Do not emit unsolicited protocol output.
        try (OutputStreamWriter out = new OutputStreamWriter(new FileOutputStream(
                "/data/adb/wavelet-rust/dsp-" + name + ".txt"), "UTF-8")) {
            out.write(value + "\n");
        } catch (IOException | SecurityException ignored) {
            // Diagnostics must not interrupt audio processing.
        }
    }
    private static void logGainReadback(DynamicsProcessing dp) {
        try {
            diagnostic("gain", "DSP gain L=" + dp.getInputGainByChannelIndex(0)
                + " dB R=" + dp.getInputGainByChannelIndex(1) + " dB");
        } catch (RuntimeException e) {
            diagnostic("gain", "Readback unavailable: " + e.getClass().getSimpleName());
        }
    }

    private static void logLimiterReadback(DynamicsProcessing dp) {
        try {
            DynamicsProcessing.Limiter limiter = dp.getLimiterByChannelIndex(0);
            diagnostic("limiter", "DSP limiter enabled=" + limiter.isEnabled()
                + " threshold=" + limiter.getThreshold() + " dB");
        } catch (RuntimeException e) {
            diagnostic("limiter", "Readback unavailable: " + e.getClass().getSimpleName());
        }
    }
    // Android effects are approximations of FxSound's DSP. Keep the user's
    // 0..10 controls while mapping each to the available Android parameter.
    private static final short[] AMBIENCE_PRESETS = {
        PresetReverb.PRESET_NONE, PresetReverb.PRESET_SMALLROOM,
        PresetReverb.PRESET_SMALLROOM, PresetReverb.PRESET_MEDIUMROOM,
        PresetReverb.PRESET_MEDIUMROOM, PresetReverb.PRESET_LARGEROOM,
        PresetReverb.PRESET_LARGEROOM, PresetReverb.PRESET_MEDIUMHALL,
        PresetReverb.PRESET_MEDIUMHALL, PresetReverb.PRESET_LARGEHALL,
        PresetReverb.PRESET_LARGEHALL
    };
    private static final double[] CLARITY = {
        0, 0.01, 0.04, 0.09, 0.16, 0.25, 0.36, 0.49, 0.64, 0.81, 1
    };
    private static void applyBands(DynamicsProcessing dp, int[] bands, int clarity, int bass) {
        for (int i = 0; i < 31; i++) {
            double hz = cutoff(i);
            double presence = Math.exp(-Math.pow(Math.log(hz / 3000.0) / 0.65, 2)) * CLARITY[clarity] * 3.0;
            // Approximate a 90 Hz, Q=2.5 peaking filter on the 31-band grid.
            double ratio = hz / 90.0;
            double q = 2.5;
            double width = 1.0 / (1.0 + Math.pow(q * (ratio - 1.0 / ratio), 2));
            double low = width * bass * 1.5;
            float gain = (float)Math.max(-15, Math.min(15, bands[i] / 100.0 + presence + low));
            dp.setPreEqBandAllChannelsTo(i, new DynamicsProcessing.EqBand(true, cutoff(i), gain));
        }
    }
    private static float cutoff(int index) {
        return (float)(20.0 * Math.pow(1000.0, index / 30.0));
    }

    public static void main(String[] args) {
        DynamicsProcessing dp = null;
        Virtualizer surround = null;
        PresetReverb ambience = null;
        int[] bands = new int[31];
        int clarity = 0, bass = 0;
        boolean enabledByUs = false;
        try {
            int session = Integer.parseInt(args[0]);
            int priority = args.length > 1 && args[1].equals("101") ? 101 : 0;
            DynamicsProcessing.Config config = new DynamicsProcessing.Config.Builder(
                DynamicsProcessing.VARIANT_FAVOR_FREQUENCY_RESOLUTION, 2,
                true, 31, false, 0, false, 0, true).build();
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
                    } else if (parts[0].equals("effects") && parts.length == 6) {
                        int[] fx = new int[5];
                        for (int i = 0; i < 5; i++) {
                            fx[i] = Integer.parseInt(parts[i + 1]);
                            if (fx[i] < 0 || fx[i] > 10) throw new IllegalArgumentException();
                        }
                        clarity = fx[0]; bass = fx[4];
                        applyBands(dp, bands, clarity, bass);
                        if (fx[2] == 0 && surround != null) { surround.setEnabled(false); surround.release(); surround = null; }
                        if (fx[2] > 0) {
                            if (surround == null) surround = new Virtualizer(priority, session);
                            if (!surround.hasControl() || !surround.getStrengthSupported()) throw new IllegalStateException("surround unsupported");
                            // Virtualizer strength is device-defined. Scale its
                            // supported range from the FxSound slider position.
                            surround.setStrength((short)Math.round(fx[2] * 100.0));
                            if (surround.setEnabled(true) != 0) throw new IllegalStateException("surround failed");
                        }
                        if (fx[1] == 0 && ambience != null) { ambience.setEnabled(false); ambience.release(); ambience = null; }
                        if (fx[1] > 0) {
                            if (ambience == null) ambience = new PresetReverb(priority, session);
                            if (!ambience.hasControl()) throw new IllegalStateException("ambience busy");
                            ambience.setPreset(AMBIENCE_PRESETS[fx[1]]);
                            if (ambience.setEnabled(true) != 0) throw new IllegalStateException("ambience failed");
                        }
                        // Dynamic gain is applied by the controller. Keep the
                        // output limiter enabled without adding make-up gain.
                        dp.setLimiterAllChannelsTo(new DynamicsProcessing.Limiter(
                            true, true, 0, 1f, 60f, 10f, -1f, 0f));
                        logLimiterReadback(dp);
                    } else if (parts[0].equals("gain") && parts.length == 3) {
                        int left = Integer.parseInt(parts[1]);
                        int right = Integer.parseInt(parts[2]);
                        if (left < -4000 || left > 2000 || right < -4000 || right > 2000) throw new IllegalArgumentException();
                        dp.setInputGainbyChannel(0, left / 100.0f);
                        dp.setInputGainbyChannel(1, right / 100.0f);
                        logGainReadback(dp);
                    } else if (parts[0].equals("preamp") && parts.length == 2) {
                        int mb = Integer.parseInt(parts[1]);
                        if (mb < -2000 || mb > 2000) throw new IllegalArgumentException();
                        dp.setInputGainAllChannelsTo(mb / 100.0f);
                    } else if (parts[0].equals("band") && parts.length == 3) {
                        int index = Integer.parseInt(parts[1]);
                        int mb = Integer.parseInt(parts[2]);
                        if (index < 0 || index >= 31 || mb < -1500 || mb > 1500) throw new IllegalArgumentException();
                        bands[index] = mb;
                        applyBands(dp, bands, clarity, bass);
                    } else throw new IllegalArgumentException("command");
                    System.out.println("OK");
                } catch (RuntimeException e) { System.out.println("ERR effect " + e.getClass().getSimpleName()); }
            }
        } catch (RuntimeException | java.io.IOException e) {
            System.out.println("ERR init " + e.getClass().getSimpleName());
        } finally {
            if (surround != null) {
                try { if (surround.hasControl()) surround.setEnabled(false); } catch (RuntimeException ignored) {}
                surround.release();
            }
            if (ambience != null) {
                try { if (ambience.hasControl()) ambience.setEnabled(false); } catch (RuntimeException ignored) {}
                ambience.release();
            }
            if (dp != null) {
                try { if (enabledByUs && dp.hasControl()) dp.setEnabled(false); }
                catch (RuntimeException ignored) {}
                dp.release();
            }
        }
    }
}

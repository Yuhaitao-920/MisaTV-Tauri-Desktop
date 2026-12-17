package com.github.catvod.crawler;

import android.util.Log;

import java.io.File;
import java.io.FileOutputStream;
import java.text.SimpleDateFormat;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Date;
import java.util.List;
import java.util.Locale;

/**
 * TVBox / CatVod 蜘蛛的调试日志宿主类。加固壳 payload 常静态调用 SpiderDebug.log，
 * 缺失时会在真实实现类加载阶段抛 NoClassDefFoundError。
 *
 * 日志同时写 logcat 与 <app_data>/logs/misatv-YYYY-MM-DD.log，与 Rust 侧共用同一目录；
 * 超过 7 天的文件在设置目录时清理。
 */
public class SpiderDebug {

    private static final int MAX_RECENT = 16;
    private static final int MAX_LINE_LEN = 240;
    private static final long KEEP_MS = 7L * 24 * 60 * 60 * 1000;
    private static final ArrayDeque<String> RECENT = new ArrayDeque<>();
    private static final String TAG = "CatVodSpider";
    private static volatile File logDir;

    public SpiderDebug() {
    }

    /** 由 SpiderHost 启动时调用，指向 Tauri 的 app_data_dir/logs。 */
    public static synchronized void setLogDir(File dir) {
        logDir = dir;
        cleanup(dir);
    }

    private static void cleanup(File dir) {
        if (dir == null || !dir.isDirectory()) return;
        File[] files = dir.listFiles((d, name) -> name.startsWith("misatv-") && name.endsWith(".log"));
        if (files == null) return;
        long cutoff = System.currentTimeMillis() - KEEP_MS;
        for (File file : files) {
            if (file.lastModified() < cutoff) {
                try { file.delete(); } catch (Throwable ignored) {}
            }
        }
    }

    /** 加固壳启动时会探测上百个本地端口找 Go 代理，失败日志刷屏且拖慢 IO，直接丢弃。 */
    private static boolean isNoise(String s) {
        if (s == null) return true;
        if (s.contains("127.0.0.1") && (s.contains("ConnectException") || s.contains("Connection refused"))) return true;
        if (s.contains("InterruptedIOException")) return true;
        if (s.contains("Connection reset")) return true;
        return false;
    }

    private static synchronized void record(String message) {
        if (message == null) return;
        String clean = message.replace('\r', ' ').replace('\n', ' ').trim();
        if (clean.isEmpty() || isNoise(clean)) return;
        clean = clean.replaceAll("(?i)(BDUSS|STOKEN|__puus|randsk)=([^;\\s&\"']+)", "$1=***");
        if (clean.length() > MAX_LINE_LEN) clean = clean.substring(0, MAX_LINE_LEN) + "...";
        while (RECENT.size() >= MAX_RECENT) RECENT.removeFirst();
        RECENT.addLast(clean);
        write(clean);
    }

    private static void write(String line) {
        File dir = logDir;
        if (dir == null) return;
        try {
            if (!dir.isDirectory() && !dir.mkdirs()) return;
            long now = System.currentTimeMillis();
            String day = new SimpleDateFormat("yyyy-MM-dd", Locale.US).format(new Date(now));
            String ts = new SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US).format(new Date(now));
            File file = new File(dir, "misatv-" + day + ".log");
            try (FileOutputStream out = new FileOutputStream(file, true)) {
                out.write((ts + " [INFO] [spider] " + line + "\n").getBytes("UTF-8"));
            }
        } catch (Throwable ignored) {
            // 日志写入失败不能影响蜘蛛运行
        }
    }

    public static synchronized void clearRecent() {
        RECENT.clear();
    }

    public static synchronized List<String> drainRecent() {
        List<String> out = new ArrayList<>(RECENT);
        RECENT.clear();
        return out;
    }

    public static void log(String message) {
        if (message != null) Log.d(TAG, message);
        if (message != null) record(message);
    }

    public static void log(Throwable throwable) {
        if (throwable != null) Log.w(TAG, throwable);
        if (throwable != null) record(throwable.toString());
    }

    public static void trace(String message, Throwable throwable) {
        if (throwable != null) Log.w(TAG, message, throwable);
        if (throwable != null) record((message != null ? message + ": " : "") + throwable.toString());
    }

    public static String ec(int code) {
        return String.valueOf(code);
    }
}

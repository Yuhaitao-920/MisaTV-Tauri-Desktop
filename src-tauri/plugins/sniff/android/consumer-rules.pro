# 宿主侧 catvod 桩类由加固壳 jar 反射使用，必须保名
-keep class com.github.catvod.crawler.** { *; }
-keep class com.misatv.plugin.spider.** { *; }
-keep class com.github.catvod.spider.** { *; }
# 加固壳解密出的真实蜘蛛只被外部 dex 反射链接这些宿主库，R8 看不到引用会裁掉，必须保名
-keep class okhttp3.** { *; }
-keep class okio.** { *; }
-keep class com.google.gson.** { *; }
-keep class org.jsoup.** { *; }
-keep class com.alibaba.fastjson.** { *; }
-dontwarn okhttp3.**
-dontwarn okio.**
-dontwarn org.jsoup.**
-dontwarn com.alibaba.fastjson.**

import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.misatv.plugin.spider"
    compileSdk = 36

    defaultConfig {
        minSdk = 24
        consumerProguardFiles("consumer-rules.pro")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = false
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.annotation:annotation:1.7.1")
    // 加固壳解密出的真实蜘蛛跑在宿主 ClassLoader 链上，直接引用 TVBox 宿主库。
    // 这些类宿主代码自身不引用，只被外部 dex 链接，必须真正打进 APK 的 dex。
    // 用 libs/*.jar 本地依赖（CI 预下载）而非 Maven 坐标：tauri android build 的
    // android-studio-script 会重新生成主 app 的 build.gradle.kts，注入到 gen 目录的依赖会被覆盖，
    // 但 plugins/spider/android 下的文件不受影响。
    // OkHttp 固定 3.12.x：壳按 3.x API 编译，4.x 会 NoSuchMethodError。
    implementation(fileTree(mapOf("dir" to "libs", "include" to listOf("*.jar"))))
    implementation(project(":tauri-android"))
}

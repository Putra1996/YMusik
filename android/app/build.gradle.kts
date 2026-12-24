plugins {
    id("com.android.application")
}

android {
    namespace = "io.github.putra1996.aeri"
    compileSdk = 34

    defaultConfig {
        applicationId = "io.github.putra1996.aeri"
        minSdk = 26
        targetSdk = 34
        versionCode = 1
        // Mengikuti `version` di Cargo.toml.
        versionName = "0.5.5"
    }

    // NativeActivity memuat pustaka dari APK lewat path biasa, jadi pustakanya harus
    // benar-benar ada di dalam APK dan bisa diekstrak (bukan mmap langsung dari zip).
    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }

    buildTypes {
        getByName("debug") {
            isMinifyEnabled = false
        }
    }
}

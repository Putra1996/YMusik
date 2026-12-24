// Satu modul: aplikasinya sendiri. Kode Rust dibangun terpisah oleh `cargo ndk` dan
// diletakkan di app/src/main/jniLibs (lihat .github/workflows/android-apk.yml).
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "Aeri"
include(":app")

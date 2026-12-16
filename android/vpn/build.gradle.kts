plugins {
    id("com.android.library")
}

android {
    namespace = "org.proyectocondor.vpn"
    compileSdk = 36
    ndkVersion = "27.3.13750724"

    defaultConfig {
        // Android 5.0, the lowest the Rust toolchain targets: the audience keeps phones for years.
        minSdk = 21
        // Empty until condor-backend is live: candidates then wait on the phone.
        buildConfigField("String", "CONDOR_API_BASE", "\"${providers.gradleProperty("condorApiBase").getOrElse("")}\"")
        consumerProguardFiles("proguard-rules.pro")
    }

    buildFeatures {
        buildConfig = true
    }

    sourceSets["main"].apply {
        // Built by tools/build-android-libs.sh, not committed.
        kotlin.srcDir("generated/kotlin")
        jniLibs.srcDir("generated/jniLibs")
        // The same list and popular-domains file iOS ships.
        assets.srcDir("../../tests/fixtures/lists")
        assets.srcDir("../../data")
    }

    androidResources {
        ignoreAssetsPattern = "README.md"
    }
}

dependencies {
    // The UniFFI Kotlin bindings call the Rust library through JNA.
    api("net.java.dev.jna:jna:5.19.1@aar")
}

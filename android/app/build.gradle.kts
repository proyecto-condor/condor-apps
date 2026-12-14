plugins {
    id("com.android.application")
}

android {
    namespace = "org.proyectocondor.app"
    compileSdk = 36

    defaultConfig {
        applicationId = "org.proyectocondor.app"
        minSdk = 21
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        }
    }

    // JNA uses java.util.function, which Android only has from 7.
    compileOptions {
        isCoreLibraryDesugaringEnabled = true
    }

    // One APK per processor: a phone only downloads the library it can run.
    splits {
        abi {
            isEnable = true
            reset()
            include("armeabi-v7a", "arm64-v8a", "x86_64")
            isUniversalApk = true
        }
    }
}

dependencies {
    implementation(project(":vpn"))
    coreLibraryDesugaring("com.android.tools:desugar_jdk_libs_minimal:2.1.5")
}

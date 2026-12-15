plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

val repository = rootProject.projectDir.parentFile
val generated = layout.buildDirectory.dir("generated")
val rustInputs = fileTree(repository.resolve("crates")) {
    include("**/*.rs", "**/Cargo.toml", "**/uniffi.toml")
}

android {
    namespace = "org.proyectocondor.core"
    compileSdk = 36
    ndkVersion = "29.0.14206865"
    defaultConfig {
        minSdk = 26
        consumerProguardFiles("consumer-rules.pro")
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    sourceSets.getByName("main") {
        java.srcDir(generated.map { it.dir("kotlin") })
        jniLibs.srcDir(generated.map { it.dir("jniLibs") })
    }
    lint {
        warningsAsErrors = true
        abortOnError = true
    }
    testOptions.unitTests.all {
        it.systemProperty("jna.library.path", repository.resolve("target/debug").absolutePath)
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
        allWarningsAsErrors.set(true)
    }
}

val generateBindings by tasks.registering(Exec::class) {
    workingDir(repository)
    inputs.files(rustInputs, repository.resolve("Cargo.lock"), repository.resolve("Cargo.toml"), repository.resolve("rust-toolchain.toml"), repository.resolve("tools/build_android_core.py"))
    outputs.dir(generated.map { it.dir("kotlin") })
    outputs.file(repository.resolve("target/debug/libcondor_ffi.${if (System.getProperty("os.name").contains("Mac")) "dylib" else "so"}"))
    commandLine("python3", "tools/build_android_core.py", "bindings")
}

val buildNative by tasks.registering(Exec::class) {
    dependsOn(generateBindings)
    workingDir(repository)
    inputs.files(rustInputs, repository.resolve("Cargo.lock"), repository.resolve("Cargo.toml"), repository.resolve("rust-toolchain.toml"), repository.resolve("tools/build_android_core.py"))
    outputs.dir(generated.map { it.dir("jniLibs") })
    commandLine("python3", "tools/build_android_core.py", "android", "--ndk", android.ndkDirectory.absolutePath)
}

tasks.named("preBuild") { dependsOn(buildNative) }

dependencies {
    implementation("androidx.annotation:annotation:1.11.0")
    api("net.java.dev.jna:jna:5.19.1@aar")
    testImplementation("net.java.dev.jna:jna:5.19.1")
    testImplementation("junit:junit:4.13.2")
}

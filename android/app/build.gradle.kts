import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    kotlin("android")
}

val repoRoot = rootProject.projectDir.parentFile
val rustBuildScript = repoRoot.resolve("scripts/android-build-native.sh")
val selectedAbis = providers.environmentVariable("SUZAKU_ANDROID_ABIS")
    .orNull?.split(',')?.map(String::trim).orEmpty()

android {
    namespace = "dev.suzaku.android.ime"
    compileSdk = 35
    ndkVersion = "28.0.13004108"

    defaultConfig {
        applicationId = "dev.suzaku.android.ime"
        minSdk = 29
        targetSdk = 35
        versionCode = 68
        versionName = "0.11.9"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        ndk { abiFilters += selectedAbis }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // Standalone cargo builds may have left libraries here for other ABIs/profiles.
    sourceSets {
        getByName("main").jniLibs.setSrcDirs(emptyList<File>())
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

abstract class RustJniBuild : Exec() {
    @get:OutputDirectory
    abstract val libraries: DirectoryProperty
}

androidComponents.onVariants { variant ->
    val profile = if (variant.buildType == "release") "release" else "debug"
    val build = tasks.register<RustJniBuild>("build${variant.name.replaceFirstChar(Char::uppercase)}Rust") {
        group = "build"
        workingDir = repoRoot
        commandLine("bash", rustBuildScript.absolutePath)
        environment("SUZAKU_ANDROID_PROFILE", profile)
        // Cargo tracks Rust inputs, including embedded dictionaries and build scripts.
        outputs.upToDateWhen { false }
        doFirst {
            environment("SUZAKU_ANDROID_JNI_DIR", libraries.get().asFile.absolutePath)
        }
    }
    variant.sources.jniLibs!!.addGeneratedSourceDirectory(build, RustJniBuild::libraries)
}

dependencies {
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test:runner:1.6.2")
}

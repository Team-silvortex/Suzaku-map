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

    buildFeatures { buildConfig = true }

    // List only the interface translations in Android's app-language picker.
    // English, Pinyin and Romaji input remain independently selectable.
    androidResources { generateLocaleConfig = true }

    // The keyboard and its settings can use a different language from the
    // host app. Keep both translations available without a download.
    bundle {
        language {
            enableSplit = false
        }
    }

    defaultConfig {
        buildConfigField("boolean", "ASSISTANT_ONLINE", "true")
        applicationId = "dev.suzaku.android.ime"
        minSdk = 29
        targetSdk = 35
        versionCode = 75
        versionName = "0.12.6"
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
        // Personal sideloads use the local development certificate but no
        // debugger, test editors, production ID or production signing key.
        create("preview") {
            initWith(getByName("release"))
            applicationIdSuffix = ".preview"
            buildConfigField("boolean", "ASSISTANT_ONLINE", "false")
            signingConfig = signingConfigs.getByName("debug")
            isDebuggable = false
        }
        // Keep the existing online trial ID and certificate for in-place updates.
        // Its permissions match the regular app. The offline build stays separate.
        create("online") {
            initWith(getByName("preview"))
            applicationIdSuffix = ".online"
            buildConfigField("boolean", "ASSISTANT_ONLINE", "true")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // Standalone cargo builds may have left libraries here for other ABIs/profiles.
    sourceSets {
        getByName("main").jniLibs.setSrcDirs(emptyList<File>())
        // Replay the same synthetic choices as the desktop editor. Test APK only.
        getByName("androidTest").assets.srcDir(repoRoot.resolve("tests/fixtures/typing"))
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
    val profile = if (variant.buildType == "debug") "debug" else "release"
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

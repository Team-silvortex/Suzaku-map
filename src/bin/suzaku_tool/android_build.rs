//! Build only the JNI library. The Android IME owns its own view hierarchy.
use super::{
    android_toolchain as toolchain, check_exit_status, command, is_executable_file, repo_root,
};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn shell_path(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

pub(super) fn print_env() -> i32 {
    let sdk = toolchain::sdk_root();
    if !sdk.is_dir() {
        eprintln!("Android SDK not found: {}", sdk.display());
        return 1;
    }
    let java = toolchain::java_home();
    if !toolchain::is_jdk_home(&java) {
        eprintln!(
            "JDK not found (both java and javac are required): {}",
            java.display()
        );
        return 1;
    }
    let ndk = match toolchain::ndk_home(&sdk) {
        Ok(ndk) => ndk,
        Err(err) => {
            eprintln!("{err}");
            return 1;
        }
    };
    println!("export ANDROID_SDK_ROOT={}", shell_path(&sdk));
    println!("export ANDROID_HOME={}", shell_path(&sdk));
    println!("export JAVA_HOME={}", shell_path(&java));
    println!("export ANDROID_NDK_HOME={}", shell_path(&ndk));
    println!(
        "export SUZAKU_ANDROID_NDK_BIN={}",
        shell_path(&toolchain::ndk_bin(&ndk))
    );
    println!(
        r#"export PATH={}:{}:"$PATH""#,
        shell_path(&java.join("bin")),
        shell_path(&sdk.join("platform-tools"))
    );
    0
}

pub(super) fn run(release: bool) -> i32 {
    match build(release) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}

fn profile(release: bool, configured: Option<&str>) -> Result<&'static str, String> {
    match (release, configured) {
        (true, _) | (_, Some("release")) => Ok("release"),
        (_, None | Some("debug")) => Ok("debug"),
        (_, Some(other)) => Err(format!(
            "Unsupported SUZAKU_ANDROID_PROFILE: {other} (expected debug or release)"
        )),
    }
}

fn build(release: bool) -> Result<(), String> {
    let root = repo_root()?;
    let profile = profile(release, env::var("SUZAKU_ANDROID_PROFILE").ok().as_deref())?;
    let targets = toolchain::targets(env::var("SUZAKU_ANDROID_ABIS").ok().as_deref())?;
    let ndk = toolchain::ndk_home(&toolchain::sdk_root())?;
    let bin = toolchain::ndk_bin(&ndk);
    let target_dir = root.join(env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| "target".into()));
    let jni_dir = root.join(
        env::var_os("SUZAKU_ANDROID_JNI_DIR")
            .unwrap_or_else(|| "android/app/src/main/jniLibs".into()),
    );
    for spec in targets {
        let mut cmd = command("cargo").ok_or("cargo command not found")?;
        configure(&mut cmd, &spec, &bin, profile)?;
        let status = cmd
            .current_dir(&root)
            .arg("--target-dir")
            .arg(&target_dir)
            .status()
            .map_err(|e| format!("cargo build failed for {}: {e}", spec.abi))?;
        check_exit_status(&status, &format!("cargo build for {}", spec.abi))?;

        let library = target_dir
            .join(spec.rust_target)
            .join(profile)
            .join("libsuzaku_map.so");
        let dest = jni_dir.join(spec.abi);
        fs::create_dir_all(&dest).map_err(|e| format!("create {}: {e}", dest.display()))?;
        fs::copy(&library, dest.join("libsuzaku_map.so"))
            .map_err(|e| format!("copy {} into {}: {e}", library.display(), dest.display()))?;
        println!("{} ({profile}) → {}", spec.abi, dest.display());
    }
    Ok(())
}

fn configure(
    cmd: &mut Command,
    spec: &toolchain::AndroidTarget,
    bin: &Path,
    profile: &str,
) -> Result<(), String> {
    let clang = bin.join(spec.clang);
    let ar = bin.join("llvm-ar");
    for tool in [&clang, &ar] {
        if !is_executable_file(tool) {
            return Err(format!("Missing NDK tool: {}", tool.display()));
        }
    }

    // Cargo's linker does not set cc-rs's compiler for native dependencies
    // such as ring. Target-specific names leave host build scripts untouched.
    let suffix = spec.rust_target.replace('-', "_");
    cmd.args([
        "build",
        "--locked",
        "--lib",
        "--no-default-features",
        "--target",
        spec.rust_target,
    ])
    .env(
        format!("CARGO_TARGET_{}_LINKER", suffix.to_ascii_uppercase()),
        &clang,
    )
    .env(format!("CC_{suffix}"), clang)
    .env(format!("AR_{suffix}"), ar);
    if profile == "release" {
        cmd.arg("--release");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::unique_test_dir;

    #[test]
    fn abi_selection_validates_the_whole_list_before_building() {
        assert_eq!(toolchain::targets(None).unwrap().len(), 4);
        let subset = toolchain::targets(Some(" x86_64, arm64-v8a,x86_64 ")).unwrap();
        assert_eq!(subset.len(), 2);
        assert_eq!(subset[0].rust_target, "x86_64-linux-android");
        assert_eq!(subset[1].rust_target, "aarch64-linux-android");
        for value in [
            "",
            "  ",
            "x86,",
            "x86,host",
            "arm64",
            "aarch64-linux-android",
        ] {
            assert!(toolchain::targets(Some(value)).is_err(), "{value}");
        }
    }

    #[test]
    fn profile_controls_compilation_and_output_together() {
        assert_eq!(profile(false, None).unwrap(), "debug");
        assert_eq!(profile(true, Some("debug")).unwrap(), "release");
        assert_eq!(profile(false, Some("release")).unwrap(), "release");
        assert!(profile(false, Some("dev")).is_err());
    }

    #[test]
    fn sdk_discovery_ranks_installed_toolchains_numerically() {
        let root = unique_test_dir("android-ndk");
        fs::create_dir_all(root.join("29.0.1")).unwrap();
        for version in ["28.9.2", "28.10.2", "misc"] {
            fs::create_dir_all(toolchain::ndk_bin(&root.join(version))).unwrap();
        }
        assert_eq!(toolchain::latest_ndk(&root).unwrap(), root.join("28.10.2"));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn android_uses_target_specific_ndk_tools_and_only_builds_the_library() {
        use std::ffi::OsStr;
        use std::os::unix::fs::PermissionsExt;

        let bin = unique_test_dir("ndk bin");
        let spec = toolchain::targets(Some("x86_64")).unwrap()[0];
        fs::create_dir_all(&bin).unwrap();
        let clang = bin.join(spec.clang);
        let ar = bin.join("llvm-ar");
        for file in [&clang, &ar] {
            fs::write(file, b"").unwrap();
            fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
        }

        for profile in ["debug", "release"] {
            let mut cmd = Command::new("cargo");
            configure(&mut cmd, &spec, &bin, profile).unwrap();
            let args: Vec<_> = cmd.get_args().collect();
            assert_eq!(
                args.contains(&OsStr::new("--release")),
                profile == "release"
            );
            assert!(args.contains(&OsStr::new("--lib")));
            assert!(args.contains(&OsStr::new("--no-default-features")));
            assert!(!args.contains(&OsStr::new("gpu")));
            assert!(args.contains(&OsStr::new("x86_64-linux-android")));
            let env = cmd.get_envs().collect::<std::collections::BTreeMap<_, _>>();
            for key in [
                "CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER",
                "CC_x86_64_linux_android",
            ] {
                assert_eq!(env[OsStr::new(key)], Some(clang.as_os_str()));
            }
            assert_eq!(
                env[OsStr::new("AR_x86_64_linux_android")],
                Some(ar.as_os_str())
            );
            assert!(!env.contains_key(OsStr::new("CC")));
        }
        fs::remove_dir_all(bin).unwrap();
    }
}

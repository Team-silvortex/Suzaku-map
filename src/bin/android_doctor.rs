use std::env;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

#[path = "suzaku_tool/android_toolchain.rs"]
mod android_toolchain;

fn command_exists(name: &str) -> bool {
    resolve_command_path(name).is_some()
}

fn resolve_command_path(name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains('/') || name.contains('\\') {
        return None;
    }

    env::var_os("PATH").and_then(|value| {
        env::split_paths(&value).find_map(|dir| {
            if !dir.is_absolute() {
                return None;
            }
            let candidate = dir.join(name);
            if is_executable_file(&candidate) {
                Some(candidate)
            } else {
                None
            }
        })
    })
}

fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        let mode = std::fs::metadata(path)
            .ok()
            .map(|metadata| metadata.permissions().mode())
            .unwrap_or(0);
        mode & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn command(name: &str) -> Option<Command> {
    resolve_command_path(name).map(Command::new)
}

fn run_and_capture(cmd: &str, args: &[&str]) -> Option<String> {
    command(cmd)?.args(args).output().ok().and_then(|output| {
        if output.status.success() {
            Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            None
        }
    })
}

fn main() {
    let sdk_root = android_toolchain::sdk_root();
    let java_home = android_toolchain::java_home();
    println!("Suzaku Android Doctor");
    println!(
        "ANDROID_HOME={}",
        env::var("ANDROID_HOME").unwrap_or_else(|_| "<unset>".to_string())
    );
    println!(
        "ANDROID_SDK_ROOT={}",
        env::var("ANDROID_SDK_ROOT").unwrap_or_else(|_| "<unset>".to_string())
    );
    println!(
        "ANDROID_NDK_HOME={}",
        env::var("ANDROID_NDK_HOME").unwrap_or_else(|_| "<unset>".to_string())
    );
    println!("resolved_sdk_root={}", sdk_root.display());
    println!("resolved_java_home={}", java_home.display());
    println!(
        "java-home-has-compiler={}",
        android_toolchain::is_jdk_home(&java_home)
    );
    let ndk = android_toolchain::ndk_home(&sdk_root);
    match &ndk {
        Ok(path) => println!("detected_ndk_home={}", path.display()),
        Err(error) => println!("detected_ndk_home=<missing> ({error})"),
    }
    let abis = env::var("SUZAKU_ANDROID_ABIS").ok();
    let targets = match android_toolchain::targets(abis.as_deref()) {
        Ok(targets) => targets,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };
    if let Ok(ndk) = ndk {
        let bin = android_toolchain::ndk_bin(&ndk);
        println!("llvm-ar={}", is_executable_file(&bin.join("llvm-ar")));
        for target in &targets {
            println!(
                "{}={}",
                target.clang,
                is_executable_file(&bin.join(target.clang))
            );
        }
    }
    println!("java={}", command_exists("java"));
    println!("javac={}", command_exists("javac"));
    println!("adb={}", command_exists("adb"));
    println!("sdkmanager={}", command_exists("sdkmanager"));
    println!("gradle={}", command_exists("gradle"));
    println!("gradle-wrapper={}", Path::new("android/gradlew").is_file());

    let installed_targets =
        run_and_capture("rustup", &["target", "list", "--installed"]).unwrap_or_default();
    println!("rust-targets={}", installed_targets.replace('\n', ", "));
    let missing_targets = targets
        .iter()
        .map(|target| target.rust_target)
        .filter(|target| !installed_targets.lines().any(|line| line == *target))
        .collect::<Vec<_>>();
    println!(
        "missing-rust-targets={}",
        if missing_targets.is_empty() {
            "<none>".to_string()
        } else {
            missing_targets.join(", ")
        }
    );
}

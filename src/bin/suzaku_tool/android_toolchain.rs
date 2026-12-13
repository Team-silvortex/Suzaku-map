//! Shared by the native builder and the read-only Android doctor.
use super::{is_executable_file, resolve_command_path};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) fn sdk_root() -> PathBuf {
    env::var_os("ANDROID_SDK_ROOT")
        .or_else(|| env::var_os("ANDROID_HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if cfg!(target_os = "linux") {
                PathBuf::from(env::var_os("HOME").unwrap_or_default()).join("Android/Sdk")
            } else {
                PathBuf::from("/opt/homebrew/share/android-commandlinetools")
            }
        })
}

pub(super) fn java_home() -> PathBuf {
    env::var_os("JAVA_HOME")
        .map(PathBuf::from)
        .filter(|path| is_jdk_home(path))
        .or_else(|| {
            ["javac", "java"].into_iter().find_map(|command| {
                let binary = fs::canonicalize(resolve_command_path(command)?).ok()?;
                let home = binary.parent()?.parent()?;
                is_jdk_home(home).then(|| home.to_path_buf())
            })
        })
        .unwrap_or_else(|| {
            PathBuf::from("/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home")
        })
}

pub(super) fn is_jdk_home(path: &Path) -> bool {
    is_executable_file(&path.join("bin/java")) && is_executable_file(&path.join("bin/javac"))
}

pub(super) fn ndk_bin(ndk: &Path) -> PathBuf {
    let host_tag = if cfg!(target_os = "macos") {
        "darwin-x86_64"
    } else if cfg!(target_os = "linux") {
        "linux-x86_64"
    } else {
        "windows-x86_64"
    };
    ndk.join("toolchains/llvm/prebuilt")
        .join(host_tag)
        .join("bin")
}

pub(super) fn ndk_home(sdk: &Path) -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("ANDROID_NDK_HOME") {
        let ndk = PathBuf::from(path);
        if !ndk_bin(&ndk).is_dir() {
            return Err(format!(
                "NDK LLVM toolchain not found: {}",
                ndk_bin(&ndk).display()
            ));
        }
        return Ok(ndk);
    }
    latest_ndk(&sdk.join("ndk"))
}

pub(super) fn latest_ndk(root: &Path) -> Result<PathBuf, String> {
    fs::read_dir(root)
        .map_err(|e| format!("unable to read {}: {e}", root.display()))?
        .flatten()
        .filter_map(|entry| {
            let version = entry
                .file_name()
                .to_str()?
                .split('.')
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            let path = entry.path();
            ndk_bin(&path).is_dir().then_some((version, path))
        })
        .max()
        .map(|(_, path)| path)
        .ok_or_else(|| format!("no usable NDK under {}", root.display()))
}

#[derive(Clone, Copy, Debug)]
pub(super) struct AndroidTarget {
    pub abi: &'static str,
    pub rust_target: &'static str,
    pub clang: &'static str,
}

const TARGETS: [AndroidTarget; 4] = [
    AndroidTarget {
        abi: "arm64-v8a",
        rust_target: "aarch64-linux-android",
        clang: "aarch64-linux-android29-clang",
    },
    AndroidTarget {
        abi: "armeabi-v7a",
        rust_target: "armv7-linux-androideabi",
        clang: "armv7a-linux-androideabi29-clang",
    },
    AndroidTarget {
        abi: "x86",
        rust_target: "i686-linux-android",
        clang: "i686-linux-android29-clang",
    },
    AndroidTarget {
        abi: "x86_64",
        rust_target: "x86_64-linux-android",
        clang: "x86_64-linux-android29-clang",
    },
];

pub(super) fn targets(abis: Option<&str>) -> Result<Vec<AndroidTarget>, String> {
    let Some(abis) = abis else {
        return Ok(TARGETS.to_vec());
    };
    let mut selected = Vec::new();
    for abi in abis.split(',').map(str::trim) {
        let spec = TARGETS.iter().find(|spec| spec.abi == abi).ok_or_else(|| {
            format!("Invalid SUZAKU_ANDROID_ABIS entry {abi:?}, expected arm64-v8a, armeabi-v7a, x86 or x86_64")
        })?;
        if !selected.iter().any(|item: &AndroidTarget| item.abi == abi) {
            selected.push(*spec);
        }
    }
    Ok(selected)
}

#!/usr/bin/env bash
set -euo pipefail
suzaku_package_test_scripts=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
suzaku_package_test_output=$(realpath -- "${1:?Usage: test-linux-package.sh OUTPUT_DIRECTORY}")
suzaku_package_test_tmp=$(mktemp -d /tmp/suzaku-package-test.XXXXXX)
trap 'rm -r -- "$suzaku_package_test_tmp"' EXIT
shopt -s nullglob
check_distribution_binaries() {
  local directory=$1 binary
  for binary in panel linux_ime_host linux_ime_probe suzaku_tool; do
    if [[ ! -f "$directory/$binary" || -L "$directory/$binary" || ! -x "$directory/$binary" ]]; then
      printf 'Expected an executable regular file: %s/%s\n' "$directory" "$binary" >&2
      return 1
    fi
    readelf -h "$directory/$binary" >/dev/null
    readelf -SW "$directory/$binary" | awk '/[[:space:]]\.symtab[[:space:]]/ {found=1} END {exit found}' || {
      printf 'Cannot verify stripped executable: %s/%s\n' "$directory" "$binary" >&2
      return 1
    }
  done
}
check_fontdue_notices() {
  local docs="$1/share/doc/suzaku" source="$suzaku_package_test_scripts/../vendor/fontdue"
  local version file
  version=$(jq -er '.[] | select(.name == "fontdue" and .source == null) | .version' "$docs/dependencies.json")
  for file in NOTICE-SUZAKU.md LICENSE-APACHE LICENSE-MIT LICENSE-ZLIB licenses/rust-lang/libm licenses/xi-editor/xi-unicode; do
    cmp -- "$source/$file" "$docs/licenses/fontdue-$version/$file" || return 1
  done
}
check_distribution_icons() {
  local icons="$1/share/icons/hicolor" source="$suzaku_package_test_scripts/../src/assets/icons"
  local size asset path
  for size in 32x32 scalable; do
    asset=suzaku-bird.svg
    if [[ $size == 32x32 ]]; then asset=suzaku-small.svg; fi
    path="$icons/$size/apps/dev.suzaku.Suzaku.svg"
    if [[ ! -f "$path" || -L "$path" ]] || ! cmp -- "$source/$asset" "$path"; then
      printf 'Missing or mismatched Suzaku icon: %s\n' "$path" >&2
      return 1
    fi
  done
}
suzaku_package_test_pack_names=(
  en-outdoors zh-Hans-outdoors ja-rail en-study zh-Hans-study en-cooking zh-Hans-cooking
  en-travel zh-Hans-travel en-work zh-Hans-work
  en-family zh-Hans-family ja-family
  en-shopping zh-Hans-shopping
  en-internet zh-Hans-internet ja-internet
  ja-shopping ja-travel ja-work
  ja-study ja-cooking ja-outdoors
)
PYTHONDONTWRITEBYTECODE=1 python3 "$suzaku_package_test_scripts/test-offline-pack-shipping.py"
PYTHONDONTWRITEBYTECODE=1 python3 "$suzaku_package_test_scripts/test-package-docs.py"
suzaku_package_test_checksums=("$suzaku_package_test_output/"*.sha256)
suzaku_package_test_artifacts=("$suzaku_package_test_output/"*.tar.gz "$suzaku_package_test_output/"*.deb)
((${#suzaku_package_test_artifacts[@]} > 0)) || { printf 'No packages found.\n' >&2; exit 1; }
for suzaku_package_test_artifact in "${suzaku_package_test_artifacts[@]}"; do
  test -s "$suzaku_package_test_artifact.sha256" || {
    printf 'Missing package checksum: %s.sha256\n' "$suzaku_package_test_artifact" >&2; exit 1;
  }
  suzaku_package_test_expected=$(cd -- "$suzaku_package_test_output" && sha256sum "$(basename -- "$suzaku_package_test_artifact")")
  [[ $(<"$suzaku_package_test_artifact.sha256") == "$suzaku_package_test_expected" ]] || {
    printf 'Checksum does not identify the expected artifact: %s\n' "$suzaku_package_test_artifact" >&2; exit 1;
  }
done
((${#suzaku_package_test_checksums[@]} == ${#suzaku_package_test_artifacts[@]})) || {
  printf 'Unexpected checksum without a package.\n' >&2; exit 1;
}
for suzaku_package_test_tar in "$suzaku_package_test_output/"*.tar.gz; do
  suzaku_package_test_extract=$(mktemp -d "$suzaku_package_test_tmp/tar.XXXXXX")
  # This test consumes packages built by this repository, not arbitrary downloaded archives.
  tar -tzf "$suzaku_package_test_tar" | awk '/^\// || /(^|\/)\.\.(\/|$)/ {bad=1} END {exit bad}'
  tar --no-same-owner -xzf "$suzaku_package_test_tar" -C "$suzaku_package_test_extract"
  suzaku_package_test_roots=("$suzaku_package_test_extract/"*)
  ((${#suzaku_package_test_roots[@]} == 1))
  suzaku_package_test_tree=${suzaku_package_test_roots[0]}
  (cd -- "$suzaku_package_test_tree" && sha256sum --quiet -c SHA256SUMS)
  PYTHONDONTWRITEBYTECODE=1 python3 "$suzaku_package_test_scripts/package-docs.py" check \
    --repo "$suzaku_package_test_scripts/.." --tree "$suzaku_package_test_tree" --layout tar
  jq -e '.format == 1 and .models_bundled == false and .user_data_bundled == false' "$suzaku_package_test_tree/manifest.json" >/dev/null
  for suzaku_package_test_crate in wgpu winit ksni reqwest rustls; do
    jq -e --arg crate "$suzaku_package_test_crate" 'any(.[]; .name == $crate)' "$suzaku_package_test_tree/share/doc/suzaku/dependencies.json" >/dev/null
  done
  suzaku_package_test_winit=$(jq -r '.[] | select(.name == "winit") | .version' "$suzaku_package_test_tree/share/doc/suzaku/dependencies.json")
  test -s "$suzaku_package_test_tree/share/doc/suzaku/licenses/winit-$suzaku_package_test_winit/LICENSE"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/licenses/winit-$suzaku_package_test_winit/NOTICE-SUZAKU.md"
  check_fontdue_notices "$suzaku_package_test_tree"
  check_distribution_binaries "$suzaku_package_test_tree/bin"
  check_distribution_icons "$suzaku_package_test_tree"
  "$suzaku_package_test_tree/bin/suzaku_tool" --version
  test -s "$suzaku_package_test_tree/share/doc/suzaku/model-providers.md"
  test -s "$suzaku_package_test_tree/model-providers.md"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/ibus-candidates.md"
  test -s "$suzaku_package_test_tree/ibus-candidates.md"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/translation.md"
  test -s "$suzaku_package_test_tree/translation.md"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/interface-languages.md"
  test -s "$suzaku_package_test_tree/interface-languages.md"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/SECURITY.md"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/docs/known-limitations.md"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/docs/privacy.md"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/docs/functional-network.md"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/docs/functional-network.mmd"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/docs/functional-tensor.json"
  test -s "$suzaku_package_test_tree/share/doc/suzaku/docs/bug-audit-2026-09-13.md"
  python3 "$suzaku_package_test_scripts/check-package-audit-links.py" \
    "$suzaku_package_test_tree/share/doc/suzaku" "$suzaku_package_test_tree/README.md" \
    "$suzaku_package_test_tree/model-providers.md" "$suzaku_package_test_tree/ibus-candidates.md" \
    "$suzaku_package_test_tree/translation.md" "$suzaku_package_test_tree/interface-languages.md"
  suzaku_package_test_version=$(jq -r '.version' "$suzaku_package_test_tree/manifest.json")
  test -s "$suzaku_package_test_tree/share/doc/suzaku/docs/releases/$suzaku_package_test_version.md"
  "$suzaku_package_test_tree/bin/suzaku_tool" data --help
  "$suzaku_package_test_tree/bin/suzaku_tool" pack --help
  "$suzaku_package_test_tree/bin/suzaku_tool" pack catalog |
    jq -e --argjson expected "${#suzaku_package_test_pack_names[@]}" 'length == $expected' >/dev/null
  test -s "$suzaku_package_test_tree/share/suzaku/offline-pack-sdk/suzaku_pack.py"
  test -s "$suzaku_package_test_tree/share/suzaku/offline-pack-sdk/README.md"
  test -s "$suzaku_package_test_tree/share/suzaku/offline-packs/README.md"
  for suzaku_package_test_pack in "${suzaku_package_test_pack_names[@]}"; do
    "$suzaku_package_test_tree/bin/suzaku_tool" pack validate \
      "$suzaku_package_test_tree/share/suzaku/offline-packs/$suzaku_package_test_pack.json"
  done
  PYTHONDONTWRITEBYTECODE=1 python3 "$suzaku_package_test_tree/share/suzaku/offline-pack-sdk/example.py" \
    "$suzaku_package_test_extract/sdk-example.json" "$suzaku_package_test_tree/bin/suzaku_tool"
  desktop-file-validate "$suzaku_package_test_tree/share/applications/dev.suzaku.Suzaku.desktop"
done
for suzaku_package_test_deb in "$suzaku_package_test_output/"*.deb; do
  dpkg-deb --info "$suzaku_package_test_deb"
  suzaku_package_test_extract=$(mktemp -d "$suzaku_package_test_tmp/deb.XXXXXX")
  dpkg-deb --extract "$suzaku_package_test_deb" "$suzaku_package_test_extract/root"
  check_distribution_binaries "$suzaku_package_test_extract/root/usr/lib/suzaku"
  check_distribution_icons "$suzaku_package_test_extract/root/usr"
  dpkg-deb --control "$suzaku_package_test_deb" "$suzaku_package_test_extract/control"
  PYTHONDONTWRITEBYTECODE=1 python3 "$suzaku_package_test_scripts/package-docs.py" check \
    --repo "$suzaku_package_test_scripts/.." --tree "$suzaku_package_test_extract/root/usr" --layout deb
  for suzaku_package_test_hook in preinst postinst prerm postrm; do
    test ! -e "$suzaku_package_test_extract/control/$suzaku_package_test_hook"
  done
  test ! -e "$suzaku_package_test_extract/root/home"
  test ! -e "$suzaku_package_test_extract/root/etc"
  "$suzaku_package_test_extract/root/usr/bin/suzaku-tool" --version
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/model-providers.md"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/ibus-candidates.md"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/translation.md"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/interface-languages.md"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/SECURITY.md"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/docs/known-limitations.md"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/docs/privacy.md"
  suzaku_package_test_winit=$(jq -r '.[] | select(.name == "winit") | .version' "$suzaku_package_test_extract/root/usr/share/doc/suzaku/dependencies.json")
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/licenses/winit-$suzaku_package_test_winit/LICENSE"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/licenses/winit-$suzaku_package_test_winit/NOTICE-SUZAKU.md"
  check_fontdue_notices "$suzaku_package_test_extract/root/usr"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/docs/functional-network.md"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/docs/functional-network.mmd"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/docs/functional-tensor.json"
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/docs/bug-audit-2026-09-13.md"
  python3 "$suzaku_package_test_scripts/check-package-audit-links.py" \
    "$suzaku_package_test_extract/root/usr/share/doc/suzaku"
  suzaku_package_test_version=$(jq -r '.version' "$suzaku_package_test_extract/root/usr/share/doc/suzaku/manifest.json")
  test -s "$suzaku_package_test_extract/root/usr/share/doc/suzaku/docs/releases/$suzaku_package_test_version.md"
  "$suzaku_package_test_extract/root/usr/bin/suzaku-tool" data --help
  "$suzaku_package_test_extract/root/usr/bin/suzaku-tool" pack --help
  "$suzaku_package_test_extract/root/usr/bin/suzaku-tool" pack catalog |
    jq -e --argjson expected "${#suzaku_package_test_pack_names[@]}" 'length == $expected' >/dev/null
  test -s "$suzaku_package_test_extract/root/usr/share/suzaku/offline-pack-sdk/suzaku_pack.py"
  test -s "$suzaku_package_test_extract/root/usr/share/suzaku/offline-pack-sdk/README.md"
  test -s "$suzaku_package_test_extract/root/usr/share/suzaku/offline-packs/README.md"
  for suzaku_package_test_pack in "${suzaku_package_test_pack_names[@]}"; do
    "$suzaku_package_test_extract/root/usr/bin/suzaku-tool" pack validate \
      "$suzaku_package_test_extract/root/usr/share/suzaku/offline-packs/$suzaku_package_test_pack.json"
  done
  PYTHONDONTWRITEBYTECODE=1 python3 "$suzaku_package_test_extract/root/usr/share/suzaku/offline-pack-sdk/example.py" \
    "$suzaku_package_test_extract/sdk-example.json" "$suzaku_package_test_extract/root/usr/bin/suzaku-tool"
  desktop-file-validate "$suzaku_package_test_extract/root/usr/share/applications/dev.suzaku.Suzaku.desktop"
  test -x "$suzaku_package_test_extract/root/usr/bin/suzaku-panel"
  grep -Fx 'Exec=/usr/lib/suzaku/panel' "$suzaku_package_test_extract/root/usr/share/applications/dev.suzaku.Suzaku.desktop"
  grep -Fx 'TryExec=/usr/lib/suzaku/panel' "$suzaku_package_test_extract/root/usr/share/applications/dev.suzaku.Suzaku.desktop"
done
printf 'Package contents, checksums, launchers and non-installing smoke checks passed.\n'

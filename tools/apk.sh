#!/usr/bin/env bash
set -euo pipefail

install=1
for arg in "$@"; do
    case "$arg" in
        --no-install) install=0 ;;
        *) echo "uso: tools/apk.sh [--no-install]" >&2; exit 2 ;;
    esac
done

root="$(cd "$(dirname "$0")/.." && pwd)"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$ANDROID_HOME/ndk/28.2.13676358}"
export JAVA_HOME="${JAVA_HOME:-/opt/android-studio/jbr}"
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$PATH"

cd "$root/apps/oxide-study"
cargo apk build --lib --release

target_dir="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
mkdir -p "$root/dist"
cp "$target_dir/release/apk/oxide-study.apk" "$root/dist/oxide-study.apk"
echo "APK: $root/dist/oxide-study.apk"

if [[ $install == 1 ]] && adb get-state >/dev/null 2>&1; then
    adb install -r "$root/dist/oxide-study.apk"
    adb shell am start -n "dev.oxide.study/android.app.NativeActivity" >/dev/null
fi

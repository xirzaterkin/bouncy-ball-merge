#!/usr/bin/env bash
# Builds the Android app (APK) on Linux, without Gradle.
#
# Needs a JDK (17 or newer), rustup, zip, and these packages from Android's sdkmanager:
#   "ndk;28.2.13676358" "build-tools;35.0.1" "platforms;android-35"
#
# Usage: ANDROID_HOME=/path/to/sdk android/build-apk.sh [output.apk]
#   KEYSTORE=/path/to/key   Key to sign with. A phone only updates an installed app if the new
#                           one is signed with the same key. Without this, a test key is made.
#   KEYSTORE_PASS=...       Password of that key.
#   ABIS="arm64-v8a x86_64" Processor types to include. The default fits real phones;
#                           x86_64 is for emulators.
set -euo pipefail
cd "$(dirname "$0")/.."

: "${ANDROID_HOME:?please set ANDROID_HOME}"
OUT=$(realpath -m "${1:-bouncy-ball-merge.apk}")
ABIS=${ABIS:-"arm64-v8a armeabi-v7a"}
API=26 # same as minSdkVersion in AndroidManifest.xml
if [ -n "${KEYSTORE:-}" ]; then
    : "${KEYSTORE_PASS:?please set KEYSTORE_PASS, the password of your key}"
    [ -f "$KEYSTORE" ] || { echo "Key not found: $KEYSTORE" >&2; exit 1; }
else
    KEYSTORE=$HOME/.android/softball-debug.keystore
    KEYSTORE_PASS=android # the usual password of test keys, not a secret
fi
export KEYSTORE_PASS

TOOLS=$ANDROID_HOME/build-tools/35.0.1
JAR=$ANDROID_HOME/platforms/android-35/android.jar
LLVM=$ANDROID_HOME/ndk/28.2.13676358/toolchains/llvm/prebuilt/linux-x86_64/bin
TARGET_DIR=${CARGO_TARGET_DIR:-target}
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

# Newer phones may use 16 KB memory pages and need the file aligned to that. The other options
# keep the folder names of this computer out of the app: Rust puts them into error messages.
SEP=$'\x1f' # separates the options, so that folder names may contain spaces
export CARGO_ENCODED_RUSTFLAGS="-Clink-arg=-Wl,-z,max-page-size=16384"
CARGO_ENCODED_RUSTFLAGS+="$SEP--remap-path-prefix=$PWD=game"
CARGO_ENCODED_RUSTFLAGS+="$SEP--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"

# 1. Compile Rust to one libsoftball.so per processor type
for abi in $ABIS; do
    case $abi in
        arm64-v8a) triple=aarch64-linux-android clang=$triple ;;
        armeabi-v7a) triple=armv7-linux-androideabi clang=armv7a-linux-androideabi ;;
        x86_64) triple=x86_64-linux-android clang=$triple ;;
        *) echo "Unknown processor type: $abi" >&2; exit 1 ;;
    esac
    rustup target add "$triple"
    var=${triple//-/_}
    export "CARGO_TARGET_${var^^}_LINKER=$LLVM/$clang$API-clang"
    cargo build --release --lib --target "$triple"
    mkdir -p "$WORK/apk/lib/$abi"
    cp "$TARGET_DIR/$triple/release/libsoftball.so" "$WORK/apk/lib/$abi/"
done

# 2. Resources and manifest
"$TOOLS/aapt2" compile --dir android/res -o "$WORK/res.zip"
"$TOOLS/aapt2" link -I "$JAR" --manifest android/AndroidManifest.xml -o "$WORK/base.apk" "$WORK/res.zip"

# 3. Compile Java to classes.dex
mkdir "$WORK/classes"
find android/java -name '*.java' -print0 |
    xargs -0 javac -encoding UTF-8 --release 8 -Xlint:-options -cp "$JAR" -d "$WORK/classes"
find "$WORK/classes" -name '*.class' -print0 |
    xargs -0 "$TOOLS/d8" --min-api "$API" --lib "$JAR" --output "$WORK/apk"

# 4. Put everything together, align and sign
cp "$WORK/base.apk" "$WORK/unaligned.apk"
(cd "$WORK/apk" && zip -q -r -0 ../unaligned.apk lib && zip -q ../unaligned.apk classes.dex)
"$TOOLS/zipalign" -P 16 -f 4 "$WORK/unaligned.apk" "$WORK/aligned.apk"
if [ ! -f "$KEYSTORE" ]; then
    mkdir -p "$(dirname "$KEYSTORE")"
    keytool -genkeypair -keystore "$KEYSTORE" -storepass:env KEYSTORE_PASS -keypass:env KEYSTORE_PASS \
        -alias debug -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug"
fi
"$TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-pass env:KEYSTORE_PASS --out "$OUT" "$WORK/aligned.apk"
"$TOOLS/apksigner" verify "$OUT"
echo "Done: $OUT"

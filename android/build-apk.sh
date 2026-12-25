#!/bin/bash
# SF Surf Android prototype build — manual toolchain (no Gradle, stays light).
# Needs: JDK 17 + Android SDK platform 34 + build-tools 34.0.0 in ~/android-sdk
set -e
cd "$(dirname "$0")"
SDK="${ANDROID_SDK_ROOT:-$HOME/android-sdk}"
BT="$SDK/build-tools/34.0.0"
JAR="$SDK/platforms/android-34/android.jar"
KEYSTORE="${SF_ANDROID_KEYSTORE:?Set SF_ANDROID_KEYSTORE to your private keystore path}"
KS_PASS="${SF_ANDROID_KS_PASS:?Set SF_ANDROID_KS_PASS}"
KEY_PASS="${SF_ANDROID_KEY_PASS:-$KS_PASS}"
OUT="SF-Surf-Android-0.1.0.apk"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

mkdir -p "$WORK/res" "$WORK/gen" "$WORK/classes" "$WORK/dex"
"$BT/aapt2" compile --dir app/src/main/res -o "$WORK/res.zip"
"$BT/aapt2" link -o "$WORK/unsigned.apk" -I "$JAR" \
  --manifest app/src/main/AndroidManifest.xml \
  --java "$WORK/gen" --min-sdk-version 26 --target-sdk-version 34 \
  --version-code 1 --version-name 0.1.0 "$WORK/res.zip"
javac -encoding UTF-8 -source 8 -target 8 -cp "$JAR" \
  -d "$WORK/classes" $(find "$WORK/gen" app/src/main/java -name '*.java')
"$BT/d8" --lib "$JAR" --min-api 26 --output "$WORK/dex" $(find "$WORK/classes" -name '*.class')
cd "$WORK/dex" && zip -q "$WORK/unsigned.apk" classes.dex && cd - >/dev/null
"$BT/zipalign" -f 4 "$WORK/unsigned.apk" "$WORK/aligned.apk"
if [ ! -f "$KEYSTORE" ]; then
  mkdir -p "$(dirname "$KEYSTORE")"
  keytool -genkeypair -keystore "$KEYSTORE" -storepass "$KS_PASS" -keypass "$KEY_PASS" \
    -alias sfsurf -keyalg RSA -keysize 2048 -validity 10000 \
    -dname "CN=SF Surf, O=SF Soft, C=DZ" >/dev/null 2>&1
  echo "Created prototype signing keystore: $KEYSTORE (KEEP IT — updates need the same key)"
fi
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-pass "pass:$KS_PASS" \
  --key-pass "pass:$KEY_PASS" --out "$OUT" "$WORK/aligned.apk"
"$BT/apksigner" verify --print-certs "$OUT" | head -3
ls -l "$OUT"

#!/bin/bash
# Dedicated ephemeral macOS runner only. Never print input credentials.
set -euo pipefail
umask 077
: "${RUNNER_TEMP:?}" "${IOS_P12_B64:?}" "${IOS_P12_PASSWORD:?}" "${IOS_PROFILE_B64:?}" "${IOS_BUNDLE_ID:?}" "${IOS_TEAM_ID:?}"
cd "$(dirname "$0")/../ios"
tmp=$(mktemp -d "$RUNNER_TEMP/disargency.XXXXXX")
chain="$tmp/release.keychain-db"
profile_dir="$HOME/Library/MobileDevice/Provisioning Profiles"
installed=""
cleanup() {
  security delete-keychain "$chain" >/dev/null 2>&1 || true
  if [[ -n "$installed" ]]; then rm -f "$installed"; fi
  rm -rf "$tmp"
}
trap cleanup EXIT
printf '%s' "$IOS_P12_B64" | base64 -D > "$tmp/distribution.p12"
printf '%s' "$IOS_PROFILE_B64" | base64 -D > "$tmp/field.mobileprovision"
security cms -D -i "$tmp/field.mobileprovision" > "$tmp/profile.plist"
read_profile(){ /usr/libexec/PlistBuddy -c "Print :$1" "$tmp/profile.plist"; }
uuid=$(read_profile UUID)
[[ "$uuid" =~ ^[a-fA-F0-9-]+$ ]]
[[ $(read_profile TeamIdentifier:0) == "$IOS_TEAM_ID" ]]
[[ $(read_profile Entitlements:application-identifier) == "$IOS_TEAM_ID.$IOS_BUNDLE_ID" ]]
[[ $(read_profile Entitlements:get-task-allow) == false ]]
mkdir -p "$profile_dir"
test ! -e "$profile_dir/$uuid.mobileprovision"
installed="$profile_dir/$uuid.mobileprovision"
cp "$tmp/field.mobileprovision" "$installed"
password=$(openssl rand -hex 24)
security create-keychain -p "$password" "$chain"
security unlock-keychain -p "$password" "$chain"
security import "$tmp/distribution.p12" -P "$IOS_P12_PASSWORD" -k "$chain" -T /usr/bin/codesign
security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$chain" >/dev/null
security list-keychains -d user -s "$chain"
unset IOS_P12_B64 IOS_P12_PASSWORD IOS_PROFILE_B64 password
security find-identity -v -p codesigning "$chain" | grep -q 'Apple Distribution:'
python3 - "$tmp/ExportOptions.plist" "$uuid" <<'PY'
import os, plistlib, sys
with open(sys.argv[1], "wb") as f:
    plistlib.dump(dict(method="app-store-connect", signingStyle="manual",
                       teamID=os.environ["IOS_TEAM_ID"], manageAppVersionAndBuildNumber=False,
                       provisioningProfiles={os.environ["IOS_BUNDLE_ID"]: sys.argv[2]}), f)
PY
xcodebuild -project Disargency.xcodeproj -scheme Disargency -configuration Release \
  -destination 'generic/platform=iOS' -archivePath "$tmp/Field.xcarchive" archive \
  CODE_SIGN_STYLE=Manual CODE_SIGN_IDENTITY='Apple Distribution' DEVELOPMENT_TEAM="$IOS_TEAM_ID" \
  PRODUCT_BUNDLE_IDENTIFIER="$IOS_BUNDLE_ID" PROVISIONING_PROFILE_SPECIFIER="$uuid"
xcodebuild -exportArchive -archivePath "$tmp/Field.xcarchive" -exportPath "$tmp/ipa" \
  -exportOptionsPlist "$tmp/ExportOptions.plist"
unzip -q "$tmp"/ipa/*.ipa -d "$tmp/signed"
codesign --verify --strict --deep "$tmp"/signed/Payload/*.app
codesign -dv --verbose=4 "$tmp"/signed/Payload/*.app 2>&1 | grep -F "TeamIdentifier=$IOS_TEAM_ID"
cp "$tmp"/ipa/*.ipa "$RUNNER_TEMP/DISARGENCY.ipa"

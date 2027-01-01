# Distribution and signing

The Android APK is signed. The Windows installer is unsigned. There is no Apple distribution signature or App Store listing. A checksum can detect a changed download, but cannot establish publisher identity by itself.

## Android

The direct-download APK retains the original signing certificate so 0.3 notebooks can be upgraded in place. The certificate subject still includes the original word “evaluation”. Its SHA-256 fingerprint is

```
8d90b5f82061ae91bfd26e05e82b7a1a3bfa057031d3cdd5a103a8687cf6a314
```

Use Android SDK build-tools to inspect an APK before installing.

```sh
apksigner verify --verbose --print-certs DISARGENCY-Android-arm64.apk
zipalign -c -P 16 4 DISARGENCY-Android-arm64.apk
```

Set EXPECTED_SIGNER to that lowercase fingerprint for an official update. The packaging script fails if it sees a different certificate. The private key remains outside the repository. Establish offline custody and test restoring the key before relying on future upgrades. Losing it can prevent in-place updates. Never send signing keys or passwords through chat or issues.

## Apple distribution

Use a private GitHub environment named `apple-distribution`. Restrict deployments to approved branches and tags, add required reviewers where available, and review the exact workflow revision before running. Xcode needs a paid team with an explicit App ID matching the App Store profile.

| Environment setting | Value |
|---|---|
| Variable `IOS_TEAM_ID` | Apple team identifier |
| Variable `IOS_BUNDLE_ID` | Registered bundle ID |
| Secret `IOS_P12_B64` | Base64 Apple Distribution identity with its private key |
| Secret `IOS_P12_PASSWORD` | Password protecting that PKCS#12 file |
| Secret `IOS_PROFILE_B64` | Base64 App Store provisioning profile for the same team and app |

Run **Sign iOS for App Store Connect** on a reviewed release tag. The runner imports the identity into a temporary keychain, checks the profile, exports an IPA and validates its signature. The workflow retains the IPA for three days. It does not submit to Apple. Review the privacy declarations, encryption export compliance, third-party licenses and signing entitlements before submitting. Test on physical devices through TestFlight before rollout.

## Windows Authenticode

Use a Microsoft Artifact Signing account with a public-trust profile and a federated identity restricted to the `windows-distribution` GitHub environment. Grant the identity the Certificate Profile Signer role on that profile. Protect the environment with release-tag restrictions and reviewer approval. Configure these environment variables.

| Setting | Value |
|---|---|
| `AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID` | Federated identity and subscription |
| `SIGNING_ENDPOINT`, `SIGNING_ACCOUNT`, `SIGNING_PROFILE` | Regional endpoint, account and certificate profile |
| `SIGNING_PUBLISHER` | Exact expected certificate subject, including the distinguished name fields |

Run **Sign Windows installer** on the published tag. It validates the existing installer against the tag's SHA256SUMS, signs the outer EXE, checks trust, timestamp and subject, and produces a separate signed installer and checksum artifact. Verify the artifact on a clean Windows machine before attaching it to a release. A signed outer installer does not give the inner application executable a signature.

The Apple and Windows workflows have passed static checks only. They require credentials and a successful signing run before either package can be advertised as publisher-signed.

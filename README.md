# DroidLite

**Release candidate 0.0.2-rc1** · Check your build with `./droidlite --version` on macOS or `.\droidlite.exe --version` on Windows.

DroidLite is a Rust CLI for running a lightweight Android Virtual Device (AVD) on macOS and Windows 11 x64. It creates a dedicated device named **DroidLite**, launches the Android SDK Emulator with hardware acceleration, and lets Android Studio deploy apps through ADB.

Start with the default profile for everyday development. Try [Lean mode](#lean-mode) when scrolling feels sluggish or you want fewer background apps. Use the default profile for screenshot comparisons and tests that depend on bundled Google apps.

**Tested on** Apple M1 with 16 GiB of memory and an Android 37.0 ARM64 Google Play image with 16 KB pages. Other Macs and system images have not been benchmarked.

## Windows 11 x64

The Windows build is cross-compiled on macOS. Runtime behavior on Windows has not yet been verified. The measurements below are from Apple Silicon only.

1. Extract the Windows x64 ZIP. No Rust installation is required to run the executable.
2. Install Android Studio, Android Emulator, SDK Platform-Tools, Command-line Tools (latest) and an x86_64 system image for an Intel or AMD PC. Enable CPU virtualization and configure emulator acceleration before starting.
3. Open PowerShell in the extracted folder. DroidLite uses `ANDROID_HOME`, then `ANDROID_SDK_ROOT`, then `%LOCALAPPDATA%\Android\Sdk`. If Android Studio is installed outside Program Files, set `JAVA_HOME` to its `jbr` folder.

```powershell
.\droidlite.exe --help
# Adjust the SDK path if needed.
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
& "$env:ANDROID_HOME\cmdline-tools\latest\bin\sdkmanager.bat" --list_installed | Select-String 'system-images;'
# Replace this example with an installed image ID. Run init only once.
.\droidlite.exe init 'system-images;android-35;google_apis;x86_64'
.\droidlite.exe run
```

Keep the window open. In a second PowerShell window in the same folder, run `.\droidlite.exe status` and select the running device in Android Studio. After boot, use `.\droidlite.exe lean emulator-5554` or `.\droidlite.exe restore emulator-5554` with the actual serial. For graphics issues, close the emulator and run `.\droidlite.exe run --auto-gpu`.

The Windows CLI waits for the emulator to exit. The executable is unsigned and does not include the Android SDK or images.

## Quick start on macOS

### 1. Install the prerequisites

- Install Rust and Cargo with support for the Rust 2024 edition.
- In Android Studio's SDK Manager, install **Android Emulator**, **Android SDK Platform-Tools**, **Android SDK Command-line Tools (latest)** and a system image. Choose an `arm64-v8a` image on Apple Silicon.
- Use the same SDK as Android Studio. DroidLite checks `ANDROID_HOME`, then `ANDROID_SDK_ROOT`, then `$HOME/Library/Android/sdk`. For AVD creation, it uses Android Studio's bundled Java runtime when available if `JAVA_HOME` is unset.

### 2. Build and create the device

From the repository root, run the following commands in Terminal. Replace the SDK path if you installed it elsewhere.

```sh
export ANDROID_HOME="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}"
export PATH="$ANDROID_HOME/platform-tools:$ANDROID_HOME/cmdline-tools/latest/bin:$PATH"

cargo test
cargo build --release
sdkmanager --list_installed | grep 'system-images;'
```

Copy an installed package ID from the first column. Keep the single quotes around the ID so your shell treats the semicolons as part of the argument. The example below uses the image from the benchmarks.

```sh
./target/release/droidlite init 'system-images;android-37.0;google_apis_playstore_ps16k;arm64-v8a'
./target/release/droidlite run
```

Run `init` once. It uses the Pixel 2 hardware profile as a starting point and refuses to overwrite an existing DroidLite AVD. For later sessions, run only the second command. Keep that terminal open.

### 3. Deploy from Android Studio

In another terminal at the repository root, check the device list. The examples below assume `adb` is on your PATH in this terminal too.

```sh
./target/release/droidlite status
# Replace this example with the serial shown by status.
SERIAL=emulator-5554
adb -s "$SERIAL" emu avd name
adb -s "$SERIAL" shell getprop sys.boot_completed
```

Wait for the device state to become `device`, the AVD name to read `DroidLite`, and the boot property to return `1`. The serial can change between sessions. The `status` command lists **all** ADB devices.

In Android Studio, sync your Gradle project, select the running emulator in the device picker, and choose **Run** or **Debug**. The picker may display a model such as `sdk_gphone16k_arm64`. For instrumentation tests, run a test from `androidTest` against the same device.

An APK was built, installed and launched through ADB on the test machine. Android Studio's Run, Debug and instrumentation workflows still need end-to-end verification. Apps with native libraries must support the selected ABI and page size.

## Performance settings

| Setting | Default behavior | Why it matters |
| --- | --- | --- |
| CPU | `-accel on -cores 4` | Requires hardware acceleration and gives Android four virtual CPUs. The emulator can consume more host CPU under load. |
| Graphics | `-gpu host` | Uses the Mac GPU. On the test Mac, automatic selection had switched to CPU rendering with Lavapipe under memory pressure. |
| Display | 720 × 1280 at 320 dpi, no device frame | Keeps a 360 × 640 dp display before system insets while reducing pixel count compared with a high-resolution phone profile. |
| Guest memory | Requests 1,536 MiB at AVD creation | The tested emulator raised this to 2,048 MiB. This setting is neither a hard cap nor a measure of macOS memory consumption. |
| Audio and cameras | Audio off, both cameras set to `none` | Skips unused peripherals. Use a separate AVD for microphone, playback or camera tests. |
| Startup | `-no-boot-anim -no-snapshot` | Skips the boot animation and snapshot I/O. Every launch is a cold boot, so Quick Boot may start faster. Installed apps and user data persist. |
| Rust launcher | No third-party crates, size-optimized release build, LTO and stripped symbols | On macOS, the launcher replaces itself with the emulator using Unix `exec`. No Rust process stays resident. The Android SDK and system image still require separate disk space. |

Start the AVD through `droidlite run` to apply the launch flags. Starting it directly from Device Manager can bypass those flags, especially on older AVDs. Creation-time settings are written only by `init`.

### Headless runs and graphics fallback

```sh
# Run automated tests without an emulator window.
./target/release/droidlite run --headless

# Let the emulator choose a renderer if host graphics show a black screen.
./target/release/droidlite run --auto-gpu
```

Choose one launch command per session. The flags can also be combined. Headless mode still runs Android and its graphics stack. Automatic GPU selection can fall back to software rendering.

Close the emulator window to stop a graphical session. For a headless session, check the AVD name first. Run the second command only if the first returns DroidLite.

```sh
adb -s "$SERIAL" emu avd name
adb -s "$SERIAL" emu kill
```

## Lean mode

Lean mode changes the running Android guest. It persists across normal restarts. Both commands check the emulator serial, AVD name and boot status before changing anything.

```sh
# Apply once after Android finishes booting.
./target/release/droidlite lean "$SERIAL"

# Inspect the overrides and the saved package list.
adb -s "$SERIAL" shell wm size
adb -s "$SERIAL" shell wm density
adb -s "$SERIAL" shell cat /data/local/tmp/droidlite-packages-v1
```

Android renders at a logical **540 × 960 at 240 dpi**. This preserves the nominal 360 × 640 dp layout with **43.75% fewer logical pixels**. Text and images may look softer, and Android may select different density-specific resources. The underlying AVD display stays at 720 × 1280. The first application stops if Android already has a size or density override.

### Which apps are disabled?

DroidLite checks enabled system packages for Android user 0 and applies `pm disable-user` only to exact matches in the following list. The actual count depends on the image. App data and system APKs remain on disk.

| App | Package |
| --- | --- |
| Google Drive | `com.google.android.apps.docs` |
| Google Maps | `com.google.android.apps.maps` |
| YouTube Music | `com.google.android.apps.youtube.music` |
| Google Calendar | `com.google.android.calendar` |
| Gmail | `com.google.android.gm` |
| YouTube | `com.google.android.youtube` |
| Google Glasses Companion | `com.google.android.glasses.companion` |
| Google Search | `com.google.android.googlequicksearchbox` |
| Digital Wellbeing | `com.google.android.apps.wellbeing` |
| Basic screen savers | `com.android.dreams.basic` |

Play Services, Play Store, Chrome, WebView, Files, Photos and your own apps are outside this list. Disabling an intent handler can change how Android opens links, shares content or launches a map. Restore the profile before testing those flows.

### Restore the default profile

```sh
./target/release/droidlite restore "$SERIAL"
```

The first Lean run records matching enabled packages in `/data/local/tmp/droidlite-packages-v1` on the emulator. Repeated runs reuse that list. Restore enables those packages, resets Android's display overrides and removes the record. Any manual display overrides made after enabling Lean mode will also be reset.

Keep the record until you restore. If it is missing, the CLI cannot determine which packages were previously enabled. You can reset the display manually with `adb -s "$SERIAL" shell wm size reset` and `adb -s "$SERIAL" shell wm density reset`, then re-enable individual apps in Android Settings. The restore command has not yet been verified end to end on a live device.

## Performance measurements

These are single runs on one Mac. Each comparison starts with its own baseline. Compare rows within the same experiment. Lower values are better for all three metrics.

| Experiment | Configuration | Janky frames | P95 frame time | P99 frame time |
| --- | --- | ---: | ---: | ---: |
| Renderer and CPU | Automatic GPU using Lavapipe, 2 vCPUs | 67/285 (23.51%) | 44 ms | 77 ms |
| Renderer and CPU | Apple M1 GPU, 4 vCPUs | 17/312 (5.45%) | 19 ms | 32 ms |
| Lean mode | Host GPU, 4 vCPUs, default display | 24/300 (8.00%) | 20 ms | 40 ms |
| Lean mode | Host GPU, 4 vCPUs, Lean display and 10 packages disabled | 19/363 (5.23%) | 19 ms | 24 ms |

The first experiment changed the renderer and CPU count together. The second changed the logical display and package state together. Neither experiment isolates the contribution of a single change. Boot logs recorded 33.0 seconds on the initial configuration and 15.4 seconds with host graphics and four vCPUs. The initial boot also included first-run setup.

During the Lean comparison, emulator process RSS on macOS went from approximately 998 to 832 MiB on the home screen. Android's own `MemAvailable` went from approximately 778 to 723 MiB. These snapshots measure different things and do not establish sustained memory savings. Lean mode leaves guest RAM allocation unchanged.

### Repeat the scrolling test

Set `SERIAL` as shown in the quick start. Run this in the same shell before and after enabling Lean mode. It opens Android Settings, resets its frame statistics, performs three pairs of swipes and returns to the home screen.

```sh
measure_scroll() {
  adb -s "$SERIAL" shell am start -W -a android.settings.SETTINGS
  sleep 2
  adb -s "$SERIAL" shell dumpsys gfxinfo com.android.settings reset >/dev/null
  adb -s "$SERIAL" shell "for i in 1 2 3; do
    input swipe $1 $2 $1 $3 400
    sleep 1
    input swipe $1 $3 $1 $2 400
    sleep 1
  done"
  adb -s "$SERIAL" shell dumpsys gfxinfo com.android.settings |
    grep -E 'Total frames rendered|Janky frames|percentile'
  adb -s "$SERIAL" shell input keyevent HOME
}

measure_scroll 350 990 340     # Default display
# After enabling Lean mode, use this instead:
# measure_scroll 263 743 255
```

Use the non-legacy `Janky frames` line. Repeat each configuration several times with comparable host load and boot age. Check your own app as well, especially while Gradle is building.

## Troubleshooting

- **Device missing or offline** — Check that Android Studio and DroidLite use the same SDK. Run `droidlite status` from the release directory and wait for boot completion.
- **Initialization fails** — Check the installed package ID, Java runtime and `cmdline-tools/latest/bin/avdmanager`. If DroidLite already exists, launch it with `run`.
- **Graphics glitches** — Close the emulator and retry with `run --auto-gpu`. Check startup logs for the selected renderer.
- **Unexpected app behavior** — Restore the default profile before investigating missing intent handlers or image differences. Some CLI diagnostics are currently in Vietnamese.

## Development

The launcher and AVD settings live in [src/main.rs](src/main.rs). The package list and display overrides live in [src/lean.rs](src/lean.rs).

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

When reporting performance issues, include your Mac model, macOS and emulator versions, system image ID, launch flags, Lean status and repeatable steps. Remove personal paths and device identifiers from logs before sharing.

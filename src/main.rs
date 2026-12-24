mod lean;
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};

#[cfg(unix)]
fn launch(mut command: Command) -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::process::CommandExt;
    Err(command.exec().into())
}

#[cfg(windows)]
fn launch(mut command: Command) -> Result<(), Box<dyn std::error::Error>> {
    let status = command.status()?;
    std::process::exit(status.code().unwrap_or(1))
}

fn default_sdk(home: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData/Local"))
            .join("Android/Sdk")
    }
    #[cfg(not(windows))]
    home.join("Library/Android/sdk")
}

fn valid_image(image: &str) -> bool {
    let mut parts = image.split(';');
    parts.next() == Some("system-images")
        && parts.clone().count() == 3
        && parts.all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        })
}

const NAME: &str = "DroidLite";
const SETTINGS: &[(&str, &str)] = &[
    ("hw.cpu.ncore", "4"),
    ("hw.ramSize", "1536"),
    ("hw.lcd.width", "720"),
    ("hw.lcd.height", "1280"),
    ("hw.lcd.density", "320"),
    ("skin.name", "720x1280"),
    ("skin.path", "720x1280"),
    ("showDeviceFrame", "no"),
    ("hw.keyboard", "yes"),
    ("hw.gpu.enabled", "yes"),
    ("hw.gpu.mode", "host"),
    ("hw.camera.front", "none"),
    ("hw.camera.back", "none"),
    ("hw.audioInput", "no"),
    ("hw.audioOutput", "no"),
    ("fastboot.forceColdBoot", "yes"),
];

fn configure(old: &str) -> String {
    let mut lines: Vec<_> = old
        .lines()
        .filter(|line| {
            !SETTINGS.iter().any(|(k, _)| {
                line.split_once('=')
                    .is_some_and(|(key, _)| key.trim() == *k)
            })
        })
        .map(String::from)
        .collect();
    lines.extend(SETTINGS.iter().map(|(k, v)| format!("{k}={v}")));
    lines.join("\n") + "\n"
}

fn init(sdk: &Path, home: &Path, image: &str) -> Result<(), Box<dyn std::error::Error>> {
    let root = env::var_os("ANDROID_AVD_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::var_os("ANDROID_USER_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".android"))
                .join("avd")
        });
    let dir = root.join(format!("{NAME}.avd"));
    if dir.try_exists()? || root.join(format!("{NAME}.ini")).try_exists()? {
        return Err("DroidLite đã tồn tại. Dùng droidlite run.".into());
    }
    if !valid_image(image) {
        return Err("Invalid Android system image package ID".into());
    }
    let mut manager = Command::new(sdk.join(if cfg!(windows) {
        "cmdline-tools/latest/bin/avdmanager.bat"
    } else {
        "cmdline-tools/latest/bin/avdmanager"
    }));
    #[cfg(windows)]
    let java =
        PathBuf::from(env::var_os("ProgramFiles").unwrap_or_else(|| r"C:\Program Files".into()))
            .join("Android/Android Studio/jbr");
    #[cfg(not(windows))]
    let java = Path::new("/Applications/Android Studio.app/Contents/jbr/Contents/Home");
    if env::var_os("JAVA_HOME").is_none() && java.is_dir() {
        manager.env("JAVA_HOME", java);
    }
    let status = manager
        .args([
            "create", "avd", "-n", NAME, "-k", image, "-d", "pixel_2", "-p",
        ])
        .arg(&dir)
        .stdin(Stdio::null())
        .status()?;
    if !status.success() {
        return Err("Không tạo được AVD. Kiểm tra gói system image và Java.".into());
    }
    let file = dir.join("config.ini");
    let updated = configure(&fs::read_to_string(&file)?);
    fs::write(file, updated)?;
    println!("Đã tạo DroidLite. Chạy droidlite run.");
    Ok(())
}

fn run_args(flags: &[String]) -> Result<Vec<&'static str>, &'static str> {
    let mut gpu = "host";
    let mut headless = false;
    for flag in flags {
        match flag.as_str() {
            "--headless" => headless = true,
            "--auto-gpu" => gpu = "auto",
            _ => return Err("Tùy chọn không hợp lệ. Xem droidlite --help."),
        }
    }
    // Override older AVD profiles without rewriting their config or user data.
    let mut args = vec![
        "-avd",
        NAME,
        "-accel",
        "on",
        "-gpu",
        gpu,
        "-cores",
        "4",
        "-no-audio",
        "-no-snapshot",
        "-no-boot-anim",
        "-camera-front",
        "none",
        "-camera-back",
        "none",
    ];
    if headless {
        args.push("-no-window");
    }
    Ok(args)
}

fn start() -> Result<(), Box<dyn std::error::Error>> {
    let home = PathBuf::from(
        env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .ok_or("Missing home directory")?,
    );
    let sdk = env::var_os("ANDROID_HOME")
        .or_else(|| env::var_os("ANDROID_SDK_ROOT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| default_sdk(&home));
    let args: Vec<_> = env::args().skip(1).collect();
    let mut emulator = Command::new(sdk.join("emulator/emulator"));
    match args.first().map(String::as_str) {
        Some("init") if args.len() == 2 => return init(&sdk, &home, &args[1]),
        Some("run") => {
            emulator.args(run_args(&args[1..])?);
        }
        Some("lean" | "restore") if args.len() == 2 => {
            return lean::apply(&sdk, &args[1], args[0] == "restore");
        }
        Some("status") if args.len() == 1 => {
            let mut adb = Command::new(sdk.join("platform-tools/adb"));
            adb.args(["devices", "-l"]);
            return launch(adb);
        }
        Some("--version" | "-V") if args.len() == 1 => {
            println!("droidlite {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        None | Some("--help") => {
            println!(
                "droidlite init '<system-image-package>' | run [--headless] [--auto-gpu] | status | lean SERIAL | restore SERIAL | --version"
            );
            return Ok(());
        }
        _ => return Err("Tham số không hợp lệ. Xem droidlite --help.".into()),
    }
    launch(emulator)
}
fn main() -> ExitCode {
    match start() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("DroidLite: {e}");
            ExitCode::FAILURE
        }
    }
}
#[test]
fn profile_preserves_image_and_replaces_duplicates() {
    let s = configure("image.sysdir.1=abc\nhw.ramSize = 2048\nhw.ramSize=4096\n");
    assert!(s.contains("image.sysdir.1=abc\n"));
    assert_eq!(s.matches("hw.ramSize").count(), 1);
    assert!(s.contains("hw.ramSize=1536\n"));
    assert_eq!(configure(&s), s);
}

#[test]
fn gpu_override_works_with_headless() {
    let default = run_args(&[]).unwrap();
    assert!(default.windows(2).any(|w| w == ["-gpu", "host"]));
    assert!(default.windows(2).any(|w| w == ["-cores", "4"]));
    let fallback = run_args(&["--auto-gpu".into(), "--headless".into()]).unwrap();
    assert!(fallback.contains(&"-no-window"));
    assert!(fallback.windows(2).any(|w| w == ["-gpu", "auto"]));
    assert!(run_args(&["--unknown".into()]).is_err());
}

#[test]
fn image_id_for_batch_manager() {
    assert!(valid_image("system-images;android-35;google_apis;x86_64"));
    assert!(valid_image(
        "system-images;android-37.0;google_apis_playstore_ps16k;arm64-v8a"
    ));
    assert!(!valid_image(
        "system-images;android-35;google_apis;x86_64&echo"
    ));
    assert!(!valid_image("system-images;android-35;;x86_64"));
}

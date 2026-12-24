use std::{error::Error, path::Path, process::Command};

const APPS: &[&str] = &[
    "com.google.android.apps.docs",
    "com.google.android.apps.maps",
    "com.google.android.apps.youtube.music",
    "com.google.android.calendar",
    "com.google.android.gm",
    "com.google.android.youtube",
    "com.google.android.glasses.companion",
    "com.google.android.googlequicksearchbox",
    "com.google.android.apps.wellbeing",
    "com.android.dreams.basic",
];

fn selected(list: &str) -> impl Iterator<Item = &'static str> + '_ {
    APPS.iter().copied().filter(move |pkg| {
        list.lines()
            .any(|line| line.strip_prefix("package:") == Some(*pkg))
    })
}

pub fn apply(sdk: &Path, serial: &str, restore: bool) -> Result<(), Box<dyn Error>> {
    let adb = |args: &[&str]| -> Result<String, Box<dyn Error>> {
        let out = Command::new(sdk.join("platform-tools/adb"))
            .args(["-s", serial])
            .args(args)
            .output()?;
        if !out.status.success() {
            return Err(format!(
                "{args:?}: {}{}",
                String::from_utf8_lossy(&out.stderr),
                String::from_utf8_lossy(&out.stdout)
            )
            .into());
        }
        Ok(String::from_utf8(out.stdout)?.trim().to_owned())
    };
    if !serial.starts_with("emulator-")
        || adb(&["emu", "avd", "name"])?.lines().next() != Some(super::NAME)
        || adb(&["shell", "getprop", "sys.boot_completed"])? != "1"
    {
        return Err("Cần đúng máy ảo DroidLite đã khởi động xong.".into());
    }
    let state = "/data/local/tmp/droidlite-packages-v1";
    let saved = adb(&[
        "shell",
        &format!("if [ -f {state} ]; then cat {state}; else echo absent; fi"),
    ])?;
    let list = if saved == "absent" {
        if restore {
            return Err("Chưa có cấu hình để khôi phục.".into());
        }
        for kind in ["size", "density"] {
            if adb(&["shell", "wm", kind])?.contains("Override") {
                return Err("Màn hình đã có cấu hình tùy chỉnh. Giữ nguyên.".into());
            }
        }
        let enabled = adb(&["shell", "pm", "list", "packages", "-s", "-e", "--user", "0"])?;
        let snapshot = selected(&enabled)
            .map(|p| format!("package:{p}"))
            .collect::<Vec<_>>()
            .join("\n");
        adb(&["shell", &format!("echo '{snapshot}' > {state}")])?;
        snapshot
    } else {
        saved
    };
    let (action, size, density) = if restore {
        ("enable", "reset", "reset")
    } else {
        ("disable-user", "540x960", "240")
    };
    for pkg in selected(&list) {
        println!("{}", adb(&["shell", "pm", action, "--user", "0", pkg])?);
    }
    adb(&["shell", "wm", "density", density])?;
    adb(&["shell", "wm", "size", size])?;
    if restore {
        adb(&["shell", "rm", "-f", state])?;
    }
    println!(
        "{}\n{}",
        adb(&["shell", "wm", "size"])?,
        adb(&["shell", "wm", "density"])?
    );
    Ok(())
}

#[test]
fn only_exact_listed_packages() {
    assert_eq!(selected("package:com.google.android.gm\npackage:com.google.android.gms\npackage:com.donorhub.app\npackage:com.google.android.youtube.extra").collect::<Vec<_>>(),["com.google.android.gm"]);
}

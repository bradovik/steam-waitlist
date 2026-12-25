use anyhow::{Context, Result};
use std::process::Command;

#[cfg(target_os = "macos")]
extern "C" {
    fn waitlist_macos_request_notification_permission();
    fn waitlist_macos_send_notification(
        title_utf8: *const std::os::raw::c_char,
        body_utf8: *const std::os::raw::c_char,
    ) -> std::os::raw::c_int;
    fn waitlist_macos_set_launch_at_login(enabled: std::os::raw::c_int) -> std::os::raw::c_int;
    fn waitlist_macos_set_dock_icon_visible(visible: std::os::raw::c_int);
    fn waitlist_macos_launched_at_login() -> std::os::raw::c_int;
}

/// Returns true when the app was started automatically on OS login:
/// - CLI flag `--autostart` (Windows Registry, Linux XDG Autostart, macOS LaunchAgent fallback)
/// - macOS Login Item AppleEvent (`keyAELaunchedAsLogInItem`) for `SMAppService`
pub fn was_launched_at_login() -> bool {
    if std::env::args().any(|a| a == "--autostart" || a == "--minimized") {
        return true;
    }
    #[cfg(target_os = "macos")]
    {
        return unsafe { waitlist_macos_launched_at_login() == 1 };
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// Shows or hides the macOS Dock icon (Accessory vs Regular activation policy).
/// No-op on Windows/Linux (Windows automatically removes closed windows from the Taskbar
/// while keeping the System Tray icon alive).
pub fn set_dock_icon_visible(visible: bool) {
    #[cfg(target_os = "macos")]
    unsafe {
        waitlist_macos_set_dock_icon_visible(if visible { 1 } else { 0 });
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = visible;
    }
}

/// Proactively requests OS notification permission when the user enables notifications.
pub fn request_notification_permission() {
    #[cfg(target_os = "macos")]
    unsafe {
        waitlist_macos_request_notification_permission();
    }
}

/// Sends a native OS desktop notification across macOS, Windows, and Linux.
/// - macOS: uses Apple's official `UNUserNotificationCenter` (falls back to `osascript` only when
///   running outside a `.app` bundle, e.g. `cargo run`).
pub fn send_notification(title: &str, body: &str) {
    #[cfg(target_os = "macos")]
    {
        let dispatched = match (
            std::ffi::CString::new(title),
            std::ffi::CString::new(body),
        ) {
            (Ok(c_title), Ok(c_body)) => unsafe {
                waitlist_macos_send_notification(c_title.as_ptr(), c_body.as_ptr()) == 1
            },
            _ => false,
        };

        if !dispatched {
            let esc_title = title.replace('\\', "\\\\").replace('"', "\\\"");
            let esc_body = body.replace('\\', "\\\\").replace('"', "\\\"");
            let script = format!(
                "display notification \"{}\" with title \"{}\" sound name \"Glass\"",
                esc_body, esc_title
            );
            let _ = Command::new("osascript").args(["-e", &script]).spawn();
        }
    }

    #[cfg(target_os = "windows")]
    {
        let esc_title = title.replace('\'', "''");
        let esc_body = body.replace('\'', "''");
        let ps_script = format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
             $t = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
             $t.GetElementsByTagName('text')[0].AppendChild($t.CreateTextNode('{}')) > $null; \
             $t.GetElementsByTagName('text')[1].AppendChild($t.CreateTextNode('{}')) > $null; \
             [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('Waitlist').Show([Windows.UI.Notifications.ToastNotification]::new($t));",
            esc_title, esc_body
        );
        let _ = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script])
            .spawn();
    }

    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("notify-send").args([title, body]).spawn();
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (title, body);
    }
}

/// Enables or disables starting Waitlist automatically on system login.
/// - macOS: uses Apple's official `SMAppService.mainAppService` (macOS 13+, falls back to
///   `~/Library/LaunchAgents/com.waitlist.app.plist` only outside a `.app` bundle or on macOS < 13)
/// - Windows: manages `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Waitlist`
/// - Linux: manages `~/.config/autostart/waitlist.desktop` (XDG Autostart)
pub fn set_launch_at_login(enabled: bool) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        let res = unsafe { waitlist_macos_set_launch_at_login(if enabled { 1 } else { 0 }) };
        if res == 1 {
            return Ok(());
        } else if res < 0 {
            anyhow::bail!(
                "Não foi possível alterar inicialização automática via SMAppService. Verifique em Ajustes do Sistema → Geral → Itens de Início."
            );
        }

        // Fallback for `cargo run` (no .app bundle) or macOS < 13
        let exe_path =
            std::env::current_exe().context("Falha ao localizar executável do Waitlist")?;
        let home = directories::UserDirs::new()
            .map(|u| u.home_dir().to_path_buf())
            .context("Falha ao localizar diretório Home do usuário")?;
        let agents_dir = home.join("Library").join("LaunchAgents");
        let plist_path = agents_dir.join("com.waitlist.app.plist");

        if enabled {
            std::fs::create_dir_all(&agents_dir)
                .context("Falha ao criar diretório ~/Library/LaunchAgents")?;
            let exe_str = exe_path.to_string_lossy();
            let plist_content = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.waitlist.app</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
        <string>--autostart</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
</dict>
</plist>
"#,
                exe_str
            );
            std::fs::write(&plist_path, plist_content)
                .context("Falha ao gravar LaunchAgent do macOS")?;
        } else if plist_path.exists() {
            std::fs::remove_file(&plist_path).context("Falha ao remover LaunchAgent do macOS")?;
        }
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        let exe_path =
            std::env::current_exe().context("Falha ao localizar executável do Waitlist")?;
        const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        if enabled {
            let exe_str = format!("\"{}\" --autostart", exe_path.to_string_lossy());
            let status = Command::new("reg")
                .args(["add", RUN_KEY, "/v", "Waitlist", "/t", "REG_SZ", "/d", &exe_str, "/f"])
                .status()
                .context("Falha ao executar reg add")?;
            if !status.success() {
                anyhow::bail!("Não foi possível habilitar inicialização automática no Windows.");
            }
        } else {
            let _ = Command::new("reg")
                .args(["delete", RUN_KEY, "/v", "Waitlist", "/f"])
                .status();
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        let exe_path =
            std::env::current_exe().context("Falha ao localizar executável do Waitlist")?;
        let config_dir = directories::BaseDirs::new()
            .map(|b| b.config_dir().to_path_buf())
            .context("Falha ao localizar ~/.config")?;
        let autostart_dir = config_dir.join("autostart");
        let desktop_path = autostart_dir.join("waitlist.desktop");

        if enabled {
            std::fs::create_dir_all(&autostart_dir)
                .context("Falha ao criar diretório ~/.config/autostart")?;
            let desktop_content = format!(
                "[Desktop Entry]\nType=Application\nName=Waitlist\nComment=Steam wishlist & price drop tracker\nExec=\"{}\" --autostart\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
                exe_path.to_string_lossy()
            );
            std::fs::write(&desktop_path, desktop_content)
                .context("Falha ao gravar ~/.config/autostart/waitlist.desktop")?;
        } else if desktop_path.exists() {
            std::fs::remove_file(&desktop_path).context("Falha ao remover ~/.config/autostart/waitlist.desktop")?;
        }
        Ok(())
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = enabled;
        Ok(())
    }
}

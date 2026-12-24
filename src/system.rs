use anyhow::{Context, Result};
use std::process::Command;

/// Sends a native OS desktop notification across macOS, Windows, and Linux.
pub fn send_notification(title: &str, body: &str) {
    #[cfg(target_os = "macos")]
    {
        let esc_title = title.replace('\\', "\\\\").replace('"', "\\\"");
        let esc_body = body.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!(
            "display notification \"{}\" with title \"{}\" sound name \"Glass\"",
            esc_body, esc_title
        );
        let _ = Command::new("osascript").args(["-e", &script]).spawn();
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
/// - macOS: manages `~/Library/LaunchAgents/com.waitlist.app.plist`
/// - Windows: manages `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Waitlist`
/// - Linux: manages `~/.config/autostart/waitlist.desktop` (XDG Autostart)
pub fn set_launch_at_login(enabled: bool) -> Result<()> {
    let exe_path = std::env::current_exe().context("Falha ao localizar executável do Waitlist")?;

    #[cfg(target_os = "macos")]
    {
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
        const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        if enabled {
            let exe_str = format!("\"{}\"", exe_path.to_string_lossy());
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
        let config_dir = directories::BaseDirs::new()
            .map(|b| b.config_dir().to_path_buf())
            .context("Falha ao localizar ~/.config")?;
        let autostart_dir = config_dir.join("autostart");
        let desktop_path = autostart_dir.join("waitlist.desktop");

        if enabled {
            std::fs::create_dir_all(&autostart_dir)
                .context("Falha ao criar diretório ~/.config/autostart")?;
            let desktop_content = format!(
                "[Desktop Entry]\nType=Application\nName=Waitlist\nComment=Steam wishlist & price drop tracker\nExec=\"{}\"\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
                exe_path.to_string_lossy()
            );
            std::fs::write(&desktop_path, desktop_content)
                .context("Falha ao gravar ~/.config/autostart/waitlist.desktop")?;
        } else if desktop_path.exists() {
            std::fs::remove_file(&desktop_path)
                .context("Falha ao remover ~/.config/autostart/waitlist.desktop")?;
        }
        Ok(())
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = (enabled, exe_path);
        Ok(())
    }
}

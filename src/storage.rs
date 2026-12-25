use crate::models::{AppState, LoadStatus};
use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Storage {
    pub covers_dir: PathBuf,
    pub state_path: PathBuf,
}

impl Storage {
    pub fn new() -> Result<Self> {
        let data_dir = ProjectDirs::from("com", "steamwishlist", "steam-wishlist-gpui")
            .map(|dirs| dirs.data_local_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("./data"));

        let covers_dir = data_dir.join("covers");
        fs::create_dir_all(&covers_dir)
            .with_context(|| format!("Falha ao criar diretório de cache em {:?}", covers_dir))?;

        let state_path = data_dir.join("wishlist_state.json");

        Ok(Self {
            covers_dir,
            state_path,
        })
    }

    /// Loads previously saved state from disk.
    /// Any game left in `Loading` (e.g. if the app was closed mid-fetch)
    /// is reset to `Pending` so progressive loading can resume cleanly.
    pub fn load_state(&self) -> AppState {
        if !self.state_path.exists() {
            return AppState::default();
        }

        let raw = match fs::read_to_string(&self.state_path) {
            Ok(content) => content,
            Err(_) => return AppState::default(),
        };

        let mut state: AppState = match serde_json::from_str(&raw) {
            Ok(parsed) => parsed,
            Err(_) => return AppState::default(),
        };

        for game in &mut state.games {
            if matches!(game.status, LoadStatus::Loading) {
                game.status = LoadStatus::Pending;
            }
            // Verify cached cover still exists on disk
            if let Some(ref path) = game.cover_path {
                if !path.exists() {
                    game.cover_path = None;
                }
            }
        }

        if let Some(ref path) = state.steam_avatar_path {
            if !path.exists() {
                state.steam_avatar_path = None;
            }
        }

        state
    }

    /// Atomically persists the application state to disk (write temp file + rename)
    /// so closing the app at any moment never corrupts saved progress.
    pub fn save_state(&self, state: &AppState) -> Result<()> {
        let tmp_path = self.state_path.with_extension("json.tmp");
        let serialized = serde_json::to_string_pretty(state)
            .context("Falha ao serializar estado da wishlist")?;

        fs::write(&tmp_path, serialized)
            .with_context(|| format!("Falha ao gravar arquivo temporário {:?}", tmp_path))?;
        fs::rename(&tmp_path, &self.state_path)
            .with_context(|| format!("Falha ao mover {:?} para {:?}", tmp_path, self.state_path))?;

        Ok(())
    }

    pub fn cover_file_path(&self, appid: u64) -> PathBuf {
        self.covers_dir.join(format!("{}.jpg", appid))
    }

    pub fn save_cover(&self, appid: u64, bytes: &[u8]) -> Result<PathBuf> {
        let path = self.cover_file_path(appid);
        let tmp_path = path.with_extension("jpg.tmp");
        fs::write(&tmp_path, bytes)
            .with_context(|| format!("Falha ao gravar capa temporária {:?}", tmp_path))?;
        fs::rename(&tmp_path, &path).with_context(|| format!("Falha ao salvar capa {:?}", path))?;
        Ok(path)
    }

    pub fn avatar_file_path(&self, steam_id: &str) -> PathBuf {
        self.covers_dir.join(format!("avatar_{}.jpg", steam_id))
    }

    pub fn save_avatar(&self, steam_id: &str, bytes: &[u8]) -> Result<PathBuf> {
        let path = self.avatar_file_path(steam_id);
        let tmp_path = path.with_extension("jpg.tmp");
        fs::write(&tmp_path, bytes)
            .with_context(|| format!("Falha ao gravar avatar temporário {:?}", tmp_path))?;
        fs::rename(&tmp_path, &path)
            .with_context(|| format!("Falha ao salvar avatar {:?}", path))?;
        Ok(path)
    }

    /// Exports the Waitlist state to a portable JSON file (stripping machine-specific paths).
    pub fn export_to_path(&self, state: &AppState, path: &Path) -> Result<()> {
        let mut portable = state.clone();
        portable.steam_avatar_path = None;
        for game in &mut portable.games {
            game.cover_path = None;
            if matches!(game.status, LoadStatus::Loading) {
                game.status = LoadStatus::Pending;
            }
        }

        let serialized = serde_json::to_string_pretty(&portable)
            .context("Falha ao serializar Waitlist para exportação")?;
        fs::write(path, serialized)
            .with_context(|| format!("Falha ao gravar arquivo de exportação {:?}", path))?;
        Ok(())
    }

    /// Imports a Waitlist state from a previously exported JSON file,
    /// re-linking any covers already cached locally on this machine.
    pub fn import_from_path(&self, path: &Path) -> Result<AppState> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("Falha ao ler arquivo {:?}", path))?;
        let mut state: AppState = serde_json::from_str(&raw)
            .context("Arquivo JSON inválido ou incompatível com o formato do Waitlist")?;

        for game in &mut state.games {
            if matches!(game.status, LoadStatus::Loading) {
                game.status = LoadStatus::Pending;
            }
            let local_cover = self.cover_file_path(game.appid);
            if local_cover.exists() {
                game.cover_path = Some(local_cover);
            } else {
                game.cover_path = None;
            }
        }

        Ok(state)
    }
}

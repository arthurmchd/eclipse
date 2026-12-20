use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::{AppHandle, Runtime};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::application::updates::{UpdateFailure, UpdateSource};

pub const ENDPOINT: &str = "https://github.com/arthurmchd/eclipse/releases/latest/download/latest.json";
pub const TIMEOUT_SECS: u64 = 30;

pub struct Pending<T> {
    update: Mutex<Option<T>>,
}

impl<T> Default for Pending<T> {
    fn default() -> Self {
        Self { update: Mutex::new(None) }
    }
}

impl<T: Clone> Pending<T> {
    pub fn set(&self, update: Option<T>) -> Result<(), UpdateFailure> {
        *self.update.lock().map_err(|_| UpdateFailure)? = update;
        Ok(())
    }

    pub fn get(&self) -> Option<T> {
        self.update.lock().ok().and_then(|update| update.clone())
    }

    pub fn install(&self, run: impl FnOnce(&T) -> Result<(), UpdateFailure>) -> Result<(), UpdateFailure> {
        let update = self.get().ok_or(UpdateFailure)?;
        run(&update)?;
        self.set(None)
    }
}

pub struct AppUpdater<R: Runtime> {
    app: AppHandle<R>,
    before_exit: Arc<dyn Fn() + Send + Sync>,
    pending: Pending<Update>,
}

impl<R: Runtime> AppUpdater<R> {
    pub fn new(app: AppHandle<R>, before_exit: Arc<dyn Fn() + Send + Sync>) -> Self {
        Self { app, before_exit, pending: Pending::default() }
    }
}

impl<R: Runtime> UpdateSource for AppUpdater<R> {
    fn check(&self) -> Result<Option<String>, UpdateFailure> {
        let before_exit = self.before_exit.clone();
        let updater = self.app.updater_builder().timeout(Duration::from_secs(TIMEOUT_SECS)).on_before_exit(move || before_exit()).build().map_err(|_| UpdateFailure)?;
        let found = tauri::async_runtime::block_on(updater.check()).map_err(|_| UpdateFailure)?;
        let version = found.as_ref().map(|update| update.version.clone());
        self.pending.set(found)?;
        Ok(version)
    }

    fn install(&self) -> Result<(), UpdateFailure> {
        self.pending.install(|update| tauri::async_runtime::block_on(update.download_and_install(|_, _| {}, || {})).map_err(|_| UpdateFailure))
    }
}

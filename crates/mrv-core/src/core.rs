use std::sync::Arc;

use mrv_store::Store;
use mrv_types::CORE_VERSION;

use crate::config::create_private_dir;
use crate::{CoreConfig, CoreError, CoreEvent, CoreInfo, EventBus, SettingsService};

/// The database file inside the data folder.
pub const DATABASE_FILE: &str = "mrvmail.sqlite";

const EVENT_CAPACITY: usize = 256;

/// The running core: the one entry point for everything mail.
pub struct Core {
    config: CoreConfig,
    store: Arc<Store>,
    events: EventBus,
    settings: SettingsService,
}

impl Core {
    // ANCHOR: core_open
    /// Creates the data folder if needed, opens and migrates the database,
    /// then announces [`CoreEvent::Started`].
    ///
    /// # Errors
    ///
    /// [`CoreError::DataDir`] if the folder can't be created, or
    /// [`CoreError::Store`] if the database can't be opened or migrated.
    pub fn open(config: CoreConfig) -> Result<Self, CoreError> {
        create_private_dir(&config.data_dir)?;
        let store = Arc::new(Store::open(
            &config.data_dir.join(DATABASE_FILE),
            CORE_VERSION,
        )?);
        let events = EventBus::new(EVENT_CAPACITY);
        let settings = SettingsService::new(Arc::clone(&store), events.clone());
        tracing::info!(data_dir = %config.data_dir.display(), "core started");
        events.emit(CoreEvent::Started);
        Ok(Self {
            config,
            store,
            events,
            settings,
        })
    }
    // ANCHOR_END: core_open

    /// Version, data folder, schema version and database size.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the database can't be read.
    pub fn info(&self) -> Result<CoreInfo, CoreError> {
        Ok(CoreInfo {
            version: CORE_VERSION.to_owned(),
            data_dir: self.config.data_dir.display().to_string(),
            schema_version: self.store.schema_version()?,
            db_size_bytes: self.store.file_size_bytes()?,
        })
    }

    /// The event bus; subscribe to hear about changes.
    #[must_use]
    pub fn events(&self) -> &EventBus {
        &self.events
    }

    /// Settings and UI state, stored as JSON.
    #[must_use]
    pub fn settings(&self) -> &SettingsService {
        &self.settings
    }

    /// Lets SQLite refresh its query planner statistics. Call it when the app
    /// is about to exit, as Panorama does on shutdown.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if the pragma fails.
    pub fn optimize(&self) -> Result<(), CoreError> {
        Ok(self.store.optimize()?)
    }

    /// Optimizes and closes the database.
    ///
    /// # Errors
    ///
    /// [`CoreError::Store`] if closing fails.
    pub fn shutdown(self) -> Result<(), CoreError> {
        tracing::info!("core shutting down");
        let Self {
            store, settings, ..
        } = self;
        drop(settings);
        match Arc::try_unwrap(store) {
            Ok(store) => Ok(store.close()?),
            // Only the services share the store, and they are gone. If that
            // ever changes, optimize now; the last owner closes the file.
            Err(shared) => Ok(shared.optimize()?),
        }
    }
}

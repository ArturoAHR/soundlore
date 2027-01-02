use std::fs::File;

use crate::{config::INSTANCE_LOCK_FILE_NAME, file::utils::get_application_directory_name};

#[derive(Debug, thiserror::Error)]
pub enum SingleInstanceLockError {
    #[error("application directory not found")]
    ApplicationDirectoryNotFound,

    #[error("existing instance detected")]
    ExistingInstanceDetected,

    #[error("lock file open failed - {0}")]
    OpeningLockFileFailed(#[from] std::io::Error),

    #[error("file locking failed - {0}")]
    LockFailed(std::fs::TryLockError),
}

pub struct SingleInstanceLock {
    _file: File,
}

impl SingleInstanceLock {
    /// Builds and returns an instance lock
    pub fn build() -> Result<Self, SingleInstanceLockError> {
        let application_directory_name = get_application_directory_name();

        let instance_lock_file_path = dirs::data_dir()
            .ok_or(SingleInstanceLockError::ApplicationDirectoryNotFound)?
            .join(application_directory_name)
            .join(INSTANCE_LOCK_FILE_NAME);

        let instance_lock_file = File::options()
            .write(true)
            .create(true)
            .truncate(true)
            .open(instance_lock_file_path)?;

        if let Err(error) = instance_lock_file.try_lock() {
            match error {
                std::fs::TryLockError::Error(_) => {
                    return Err(SingleInstanceLockError::LockFailed(error));
                }
                std::fs::TryLockError::WouldBlock => {
                    return Err(SingleInstanceLockError::ExistingInstanceDetected);
                }
            }
        }

        Ok(Self {
            _file: instance_lock_file,
        })
    }
}

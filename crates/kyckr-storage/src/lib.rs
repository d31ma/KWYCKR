mod storage;

use dyckr::failure::Failure;
pub use storage::{
    BusyClock, ManagedStorage, StorageProgram, StoreCall, StoreCallLog, StoreOperation,
};

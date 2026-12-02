mod storage;

pub use storage::{
    BusyClock, ManagedStorage, StorageProgram, StoreCall, StoreCallLog, StoreOperation,
};
use yckr_core::failure::Failure;

// Phatos Lab v2.0 - Libreria principale Rust
// Tutti i commenti in italiano

// Dichiarazione dei moduli
pub mod catalog;
pub mod image;
pub mod ai_bridge;
pub mod calibration;
pub mod export;
pub mod fs_watcher;
pub mod commands;

// Re-export per uso esterno
pub use catalog::*;
pub use image::*;
pub use ai_bridge::*;
pub use calibration::*;
pub use export::*;
pub use fs_watcher::*;

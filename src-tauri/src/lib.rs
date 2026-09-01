pub mod categories;
pub mod converter;
pub mod i18n;
pub mod settings;

#[cfg(feature = "desktop")]
mod desktop;
#[cfg(feature = "desktop")]
pub use desktop::run;

#[cfg(target_arch = "wasm32")]
mod wasm;

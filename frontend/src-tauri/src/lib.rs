// Select the native desktop implementation on computers and a mobile-safe
// Tauri entry point on Android. The original desktop source remains intact.
#[cfg(not(target_os = "android"))]
#[path = "desktop.rs"]
mod desktop;

#[cfg(not(target_os = "android"))]
pub use desktop::run;

#[cfg(target_os = "android")]
#[path = "android.rs"]
mod android;

#[cfg(target_os = "android")]
pub use android::run;

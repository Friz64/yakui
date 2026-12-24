#![allow(
    clippy::let_unit_value, // When implementing widgets, we want to spell
                            // out our Response type even if it's unit.
    clippy::new_without_default,
)]
#![doc = include_str!("../README.md")]

mod ignore_debug;

pub mod util;

pub mod border;
pub mod clipboard;
pub mod colors;
pub mod font;
pub mod shapes;
pub mod shorthand;
pub mod style;
pub mod text_renderer;
pub mod widgets;

use crate::clipboard::ClipboardHolder;

pub use self::shorthand::*;

pub use cosmic_text;
use yakui_core::Yakui;

#[doc(hidden)]
pub struct DocTest {
    state: yakui_core::Yakui,
}

impl DocTest {
    pub fn start() -> Self {
        let mut state = yakui_core::Yakui::new();
        state.start();
        Self { state }
    }
}

impl Drop for DocTest {
    fn drop(&mut self) {
        self.state.finish();
    }
}

#[cfg(feature = "smithay-clipboard")]
/// TODO: is this really safe??
pub fn provide_display(_yak: &mut Yakui, _display: &impl raw_window_handle::HasDisplayHandle) {
    match _display.display_handle() {
        Ok(handle) => {
            let clipboard = _yak.dom().get_global_or_init(ClipboardHolder::default);
            unsafe { clipboard.provide_display(handle.as_raw()) }
        }
        Err(err) => {
            log::error!("Failed to get display handle: {err:?}");
        }
    }
}

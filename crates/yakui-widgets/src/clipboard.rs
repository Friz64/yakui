use std::{cell::RefCell, rc::Rc};

#[derive(Clone)]
#[non_exhaustive]
pub struct ClipboardHolder {
    #[cfg(feature = "smithay-clipboard")]
    smithay_clipboard: Rc<RefCell<Option<smithay_clipboard::Clipboard>>>,
    #[cfg(feature = "arboard")]
    arboard: Option<Rc<RefCell<arboard::Clipboard>>>,
}

impl ClipboardHolder {
    pub fn new() -> Self {
        ClipboardHolder {
            #[cfg(feature = "smithay-clipboard")]
            smithay_clipboard: Rc::new(RefCell::new(None)),
            #[cfg(feature = "arboard")]
            arboard: match arboard::Clipboard::new() {
                Ok(c) => Some(Rc::new(RefCell::new(c))),
                Err(err) => {
                    log::error!("Failed to open clipboard: {err:?}");
                    None
                }
            },
        }
    }

    /// # Safety
    ///
    /// `handle` must be valid, and must remain valid for as long as the holder is alive.
    #[cfg(feature = "smithay-clipboard")]
    pub unsafe fn provide_display(&self, handle: raw_window_handle::RawDisplayHandle) {
        if let raw_window_handle::RawDisplayHandle::Wayland(raw) = handle {
            self.smithay_clipboard.replace(Some(unsafe {
                smithay_clipboard::Clipboard::new(raw.display.as_ptr())
            }));
        }
    }

    #[cfg(feature = "smithay-clipboard")]
    fn operate_smithay_clipboard<T>(
        &self,
        callback: impl FnOnce(&smithay_clipboard::Clipboard) -> std::io::Result<T>,
    ) -> Option<T> {
        self.smithay_clipboard
            .borrow()
            .as_ref()
            .and_then(|clipboard| match callback(clipboard) {
                Ok(v) => Some(v),
                Err(err) => {
                    log::error!("Failed to operate on arboard clipboard: {err:?}");
                    None
                }
            })
    }

    #[cfg(feature = "arboard")]
    fn operate_arboard<T>(
        &self,
        callback: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>,
    ) -> Option<T> {
        let inner = self.arboard.as_ref().map(|inner| inner.borrow_mut());
        match inner {
            Some(mut clipboard) => match callback(&mut clipboard) {
                Ok(v) => Some(v),
                Err(err) => {
                    log::error!("Failed to operate on arboard clipboard: {err:?}");
                    None
                }
            },
            None => {
                log::error!("Failed to operate on arboard clipboard: clipboard failed to open");
                None
            }
        }
    }

    pub fn copy(&self, text: &str) {
        #[cfg(feature = "smithay-clipboard")]
        if self
            .operate_smithay_clipboard(|clipboard| {
                clipboard.store(text);
                Ok(())
            })
            .is_some()
        {
            return;
        }

        #[cfg(feature = "arboard")]
        self.operate_arboard(|clipboard| {
            clipboard.set_text(text)?;
            Ok(())
        });
    }

    #[allow(unreachable_code, clippy::needless_return)]
    pub fn paste(&self) -> Option<String> {
        #[cfg(feature = "smithay-clipboard")]
        if let Some(s) = self.operate_smithay_clipboard(|clipboard| clipboard.load()) {
            return Some(s);
        }

        #[cfg(feature = "arboard")]
        return self.operate_arboard(|clipboard| clipboard.get_text());
        return None;
    }
}

impl Default for ClipboardHolder {
    fn default() -> Self {
        Self::new()
    }
}

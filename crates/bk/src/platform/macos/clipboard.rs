use freya_clipboard::copypasta::{
    ClipboardContext, ClipboardProvider, nop_clipboard::NopClipboardContext,
};

#[derive(Clone)]
pub(crate) struct Clipboard {
    system: bool,
}

impl Clipboard {
    pub(crate) fn system() -> Self {
        Self { system: true }
    }

    pub(crate) fn primary() -> Self {
        Self { system: false }
    }

    // Linux's primary selection wakes its runner through the ping; macOS's board needs none.
    #[cfg(feature = "testing")]
    pub(crate) fn new(_: crate::platform::calloop::ping::Ping) -> Self {
        Self::primary()
    }

    pub(crate) fn provider(&self) -> Box<dyn ClipboardProvider> {
        match ClipboardContext::new() {
            Ok(context) if self.system => Box::new(context),
            _ => Box::new(NopClipboardContext::new().expect("the nop clipboard cannot fail")),
        }
    }
}

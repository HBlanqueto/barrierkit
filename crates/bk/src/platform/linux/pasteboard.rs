use crate::{drag::DragPayload, platform::linux::clipboard::Clipboard};
use freya_core::integration::GlobalContexts;

// The Wayland clipboard holds text, HTML and files here: images and private boards report that they cannot be held.
pub(crate) fn write(name: Option<&str>, payload: &DragPayload) -> bool {
    match (name, payload) {
        (None, DragPayload::Text(text)) => {
            freya_clipboard::prelude::Clipboard::set(text.clone()).is_ok()
        }
        (None, DragPayload::Html { .. } | DragPayload::Files(_)) => clipboard()
            .map(|clipboard| clipboard.set(payload.clone()))
            .is_some(),
        _ => false,
    }
}

pub(crate) fn read(name: Option<&str>) -> Option<DragPayload> {
    name.is_none()
        .then(clipboard)
        .flatten()
        .and_then(|clipboard| clipboard.payload())
}

fn clipboard() -> Option<Clipboard> {
    GlobalContexts::try_get().and_then(|contexts| contexts.try_get_context::<Clipboard>())
}

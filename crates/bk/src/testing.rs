//! A whole window of an app in Freya's test runner (`freya_testing`), with what the kit's runtime gives a window.

use freya_testing::TestingRunner;
use torin::prelude::Size2D;

use crate::app::{Application, MenuActions};
use crate::platform::WindowControls;

/// The first window of an [`Application`] in Freya's test runner; [`perform`](Self::perform) sends it menu actions.
pub struct TestWindow {
    pub runner: TestingRunner,
    actions: MenuActions,
}

impl TestWindow {
    /// Opens `app`'s first window at `size` and lays it out once.
    pub fn new(app: Application, size: Size2D) -> Self {
        let (scenes, launch) = app.launch().expect("an Application declares its window");
        let (options, root) = scenes.window(launch, None);
        let actions = MenuActions::default();
        let provided = actions.clone();
        let (mut runner, ()) = TestingRunner::new(
            root,
            size,
            move |runner| {
                let (controls, timers) = WindowControls::detached(&options);
                runner.provide_root_context(move || timers);
                runner.provide_root_context(move || controls);
                runner.provide_root_context(move || provided);
            },
            1.0,
        );
        runner.sync_and_update();
        Self { runner, actions }
    }

    /// Sends a menu action to every `use_menu_action` of the window, as its menu bar or shortcut would, then updates it.
    pub fn perform(&mut self, action: &str) {
        self.actions.dispatch(action);
        self.runner.sync_and_update();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use torin::prelude::Size2D;

    use super::TestWindow;
    use crate::app::use_menu_action;
    use crate::prelude::*;

    thread_local! {
        static PERFORMED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn window() -> impl IntoElement {
        use_menu_action(|id| {
            PERFORMED.with(|performed| performed.borrow_mut().push(id.to_owned()))
        });
        Text::new("Window")
    }

    #[test]
    fn a_performed_action_reaches_the_windows_menu_handlers() {
        let app = Application::new("com.example.testing").window("Window", window);
        let mut window = TestWindow::new(app, Size2D::new(300.0, 200.0));
        window.perform("back");
        assert!(PERFORMED.with(|performed| performed.borrow().contains(&"back".to_owned())));
    }
}

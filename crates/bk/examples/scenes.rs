use bk::prelude::*;

fn main() -> Result<(), RunError> {
    Application::new("com.example.scenes")
        .window("Notes", || {
            let open = use_open_window();
            let open_note = open.clone();
            VStack::new()
                .child(Button::new("Open the inspector").on_press(move |_| open.open("inspector")))
                .child(Button::new("Open note 7").on_press(move |_| open_note.open_value(7_u32)))
        })
        .scene(Window::new("inspector", "Inspector", || {
            Text::new("Inspector")
        }))
        .scene(WindowGroup::for_value("note", "Note", |id: u32| {
            Text::new(format!("Note {id}"))
        }))
        .scene(
            Settings::new(|| {
                let page = |title: &'static str| {
                    VStack::new()
                        .width(Size::px(377.0))
                        .height(Size::px(160.0))
                        .child(Text::new(title))
                };
                TabView::new("Settings")
                    .style(|_| TabViewStyle::toolbar())
                    .tab(Symbol::GearShape, "General", page("General"))
                    .tab(Symbol::GearShape2, "Advanced", page("Advanced"))
            })
            .options(|w| {
                w.window_style(WindowStyle::HiddenTitleBar)
                    .window_resizability(WindowResizability::ContentSize)
            }),
        )
        .commands(Commands::new())
        .run()
}

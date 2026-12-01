use bk::prelude::*;

const COLORS: [(u8, u8, u8); 6] = [
    (230, 60, 60),
    (240, 150, 40),
    (240, 210, 50),
    (60, 190, 90),
    (50, 110, 230),
    (150, 70, 210),
];

fn bands() -> Element {
    COLORS
        .iter()
        .fold(VStack::new().spacing(0.0).expanded(), |stack, &color| {
            stack.child(
                rect()
                    .width(Size::fill())
                    .height(Size::percent(100.0 / COLORS.len() as f32))
                    .background(color),
            )
        })
        .into_element()
}

fn main() -> Result<(), RunError> {
    Application::new("com.example.labscroll")
        .window("Lab", || {
            let selection = use_state(|| 0);
            let sidebar = (0..40).fold(Sidebar::new().traffic_lights(true), |sidebar, index| {
                sidebar.child(
                    SidebarItem::new(format!("Item {index}"))
                        .symbol(Symbol::Photo)
                        .tag(selection, index),
                )
            });
            let detail = ZStack::new()
                .expanded()
                .alignment(ContentAlignment::TOP)
                .child(bands())
                .child(Titlebar::new().with_sidebar(true));
            SplitView::new(sidebar, detail).sidebar_width(220.0)
        })
        .options(|window| {
            window
                .size((520, 580))
                .window_style(WindowStyle::HiddenTitleBar)
        })
        .run()
}

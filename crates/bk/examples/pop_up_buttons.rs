use bk::menu::MenuIcon;
use bk::prelude::*;
use bk::theme::use_appearance;
use ctappearance::ColorScheme;

#[derive(PartialEq)]
struct Column(ColorScheme);

impl Component for Column {
    fn render(&self) -> impl IntoElement {
        let scheme = self.0;
        use_appearance(move |config| config.color_scheme = scheme);
        let sort = use_state(|| 0usize);
        let group = use_state(|| 1usize);
        let shown = use_state(|| 0usize);
        VStack::new()
            .padding(20.0)
            .spacing(12.0)
            .cross_align(Alignment::Start)
            .background_style(ShapeStyle::Role(Role::WindowBackground))
            .child(PopUpButton::new("Sort By", sort).item("None").item("Name"))
            .child(
                PopUpButton::new("Group By", group)
                    .item("None")
                    .item("Kind")
                    .size(ControlSize::Small)
                    .width(Size::px(173.0)),
            )
            .child(
                PopUpButton::new("New windows show", shown)
                    .icon_item("Home", MenuIcon::System(Symbol::House))
                    .item("Desktop")
                    .width(Size::px(284.0)),
            )
    }
}

fn main() -> Result<(), RunError> {
    Application::new("com.example.popupbuttons")
        .window("Pop-up buttons", || {
            HStack::new()
                .spacing(0.0)
                .child(Column(ColorScheme::Light))
                .child(Column(ColorScheme::Dark))
        })
        .run()
}

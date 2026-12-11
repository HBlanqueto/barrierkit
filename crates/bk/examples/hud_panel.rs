use bk::prelude::*;

fn main() -> Result<(), RunError> {
    run_window(
        || {
            let exposure = use_state(|| 0.5);
            let contrast = use_state(|| 0.5);
            VStack::new()
                .expanded()
                .child(Titlebar::new().title("Adjust"))
                .child(
                    VStack::new()
                        .spacing(SPACE_3)
                        .padding(SPACE_4)
                        .child(Slider::new("Exposure", exposure))
                        .child(Slider::new("Contrast", contrast)),
                )
        },
        WindowOptions::new("Adjust", "com.example.adjust")
            .size((280, 160))
            .hud(true),
    )
}

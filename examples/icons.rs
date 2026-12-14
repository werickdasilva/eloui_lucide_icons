use eloui_icon::icon;
use eloui_lucide_icons::{LucideIcons, LucideIcon, LucideIconExt};
use xilem::masonry::layout::AsUnit;
use xilem::view::{flex_col, flex_row, label};
use xilem::winit::error::EventLoopError;
use xilem::{Color, EventLoop, WidgetView, WindowOptions, Xilem};

struct AppState;

fn app_logic(_state: &mut AppState) -> impl WidgetView<AppState> + use<> {
    let size = 28.px();

    flex_col((
        label("Lucide Icons"),
        flex_row((
            icon(LucideIcon::new(LucideIcons::UserGroup))
                .size(size)
                .color(Color::from_rgb8(240, 244, 248)),
            icon(LucideIcons::Magnet.stroke_width(1.5))
                .size(size)
                .color(Color::from_rgb8(128, 233, 10)),
            icon(LucideIcons::Sparkles.stroke_width(2.5))
                .size(40.px())
                .color(Color::from_rgb8(56, 189, 248)),
        )),

        label("Lucide Icons normal"),
            flex_row((
                icon(LucideIcon::new(LucideIcons::LogIn)),
                icon(LucideIcon::new(LucideIcons::AArrowDown)),
                icon(LucideIcon::new(LucideIcons::X)),
                icon(LucideIcon::new(LucideIcons::Check)),
                icon(LucideIcon::new(LucideIcons::Search)),
                icon(LucideIcon::new(LucideIcons::Plus)),
                icon(LucideIcon::new(LucideIcons::ChevronRight)),
                icon(LucideIcon::new(LucideIcons::Info)),
                

            ))
    ))
}

fn main() -> Result<(), EventLoopError> {
    let app = Xilem::new_simple(
        AppState,
        app_logic,
        WindowOptions::new("Lucide Icons + crates/icons"),
    );
    app.run_in(EventLoop::with_user_event())?;
    Ok(())
}

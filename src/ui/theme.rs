//! Корпоративная тема оформления (светлая и тёмная).
use eframe::egui::{self, Color32, CornerRadius, Margin, Shadow, Stroke, Theme, Visuals};

pub const PRIMARY: Color32 = Color32::from_rgb(0, 130, 144); // #008290
pub const PRIMARY_DARK: Color32 = Color32::from_rgb(0, 104, 115); // #006873
pub const CYAN: Color32 = Color32::from_rgb(1, 173, 186); // #01ADBA
pub const ACCENT: Color32 = Color32::from_rgb(234, 91, 12); // #EA5B0C
pub const GRAPHITE: Color32 = Color32::from_rgb(49, 45, 45); // #312D2D
pub const LIGHT_BLUE: Color32 = Color32::from_rgb(189, 226, 238); // #BDE2EE

pub struct Palette {
    pub network: Color32,
    pub pump: Color32,
    pub source: Color32,
    pub operating_point: Color32,
    pub pin_input: Color32,
    pub pin_output: Color32,
}

impl Palette {
    pub fn for_theme(dark: bool) -> Self {
        if dark {
            Self {
                network: Color32::from_rgb(59, 183, 196),
                pump: Color32::from_rgb(255, 138, 76),
                source: Color32::from_rgb(229, 184, 74),
                operating_point: Color32::from_rgb(87, 196, 142),
                pin_input: Color32::from_rgb(240, 119, 110),
                pin_output: Color32::from_rgb(87, 196, 142),
            }
        } else {
            Self {
                network: PRIMARY,
                pump: Color32::from_rgb(224, 90, 31),
                source: Color32::from_rgb(201, 154, 30),
                operating_point: Color32::from_rgb(46, 158, 107),
                pin_input: Color32::from_rgb(209, 75, 66),
                pin_output: Color32::from_rgb(46, 158, 107),
            }
        }
    }
}

fn corner(_radius: u8) -> CornerRadius {
    CornerRadius::same(0)
}

fn light_visuals() -> Visuals {
    let mut v = Visuals::light();

    v.weak_text_color = Some(Color32::from_rgb(110, 119, 120));

    v.panel_fill = Color32::from_rgb(242, 245, 245);
    v.window_fill = Color32::WHITE;
    v.window_stroke = Stroke::new(1.0, Color32::from_rgb(203, 213, 213));
    v.window_corner_radius = corner(8);
    v.menu_corner_radius = corner(6);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;

    v.faint_bg_color = Color32::from_rgb(233, 238, 238);
    v.extreme_bg_color = Color32::WHITE;
    v.text_edit_bg_color = Some(Color32::WHITE);
    v.code_bg_color = Color32::from_rgb(233, 238, 238);

    v.hyperlink_color = PRIMARY;
    v.warn_fg_color = ACCENT;
    v.error_fg_color = Color32::from_rgb(192, 57, 43);

    v.selection.bg_fill = PRIMARY;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);

    v.widgets.noninteractive.bg_fill = v.panel_fill;
    v.widgets.noninteractive.weak_bg_fill = v.panel_fill;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(213, 221, 221));
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, GRAPHITE);
    v.widgets.noninteractive.corner_radius = corner(4);

    v.widgets.inactive.bg_fill = Color32::WHITE;
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(232, 237, 237);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(207, 217, 217));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, GRAPHITE);
    v.widgets.inactive.corner_radius = corner(4);

    v.widgets.hovered.bg_fill = Color32::from_rgb(227, 240, 241);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(215, 233, 235);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(127, 181, 187));
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, Color32::from_rgb(31, 78, 83));
    v.widgets.hovered.corner_radius = corner(4);

    v.widgets.active.bg_fill = LIGHT_BLUE;
    v.widgets.active.weak_bg_fill = LIGHT_BLUE;
    v.widgets.active.bg_stroke = Stroke::new(1.0, PRIMARY);
    v.widgets.active.fg_stroke = Stroke::new(1.5, GRAPHITE);
    v.widgets.active.corner_radius = corner(4);

    v.widgets.open.bg_fill = Color32::from_rgb(227, 240, 241);
    v.widgets.open.weak_bg_fill = Color32::from_rgb(215, 233, 235);
    v.widgets.open.bg_stroke = Stroke::new(1.0, Color32::from_rgb(127, 181, 187));
    v.widgets.open.fg_stroke = Stroke::new(1.0, Color32::from_rgb(31, 78, 83));
    v.widgets.open.corner_radius = corner(4);

    v.striped = true;
    v.button_frame = true;
    v.collapsing_header_frame = true;

    v
}

fn dark_visuals() -> Visuals {
    let mut v = Visuals::dark();

    v.weak_text_color = Some(Color32::from_rgb(168, 168, 170));

    // Тёмная тема: нейтральный графит без цветного подтона.
    v.panel_fill = Color32::from_rgb(58, 58, 59); // #3A3A3B
    v.window_fill = Color32::from_rgb(69, 69, 70); // #454546
    v.window_stroke = Stroke::new(1.0, Color32::from_rgb(104, 104, 107)); // #68686B
    v.window_corner_radius = corner(8);
    v.menu_corner_radius = corner(6);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;

    v.faint_bg_color = Color32::from_rgb(68, 68, 70);
    v.extreme_bg_color = Color32::from_rgb(48, 48, 49); // #303031
    v.text_edit_bg_color = Some(Color32::from_rgb(48, 48, 49));
    v.code_bg_color = Color32::from_rgb(58, 58, 59);

    v.hyperlink_color = Color32::from_rgb(53, 180, 194);
    v.warn_fg_color = Color32::from_rgb(255, 154, 92);
    v.error_fg_color = Color32::from_rgb(255, 123, 110);

    v.selection.bg_fill = Color32::from_rgb(14, 139, 151); // #0E8B97
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);

    v.widgets.noninteractive.bg_fill = v.panel_fill;
    v.widgets.noninteractive.weak_bg_fill = v.panel_fill;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(104, 104, 107));
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(236, 236, 236));
    v.widgets.noninteractive.corner_radius = corner(4);

    v.widgets.inactive.bg_fill = Color32::from_rgb(80, 80, 82); // #505052
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(80, 80, 82);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(104, 104, 107));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(236, 236, 236));
    v.widgets.inactive.corner_radius = corner(4);

    v.widgets.hovered.bg_fill = Color32::from_rgb(94, 94, 96); // #5E5E60
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(94, 94, 96);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(122, 122, 126));
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, Color32::WHITE);
    v.widgets.hovered.corner_radius = corner(4);

    v.widgets.active.bg_fill = Color32::from_rgb(14, 139, 151); // #0E8B97
    v.widgets.active.weak_bg_fill = Color32::from_rgb(14, 139, 151);
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_rgb(73, 182, 194));
    v.widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
    v.widgets.active.corner_radius = corner(4);

    v.widgets.open.bg_fill = Color32::from_rgb(94, 94, 96);
    v.widgets.open.weak_bg_fill = Color32::from_rgb(94, 94, 96);
    v.widgets.open.bg_stroke = Stroke::new(1.0, Color32::from_rgb(122, 122, 126));
    v.widgets.open.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    v.widgets.open.corner_radius = corner(4);

    v.striped = true;
    v.button_frame = true;
    v.collapsing_header_frame = true;

    v
}

fn apply_spacing(style: &mut egui::Style) {
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.interact_size = egui::vec2(40.0, 26.0);
    style.spacing.window_margin = Margin::same(10);
    style.spacing.menu_margin = Margin::same(6);
}

/// Установить тему оформления.
pub fn apply(ctx: &egui::Context, dark: bool) {
    // Оформляем оба варианта, чтобы переключение было мгновенным.
    for (theme, visuals) in [
        (Theme::Light, light_visuals()),
        (Theme::Dark, dark_visuals()),
    ] {
        ctx.set_visuals_of(theme, visuals);
        ctx.style_mut_of(theme, apply_spacing);
    }
    ctx.set_theme(if dark { Theme::Dark } else { Theme::Light });
}

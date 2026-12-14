use std::sync::Arc;

use eloui_icon::{
    IconSource,
    usvg::{Options, Tree},
};
pub use lucide_static_svg::Icon as LucideIcons;

#[derive(Debug, Clone, Copy, Eq, Hash)]
pub struct LucideIcon {
    pub icon: LucideIcons,
    pub stroke_bits: u32,
}

impl PartialEq for LucideIcon {
    fn eq(&self, other: &Self) -> bool {
        self.icon == other.icon && self.stroke_bits == other.stroke_bits
    }
}

impl LucideIcon {
    pub const fn new(icon: LucideIcons) -> Self {
        Self {
            icon,
            stroke_bits: 2.0_f32.to_bits(),
        }
    }

    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_bits = width.to_bits();
        self
    }

    pub const fn stroke_width_value(self) -> f32 {
        f32::from_bits(self.stroke_bits)
    }
}

impl From<LucideIcons> for LucideIcon {
    fn from(icon: LucideIcons) -> Self {
        Self::new(icon)
    }
}

pub trait LucideIconExt {
    fn stroke_width(self, width: f32) -> LucideIcon;
}

impl LucideIconExt for LucideIcons {
    fn stroke_width(self, width: f32) -> LucideIcon {
        LucideIcon::new(self).stroke_width(width)
    }
}

impl IconSource for LucideIcon {
    type CacheKey = (LucideIcons, u32);

    fn cache_key(&self) -> Self::CacheKey {
        (self.icon, self.stroke_bits)
    }

    fn build_tree(&self, color: [u8; 4]) -> Arc<Tree> {
        build_lucide_tree(self.icon, color, self.stroke_width_value())
    }
}

fn build_lucide_tree(icon: LucideIcons, color: [u8; 4], stroke_width: f32) -> Arc<Tree> {
    let [r, g, b, a] = color;
    let hex_color = format!("#{r:02x}{g:02x}{b:02x}");

    let mut svg_data = icon.svg_str().replace("currentColor", &hex_color).replace(
        r#"stroke-width="2""#,
        &format!(r#"stroke-width="{stroke_width}""#),
    );

    if a < 255 {
        let opacity = (a as f32) / 255.0;
        svg_data = svg_data.replace("<svg ", &format!(r#"<svg stroke-opacity="{opacity:.3}" "#));
    }

    let tree = Tree::from_str(&svg_data, &Options::default()).expect("SVG do Lucide inválido");
    Arc::new(tree)
}

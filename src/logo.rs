// SPDX-License-Identifier: LicenseRef-MOL-1.0
use orbit_kit::{
    geom::{Rect, Size},
    painter::Painter,
    widget::PaintCx,
    Cx, Widget,
};
use tiny_skia::Pixmap;

pub struct Logo {
    dark: Pixmap,
    light: Pixmap,
}

impl Logo {
    pub fn new() -> Self {
        Self {
            dark: Pixmap::decode_png(include_bytes!("../assets/dunkel.png")).expect("dark logo"),
            light: Pixmap::decode_png(include_bytes!("../assets/hell.png")).expect("light logo"),
        }
    }
}

impl Widget for Logo {
    fn measure(&mut self, _: &mut Cx<'_>, avail: Size) -> Size {
        let w = avail.w.clamp(0., 560.);
        Size::new(w, w * 400. / 1024.)
    }
    fn paint(&mut self, p: &mut Painter<'_>, cx: &PaintCx) {
        let r = cx.rect;
        let w = r.w.min(560.).min(r.h * 1024. / 400.);
        let h = w * 400. / 1024.;
        let bg = p.theme().palette.window;
        let pix = if u32::from(bg.r) * 299 + u32::from(bg.g) * 587 + u32::from(bg.b) * 114 < 128000
        {
            &self.dark
        } else {
            &self.light
        };
        p.image(
            Rect::new(r.x + (r.w - w) / 2., r.y + (r.h - h) / 2., w, h),
            pix,
            1.,
        );
    }
}
#[test]
fn brand_dimensions() {
    let logo = Logo::new();
    for p in [logo.light, logo.dark] {
        assert_eq!((p.width(), p.height()), (1024, 400));
    }
}

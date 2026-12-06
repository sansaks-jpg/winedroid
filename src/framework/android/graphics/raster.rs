use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use skia_safe::{
    canvas, paint, surfaces, AlphaType, BlendMode, ClipOp, Color, ColorType, Data, FilterMode,
    Font, FontMgr, FontStyle, Image, ImageInfo, MipmapMode, Paint, Path, PathBuilder,
    PathDirection, Point, RRect, Rect, SamplingOptions, Typeface, M44,
};

use crate::framework::prelude::*;
use crate::framework::state::SurfacePostedFrame;

enum RasterTarget {
    Bitmap { key: String, width: i32, height: i32 },
    SurfaceHolder { key: String, width: i32, height: i32 },
}

fn default_regular_typeface() -> Option<Typeface> {
    static TYPEFACE: OnceLock<Option<Typeface>> = OnceLock::new();
    TYPEFACE
        .get_or_init(|| {
            FontMgr::new()
                .new_from_data(include_bytes!("../../../../assets/fonts/Roboto-Regular.ttf"), None)
                .or_else(|| FontMgr::default().match_family_style("", FontStyle::normal()))
        })
        .clone()
}

fn default_bold_typeface() -> Option<Typeface> {
    static TYPEFACE: OnceLock<Option<Typeface>> = OnceLock::new();
    TYPEFACE
        .get_or_init(|| {
            FontMgr::new()
                .new_from_data(include_bytes!("../../../../assets/fonts/Roboto-Bold.ttf"), None)
                .or_else(|| FontMgr::default().match_family_style("", FontStyle::bold()))
        })
        .clone()
}

pub(crate) fn skia_matrix_from_values(v: &[f32; 9]) -> skia_safe::Matrix {
    skia_safe::Matrix::new_all(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8])
}

pub(crate) fn values_from_skia_matrix(m: &skia_safe::Matrix) -> [f32; 9] {
    [m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]]
}

fn argb_to_skia_color(argb: u32) -> Color {
    Color::from_argb(
        ((argb >> 24) & 0xff) as u8,
        ((argb >> 16) & 0xff) as u8,
        ((argb >> 8) & 0xff) as u8,
        (argb & 0xff) as u8,
    )
}

fn blend_mode_from_name(name: &str) -> BlendMode {
    // cite: frameworks-base BlendMode.java#CLEAR, SRC, DST, SRC_OVER, DST_OVER, SRC_IN, DST_IN, SRC_OUT, DST_OUT, SRC_ATOP, DST_ATOP, XOR, PLUS, MODULATE, SCREEN, OVERLAY, DARKEN, LIGHTEN, COLOR_DODGE, COLOR_BURN, HARD_LIGHT, SOFT_LIGHT, DIFFERENCE, EXCLUSION, MULTIPLY, HUE, SATURATION, COLOR, LUMINOSITY
    // cite: frameworks-base PorterDuff.java#Mode
    match name.rsplit('.').next().unwrap_or(name) {
        "CLEAR" => BlendMode::Clear,
        "SRC" => BlendMode::Src,
        "DST" => BlendMode::Dst,
        "SRC_OVER" => BlendMode::SrcOver,
        "DST_OVER" => BlendMode::DstOver,
        "SRC_IN" => BlendMode::SrcIn,
        "DST_IN" => BlendMode::DstIn,
        "SRC_OUT" => BlendMode::SrcOut,
        "DST_OUT" => BlendMode::DstOut,
        "SRC_ATOP" => BlendMode::SrcATop,
        "DST_ATOP" => BlendMode::DstATop,
        "XOR" => BlendMode::Xor,
        "ADD" | "PLUS" => BlendMode::Plus,
        "MODULATE" | "MULTIPLY" => BlendMode::Modulate,
        "SCREEN" => BlendMode::Screen,
        "OVERLAY" => BlendMode::Overlay,
        "DARKEN" => BlendMode::Darken,
        "LIGHTEN" => BlendMode::Lighten,
        "COLOR_DODGE" => BlendMode::ColorDodge,
        "COLOR_BURN" => BlendMode::ColorBurn,
        "HARD_LIGHT" => BlendMode::HardLight,
        "SOFT_LIGHT" => BlendMode::SoftLight,
        "DIFFERENCE" => BlendMode::Difference,
        "EXCLUSION" => BlendMode::Exclusion,
        "HUE" => BlendMode::Hue,
        "SATURATION" => BlendMode::Saturation,
        "COLOR" => BlendMode::Color,
        "LUMINOSITY" => BlendMode::Luminosity,
        _ => BlendMode::SrcOver,
    }
}

fn build_skia_path(ops: &[PathOp]) -> Path {
    let mut builder = PathBuilder::new();
    for op in ops {
        match op {
            PathOp::MoveTo { x, y } => {
                builder.move_to(Point::new(*x, *y));
            }
            PathOp::LineTo { x, y } => {
                builder.line_to(Point::new(*x, *y));
            }
            PathOp::RLineTo { dx, dy } => {
                builder.r_line_to((*dx, *dy));
            }
            PathOp::QuadTo { x1, y1, x2, y2 } => {
                builder.quad_to(Point::new(*x1, *y1), Point::new(*x2, *y2));
            }
            PathOp::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
            } => {
                builder.cubic_to(
                    Point::new(*x1, *y1),
                    Point::new(*x2, *y2),
                    Point::new(*x3, *y3),
                );
            }
            PathOp::RCubicTo {
                dx1,
                dy1,
                dx2,
                dy2,
                dx3,
                dy3,
            } => {
                builder.r_cubic_to((*dx1, *dy1), (*dx2, *dy2), (*dx3, *dy3));
            }
            PathOp::BooleanOp { left, right, op } => {
                let lp = build_skia_path(left);
                let rp = build_skia_path(right);
                let sk_op = match op {
                    crate::ui::ActivityRuntimeCanvasPathBooleanOp::Difference => {
                        skia_safe::PathOp::Difference
                    }
                    crate::ui::ActivityRuntimeCanvasPathBooleanOp::Intersect => {
                        skia_safe::PathOp::Intersect
                    }
                    crate::ui::ActivityRuntimeCanvasPathBooleanOp::Union => {
                        skia_safe::PathOp::Union
                    }
                    crate::ui::ActivityRuntimeCanvasPathBooleanOp::Xor => skia_safe::PathOp::XOR,
                    crate::ui::ActivityRuntimeCanvasPathBooleanOp::ReverseDifference => {
                        skia_safe::PathOp::ReverseDifference
                    }
                };
                if let Some(result) = lp.op(&rp, sk_op) {
                    builder.add_path(&result, None);
                }
            }
            PathOp::Rect {
                left,
                top,
                right,
                bottom,
                clockwise,
            } => {
                let dir = if *clockwise {
                    PathDirection::CW
                } else {
                    PathDirection::CCW
                };
                builder.add_rect(Rect::new(*left, *top, *right, *bottom), dir, None);
            }
            PathOp::RoundRect {
                left,
                top,
                right,
                bottom,
                radii,
                clockwise,
            } => {
                let r = |i: usize| radii.get(i).copied().unwrap_or(0.0);
                let pts = [
                    Point::new(r(0), r(1)),
                    Point::new(r(2), r(3)),
                    Point::new(r(4), r(5)),
                    Point::new(r(6), r(7)),
                ];
                let rrect = RRect::new_rect_radii(Rect::new(*left, *top, *right, *bottom), &pts);
                let dir = if *clockwise {
                    PathDirection::CW
                } else {
                    PathDirection::CCW
                };
                builder.add_rrect(rrect, dir, None);
            }
            PathOp::Close => {
                builder.close();
            }
        }
    }
    builder.detach()
}

fn clip_op_from_value(op: &DexValue) -> ClipOp {
    match op {
        DexValue::Reference(v) if v.ends_with(".DIFFERENCE") => ClipOp::Difference,
        _ => ClipOp::Intersect,
    }
}

fn image_from_argb_pixels(width: u32, height: u32, argb: &[u32]) -> Option<Image> {
    if width == 0 || height == 0 {
        return None;
    }
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for &px in argb {
        let a = ((px >> 24) & 0xff) as u8;
        let r = ((px >> 16) & 0xff) as u8;
        let g = ((px >> 8) & 0xff) as u8;
        let b = (px & 0xff) as u8;
        rgba.push(r);
        rgba.push(g);
        rgba.push(b);
        rgba.push(a);
    }
    let info = ImageInfo::new(
        (width as i32, height as i32),
        ColorType::RGBA8888,
        AlphaType::Unpremul,
        None,
    );
    skia_safe::images::raster_from_data(&info, Data::new_copy(&rgba), (width as usize) * 4)
}

fn configure_font(mut font: Font) -> Font {
    font.set_subpixel(true);
    font.set_edging(skia_safe::font::Edging::AntiAlias);
    font
}

fn is_skipped_canvas_char(ch: char) -> bool {
    (ch < ' ' && ch != '\t')
        || ch == '\u{7f}'
        || matches!(
            ch,
            '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{fe0e}' | '\u{fe0f}' | '\u{feff}'
        )
}

fn lookup_fallback_typeface(ch: char) -> Option<Typeface> {
    thread_local! {
        static CACHE: RefCell<HashMap<u32, Option<Typeface>>> = RefCell::new(HashMap::new());
    }
    let code = ch as u32;
    CACHE.with(|cache| {
        if let Some(found) = cache.borrow().get(&code) {
            return found.clone();
        }
        let resolved = default_regular_typeface()
            .filter(|tf| tf.unichar_to_glyph(ch as i32) != 0)
            .or_else(|| {
                FontMgr::default()
                    .match_family_style_character("", FontStyle::normal(), &[], ch as i32)
                    .filter(|tf| tf.unichar_to_glyph(ch as i32) != 0)
            });
        cache.borrow_mut().insert(code, resolved.clone());
        resolved
    })
}

fn text_fits_primary_font(font: &Font, text: &str) -> bool {
    text.chars()
        .all(|ch| ch >= ' ' && ch != '\u{7f}' && font.unichar_to_glyph(ch as i32) != 0)
}

fn split_text_into_font_runs(primary: &Font, text: &str) -> Vec<(Font, String)> {
    let size = primary.size();
    let mut runs: Vec<(Option<skia_safe::typeface::TypefaceId>, Font, String)> = Vec::new();
    for raw_ch in text.chars() {
        if is_skipped_canvas_char(raw_ch) {
            continue;
        }
        let ch = if raw_ch == '\t' { ' ' } else { raw_ch };
        let (run_id, run_font) = if primary.unichar_to_glyph(ch as i32) != 0 {
            (None, None)
        } else if let Some(fallback_tf) = lookup_fallback_typeface(ch) {
            let tf_id = fallback_tf.unique_id();
            (Some(tf_id), Some(configure_font(Font::new(fallback_tf, size))))
        } else {
            continue;
        };
        if let Some(last) = runs.last_mut() {
            if last.0 == run_id {
                last.2.push(ch);
                continue;
            }
        }
        let font = run_font.unwrap_or_else(|| primary.clone());
        let mut segment = String::new();
        segment.push(ch);
        runs.push((run_id, font, segment));
    }
    runs.into_iter().map(|(_, font, seg)| (font, seg)).collect()
}

fn measure_font_text(primary: &Font, text: &str, sk_paint: Option<&Paint>) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    if text_fits_primary_font(primary, text) {
        return primary.measure_str(text, sk_paint).0;
    }
    let runs = split_text_into_font_runs(primary, text);
    runs.iter()
        .map(|(font, seg)| font.measure_str(seg, sk_paint).0)
        .sum()
}

impl dyn FrameworkVm + '_ {
    fn canvas_raster_target(&self, canvas: &DexValue) -> Option<RasterTarget> {
        if let Some(bitmap) = self.read_stored_instance_field(canvas, &canvas_bitmap_field()) {
            let w = self.bitmap_int_value(&bitmap, "width");
            let h = self.bitmap_int_value(&bitmap, "height");
            if w > 0 && h > 0 {
                return Some(RasterTarget::Bitmap {
                    key: map_identity_key(&bitmap),
                    width: w,
                    height: h,
                });
            }
        }
        let canvas_key = map_identity_key(canvas);
        let holder_key = self
            .framework()
            .graphics
            .borrow()
            .surface_canvas_holders
            .get(&canvas_key)
            .cloned()?;
        let (w, h) = self.canvas_clip_size(canvas);
        if w > 0 && h > 0 {
            Some(RasterTarget::SurfaceHolder {
                key: holder_key,
                width: w,
                height: h,
            })
        } else {
            None
        }
    }

    pub(crate) fn canvas_is_raster_backed(&self, canvas: &DexValue) -> bool {
        self.canvas_raster_target(canvas).is_some()
    }

    fn ensure_bitmap_surface_initialized(&self, key: &str, width: i32, height: i32) {
        let already_exists = self
            .framework()
            .graphics
            .borrow()
            .bitmap_raster_surfaces
            .contains_key(key);
        if already_exists {
            return;
        }
        let initial_image = {
            let graphics = self.framework().graphics.borrow();
            if let Some(img) = graphics.bitmap_raster_images.get(key) {
                Some(img.clone())
            } else if let Some(encoded) = graphics.bitmap_encoded_images.get(key) {
                Image::from_encoded(Data::new_copy(encoded.as_slice()))
            } else if let Some(px) = graphics.bitmap_pixels.get(key) {
                image_from_argb_pixels(px.width, px.height, &px.argb)
            } else {
                None
            }
        };
        let Some(mut surface) = surfaces::raster_n32_premul((width, height)) else {
            return;
        };
        if let Some(img) = initial_image {
            let dst = Rect::from_wh(width as f32, height as f32);
            surface.canvas().draw_image_rect(img, None, dst, &Paint::default());
        }
        let mut graphics = self.framework().graphics.borrow_mut();
        graphics.bitmap_raster_images.remove(key);
        graphics.bitmap_pixels.remove(key);
        graphics.bitmap_raster_surfaces.insert(key.to_owned(), surface);
    }

    fn with_raster_canvas<R>(
        &self,
        canvas: &DexValue,
        f: impl FnOnce(&skia_safe::Canvas) -> R,
    ) -> Option<R> {
        match self.canvas_raster_target(canvas)? {
            RasterTarget::Bitmap { key, width, height } => {
                self.ensure_bitmap_surface_initialized(&key, width, height);
                let mut graphics = self.framework().graphics.borrow_mut();
                let surface = graphics.bitmap_raster_surfaces.get_mut(&key)?;
                Some(f(surface.canvas()))
            }
            RasterTarget::SurfaceHolder { key, width, height } => {
                let mut graphics = self.framework().graphics.borrow_mut();
                let needs_create = match graphics.surface_holder_surfaces.get(&key) {
                    Some(s) => s.width() != width || s.height() != height,
                    None => true,
                };
                if needs_create {
                    let surface = surfaces::raster_n32_premul((width, height))?;
                    graphics.surface_holder_surfaces.insert(key.clone(), surface);
                }
                let surface = graphics.surface_holder_surfaces.get_mut(&key)?;
                Some(f(surface.canvas()))
            }
        }
    }

    // cite: frameworks-base SurfaceView.java#lockCanvas
    pub(crate) fn raster_surface_holder_lock(
        &self,
        holder_key: &str,
        canvas_key: &str,
        width: i32,
        height: i32,
        dirty: Option<[f32; 4]>,
    ) {
        let mut graphics = self.framework().graphics.borrow_mut();
        graphics
            .surface_canvas_holders
            .insert(canvas_key.to_owned(), holder_key.to_owned());
        let needs_create = match graphics.surface_holder_surfaces.get(holder_key) {
            Some(s) => s.width() != width || s.height() != height,
            None => true,
        };
        if needs_create {
            if let Some(surface) = surfaces::raster_n32_premul((width, height)) {
                graphics
                    .surface_holder_surfaces
                    .insert(holder_key.to_owned(), surface);
            }
        }
        if let Some(surface) = graphics.surface_holder_surfaces.get_mut(holder_key) {
            let c = surface.canvas();
            c.restore_to_count(1);
            c.reset_matrix();
            c.save();
            if let Some([l, t, r, b]) = dirty {
                if r > l && b > t {
                    c.clip_rect(Rect::new(l, t, r, b), ClipOp::Intersect, Some(false));
                }
            }
        }
    }

    // cite: frameworks-base SurfaceView.java#unlockCanvasAndPost
    pub(crate) fn raster_surface_holder_unlock_and_post(
        &self,
        holder_key: &str,
        canvas_key: &str,
    ) -> Option<SurfacePostedFrame> {
        let mut graphics = self.framework().graphics.borrow_mut();
        graphics.surface_canvas_holders.remove(canvas_key);
        let surface = graphics.surface_holder_surfaces.get_mut(holder_key)?;
        surface.canvas().restore_to_count(1);
        let width = surface.width().max(0) as u32;
        let height = surface.height().max(0) as u32;
        if width == 0 || height == 0 {
            return None;
        }
        let row_bytes = (width as usize) * 4;
        let mut rgba = vec![0u8; row_bytes * (height as usize)];
        let info = ImageInfo::new(
            (width as i32, height as i32),
            ColorType::RGBA8888,
            AlphaType::Unpremul,
            None,
        );
        if !surface.read_pixels(&info, &mut rgba, row_bytes, (0, 0)) {
            return None;
        }
        let frame = SurfacePostedFrame {
            width,
            height,
            rgba: Arc::from(rgba.into_boxed_slice()),
        };
        graphics
            .surface_holder_posted_frames
            .insert(holder_key.to_owned(), frame.clone());
        Some(frame)
    }

    // cite: frameworks-base Bitmap.java#Bitmap
    pub(crate) fn resolve_bitmap_skia_image(&self, bitmap: &DexValue) -> Option<Image> {
        let key = map_identity_key(bitmap);
        {
            let mut graphics = self.framework().graphics.borrow_mut();
            if let Some(surface) = graphics.bitmap_raster_surfaces.get_mut(&key) {
                return Some(surface.image_snapshot());
            }
            if let Some(img) = graphics.bitmap_raster_images.get(&key) {
                return Some(img.clone());
            }
            if let Some(encoded) = graphics.bitmap_encoded_images.get(&key).cloned() {
                if let Some(img) = Image::from_encoded(Data::new_copy(encoded.as_slice())) {
                    graphics.bitmap_raster_images.insert(key, img.clone());
                    return Some(img);
                }
            }
            if let Some(px) = graphics.bitmap_pixels.get(&key) {
                if let Some(img) = image_from_argb_pixels(px.width, px.height, &px.argb) {
                    graphics.bitmap_raster_images.insert(key, img.clone());
                    return Some(img);
                }
            }
        }
        None
    }

    // cite: frameworks-base Bitmap.java#eraseColor
    pub(crate) fn raster_bitmap_erase_color(&self, bitmap: &DexValue, argb: u32) {
        let key = map_identity_key(bitmap);
        let w = self.bitmap_int_value(bitmap, "width");
        let h = self.bitmap_int_value(bitmap, "height");
        if w <= 0 || h <= 0 {
            return;
        }
        let mut graphics = self.framework().graphics.borrow_mut();
        graphics.bitmap_raster_images.remove(&key);
        graphics.bitmap_encoded_images.remove(&key);
        if let Some(surface) = graphics.bitmap_raster_surfaces.get_mut(&key) {
            surface.canvas().clear(argb_to_skia_color(argb));
        } else if let Some(mut surface) = surfaces::raster_n32_premul((w, h)) {
            surface.canvas().clear(argb_to_skia_color(argb));
            graphics.bitmap_raster_surfaces.insert(key, surface);
        }
    }

    // cite: frameworks-base Bitmap.java#getPixel
    pub(crate) fn raster_bitmap_get_pixel(&self, bitmap: &DexValue, x: i32, y: i32) -> Option<i32> {
        let img = self.resolve_bitmap_skia_image(bitmap)?;
        if x < 0 || y < 0 || x >= img.width() || y >= img.height() {
            return None;
        }
        let info = ImageInfo::new((1, 1), ColorType::RGBA8888, AlphaType::Unpremul, None);
        let mut px = [0u8; 4];
        if !img.read_pixels(
            &info,
            &mut px,
            4,
            (x, y),
            skia_safe::image::CachingHint::Disallow,
        ) {
            return None;
        }
        let argb = ((px[3] as u32) << 24)
            | ((px[0] as u32) << 16)
            | ((px[1] as u32) << 8)
            | (px[2] as u32);
        Some(argb as i32)
    }

    // cite: frameworks-base Typeface.java#createFromAsset, defaultFromStyle
    pub(crate) fn resolve_paint_typeface(&self, paint: &DexValue) -> Option<Typeface> {
        let tf_val = self.read_stored_instance_field(paint, &paint_typeface_field());
        if let Some(tf) = tf_val {
            if !matches!(tf, DexValue::Null | DexValue::Int(0)) {
                let key = map_identity_key(&tf);
                if let Some(loaded) = self.framework().graphics.borrow().typeface_assets.get(&key) {
                    return Some(loaded.clone());
                }
                if let DexValue::Reference(r) = &tf {
                    if r.contains("style/1") || r.contains("style/3") || r.contains("weight/700") {
                        return default_bold_typeface();
                    }
                }
            }
        }
        default_regular_typeface()
    }

    pub(crate) fn build_paint_font(&self, paint: &DexValue) -> Font {
        let size = match self.read_stored_instance_field(paint, &paint_text_size_field()) {
            Some(DexValue::Float(s)) if s > 0.0 => s,
            _ => 12.0,
        };
        let font = self
            .resolve_paint_typeface(paint)
            .map(|tf| Font::new(tf, size))
            .unwrap_or_else(|| Font::default().with_size(size).unwrap_or_default());
        configure_font(font)
    }

    // cite: frameworks-base Paint.java#measureText
    pub(crate) fn measure_paint_text(&self, paint: &DexValue, text: &str) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let font = self.build_paint_font(paint);
        let sk_paint = self.build_skia_paint(paint, false);
        measure_font_text(&font, text, Some(&sk_paint))
    }

    fn read_paint_color_u32(&self, paint: &DexValue) -> u32 {
        let color = match self.read_stored_instance_field(paint, &paint_color_field()) {
            Some(DexValue::Int(v)) => v as u32,
            _ => 0xff00_0000,
        };
        let alpha = match self.read_stored_instance_field(paint, &paint_alpha_field()) {
            Some(DexValue::Int(v)) => v.clamp(0, 255) as u32,
            _ => (color >> 24) & 0xff,
        };
        (color & 0x00ff_ffff) | (alpha << 24)
    }

    fn build_skia_paint(&self, paint: &DexValue, for_bitmap: bool) -> Paint {
        if matches!(paint, DexValue::Null | DexValue::Int(0)) {
            let mut p = Paint::default();
            p.set_anti_alias(true);
            return p;
        }
        let mut sk = Paint::default();
        sk.set_anti_alias(true);
        let argb = self.read_paint_color_u32(paint);
        if for_bitmap {
            sk.set_alpha(((argb >> 24) & 0xff) as u8);
        } else {
            sk.set_color(argb_to_skia_color(argb));
        }

        if let Some(DexValue::Reference(style)) =
            self.read_stored_instance_field(paint, &paint_style_field())
        {
            match style.rsplit('.').next().unwrap_or("") {
                "STROKE" => sk.set_style(paint::Style::Stroke),
                "FILL_AND_STROKE" => sk.set_style(paint::Style::StrokeAndFill),
                _ => sk.set_style(paint::Style::Fill),
            };
        }

        if let Some(DexValue::Float(width)) =
            self.read_stored_instance_field(paint, &paint_stroke_width_field())
        {
            sk.set_stroke_width(width.max(0.0));
        }

        if let Some(DexValue::Reference(cap)) =
            self.read_stored_instance_field(paint, &paint_stroke_cap_field())
        {
            match cap.rsplit('.').next().unwrap_or("") {
                "ROUND" => sk.set_stroke_cap(paint::Cap::Round),
                "SQUARE" => sk.set_stroke_cap(paint::Cap::Square),
                _ => sk.set_stroke_cap(paint::Cap::Butt),
            };
        }

        if let Some(DexValue::Reference(join)) =
            self.read_stored_instance_field(paint, &paint_stroke_join_field())
        {
            match join.rsplit('.').next().unwrap_or("") {
                "ROUND" => sk.set_stroke_join(paint::Join::Round),
                "BEVEL" => sk.set_stroke_join(paint::Join::Bevel),
                _ => sk.set_stroke_join(paint::Join::Miter),
            };
        }

        if let Some(DexValue::Reference(bm)) =
            self.read_stored_instance_field(paint, &paint_blend_mode_field())
        {
            sk.set_blend_mode(blend_mode_from_name(&bm));
        } else if let Some(xfer) = self.read_stored_instance_field(
            paint,
            &DexFieldId {
                class_descriptor: "Landroid/graphics/Paint;".to_owned(),
                type_descriptor: "Landroid/graphics/Xfermode;".to_owned(),
                name: "xfermode".to_owned(),
            },
        ) {
            if let Some(DexValue::Reference(mode)) = self.read_stored_instance_field(
                &xfer,
                &DexFieldId {
                    class_descriptor: "Landroid/graphics/PorterDuffXfermode;".to_owned(),
                    type_descriptor: "Landroid/graphics/PorterDuff$Mode;".to_owned(),
                    name: "mode".to_owned(),
                },
            ) {
                sk.set_blend_mode(blend_mode_from_name(&mode));
            }
        }

        if let Some(filter) = self.read_stored_instance_field(paint, &paint_color_filter_field()) {
            if !matches!(filter, DexValue::Null | DexValue::Int(0)) {
                let color = match self
                    .read_stored_instance_field(&filter, &blend_mode_color_filter_color_field())
                {
                    Some(DexValue::Int(c)) => Some(c as u32),
                    _ => None,
                };
                let mode = self
                    .read_stored_instance_field(&filter, &blend_mode_color_filter_mode_field())
                    .and_then(|v| match v {
                        DexValue::Reference(r) => Some(blend_mode_from_name(&r)),
                        _ => None,
                    });
                if let (Some(c), Some(m)) = (color, mode) {
                    sk.set_color_filter(skia_safe::color_filters::blend(argb_to_skia_color(c), m));
                }
            }
        }

        sk
    }

    fn read_matrix_values(&self, matrix: &DexValue) -> [f32; 9] {
        if matches!(matrix, DexValue::Null | DexValue::Int(0)) {
            return AndroidMatrixState::identity().values;
        }
        self.framework()
            .graphics
            .borrow()
            .matrix_values
            .get_value(matrix)
            .cloned()
            .unwrap_or_else(AndroidMatrixState::identity)
            .values
    }

    fn read_rect_bounds(&self, rect: &DexValue) -> Option<[f32; 4]> {
        let read_edge = |name: &str| -> Option<f32> {
            if let Some(DexValue::Int(v)) =
                self.read_stored_instance_field(rect, &rect_int_field(name))
            {
                return Some(v as f32);
            }
            if let Some(DexValue::Float(v)) =
                self.read_stored_instance_field(rect, &rectf_float_field(name))
            {
                return Some(v);
            }
            None
        };
        Some([
            read_edge("left")?,
            read_edge("top")?,
            read_edge("right")?,
            read_edge("bottom")?,
        ])
    }

    pub(crate) fn raster_canvas_save(&self, canvas: &DexValue) -> Option<i32> {
        self.with_raster_canvas(canvas, |c| c.save() as i32)
    }

    pub(crate) fn raster_canvas_save_layer(
        &self,
        canvas: &DexValue,
        bounds: Rect,
        paint: &DexValue,
    ) -> Option<i32> {
        let sk_paint = self.build_skia_paint(paint, true);
        self.with_raster_canvas(canvas, |c| {
            c.save_layer(
                &canvas::SaveLayerRec::default()
                    .bounds(&bounds)
                    .paint(&sk_paint),
            ) as i32
        })
    }

    pub(crate) fn raster_canvas_restore(&self, canvas: &DexValue) -> Option<()> {
        self.with_raster_canvas(canvas, |c| {
            if c.save_count() > 1 {
                c.restore();
            }
        })
    }

    pub(crate) fn raster_canvas_get_save_count(&self, canvas: &DexValue) -> Option<i32> {
        self.with_raster_canvas(canvas, |c| c.save_count() as i32)
    }

    pub(crate) fn raster_canvas_restore_to_count(&self, canvas: &DexValue, target: i32) -> Option<()> {
        let count = target.max(1) as usize;
        self.with_raster_canvas(canvas, |c| {
            c.restore_to_count(count);
        })
    }

    pub(crate) fn raster_canvas_translate(&self, canvas: &DexValue, dx: f32, dy: f32) -> Option<()> {
        self.with_raster_canvas(canvas, |c| {
            c.translate((dx, dy));
        })
    }

    pub(crate) fn raster_canvas_scale(&self, canvas: &DexValue, sx: f32, sy: f32) -> Option<()> {
        self.with_raster_canvas(canvas, |c| {
            c.scale((sx, sy));
        })
    }

    pub(crate) fn raster_canvas_rotate(&self, canvas: &DexValue, degrees: f32) -> Option<()> {
        self.with_raster_canvas(canvas, |c| {
            c.rotate(degrees, None);
        })
    }

    pub(crate) fn raster_canvas_rotate_pivot(
        &self,
        canvas: &DexValue,
        degrees: f32,
        px: f32,
        py: f32,
    ) -> Option<()> {
        self.with_raster_canvas(canvas, |c| {
            c.rotate(degrees, Some(Point::new(px, py)));
        })
    }

    pub(crate) fn raster_canvas_concat_matrix(
        &self,
        canvas: &DexValue,
        matrix: &DexValue,
    ) -> Option<()> {
        let vals = self.read_matrix_values(matrix);
        let sk_m = skia_matrix_from_values(&vals);
        self.with_raster_canvas(canvas, |c| {
            c.concat(&sk_m);
        })
    }

    // cite: frameworks-base Canvas.java#setMatrix
    pub(crate) fn raster_canvas_set_matrix(
        &self,
        canvas: &DexValue,
        matrix: &DexValue,
    ) -> Option<()> {
        let vals = self.read_matrix_values(matrix);
        let sk_m = skia_matrix_from_values(&vals);
        let m44 = M44::from(&sk_m);
        self.with_raster_canvas(canvas, |c| {
            c.set_matrix(&m44);
        })
    }

    // cite: frameworks-base Canvas.java#getMatrix
    pub(crate) fn raster_canvas_get_matrix(
        &self,
        canvas: &DexValue,
        out_matrix: &DexValue,
    ) -> Option<()> {
        let vals = self.with_raster_canvas(canvas, |c| {
            let m = c.local_to_device_as_3x3();
            values_from_skia_matrix(&m)
        })?;
        let key = map_identity_key(out_matrix);
        self.framework()
            .graphics
            .borrow_mut()
            .matrix_values
            .insert(key, AndroidMatrixState { values: vals });
        Some(())
    }

    pub(crate) fn raster_canvas_clip_rect(
        &self,
        canvas: &DexValue,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        op: &DexValue,
    ) -> Option<i32> {
        let clip_op = clip_op_from_value(op);
        let rect = Rect::new(left, top, right, bottom);
        self.with_raster_canvas(canvas, |c| {
            c.clip_rect(rect, clip_op, Some(false));
            i32::from(!c.is_clip_empty())
        })
    }

    pub(crate) fn raster_canvas_clip_path(
        &self,
        canvas: &DexValue,
        path_ops: &[PathOp],
        op: &DexValue,
    ) -> Option<i32> {
        let clip_op = clip_op_from_value(op);
        let sk_path = build_skia_path(path_ops);
        self.with_raster_canvas(canvas, |c| {
            c.clip_path(&sk_path, clip_op, Some(true));
            i32::from(!c.is_clip_empty())
        })
    }

    pub(crate) fn raster_canvas_draw_color(&self, canvas: &DexValue, argb: u32) -> Option<()> {
        let color = argb_to_skia_color(argb);
        self.with_raster_canvas(canvas, |c| {
            c.draw_color(color, BlendMode::SrcOver);
        })
    }

    pub(crate) fn raster_canvas_draw_rect(
        &self,
        canvas: &DexValue,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        paint: &DexValue,
    ) -> Option<()> {
        let sk_paint = self.build_skia_paint(paint, false);
        let rect = Rect::new(left, top, right, bottom);
        self.with_raster_canvas(canvas, |c| {
            c.draw_rect(rect, &sk_paint);
        })
    }

    pub(crate) fn raster_canvas_draw_round_rect(
        &self,
        canvas: &DexValue,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        rx: f32,
        ry: f32,
        paint: &DexValue,
    ) -> Option<()> {
        let sk_paint = self.build_skia_paint(paint, false);
        let rect = Rect::new(left, top, right, bottom);
        self.with_raster_canvas(canvas, |c| {
            c.draw_round_rect(rect, rx, ry, &sk_paint);
        })
    }

    pub(crate) fn raster_canvas_draw_circle(
        &self,
        canvas: &DexValue,
        cx: f32,
        cy: f32,
        radius: f32,
        paint: &DexValue,
    ) -> Option<()> {
        let sk_paint = self.build_skia_paint(paint, false);
        self.with_raster_canvas(canvas, |c| {
            c.draw_circle(Point::new(cx, cy), radius, &sk_paint);
        })
    }

    pub(crate) fn raster_canvas_draw_line(
        &self,
        canvas: &DexValue,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        paint: &DexValue,
    ) -> Option<()> {
        let sk_paint = self.build_skia_paint(paint, false);
        self.with_raster_canvas(canvas, |c| {
            c.draw_line(Point::new(x1, y1), Point::new(x2, y2), &sk_paint);
        })
    }

    pub(crate) fn raster_canvas_draw_path(
        &self,
        canvas: &DexValue,
        path_ops: &[PathOp],
        paint: &DexValue,
    ) -> Option<()> {
        let sk_path = build_skia_path(path_ops);
        let sk_paint = self.build_skia_paint(paint, false);
        self.with_raster_canvas(canvas, |c| {
            c.draw_path(&sk_path, &sk_paint);
        })
    }

    // cite: frameworks-base BaseCanvas.java#drawText
    // cite: frameworks-base Paint.java#Align
    pub(crate) fn raster_canvas_draw_text(
        &self,
        canvas: &DexValue,
        text: &str,
        x: f32,
        y: f32,
        paint: &DexValue,
    ) -> Option<()> {
        if text.is_empty() {
            return Some(());
        }
        let sk_paint = self.build_skia_paint(paint, false);
        let font = self.build_paint_font(paint);
        let fast = text_fits_primary_font(&font, text);
        let runs = if fast {
            Vec::new()
        } else {
            split_text_into_font_runs(&font, text)
        };
        let total_width = if fast {
            font.measure_str(text, Some(&sk_paint)).0
        } else {
            runs.iter()
                .map(|(f, s)| f.measure_str(s, Some(&sk_paint)).0)
                .sum()
        };
        let align_offset = match self.read_stored_instance_field(paint, &paint_text_align_field()) {
            Some(DexValue::Reference(r)) if r.ends_with(".CENTER") => -total_width * 0.5,
            Some(DexValue::Reference(r)) if r.ends_with(".RIGHT") => -total_width,
            _ => 0.0,
        };
        let mut draw_x = x + align_offset;
        self.with_raster_canvas(canvas, |c| {
            if fast {
                c.draw_str(text, Point::new(draw_x, y), &font, &sk_paint);
            } else {
                for (run_font, seg) in &runs {
                    c.draw_str(seg, Point::new(draw_x, y), run_font, &sk_paint);
                    draw_x += run_font.measure_str(seg, Some(&sk_paint)).0;
                }
            }
        })
    }

    // cite: frameworks-base BaseCanvas.java#drawBitmap
    pub(crate) fn raster_canvas_draw_bitmap_rect(
        &self,
        canvas: &DexValue,
        bitmap: &DexValue,
        source: &DexValue,
        destination: &DexValue,
        paint: &DexValue,
    ) -> Option<()> {
        let image = self.resolve_bitmap_skia_image(bitmap);
        let dst = self.read_rect_bounds(destination)?;
        let src = if matches!(source, DexValue::Null | DexValue::Int(0)) {
            None
        } else {
            self.read_rect_bounds(source)
                .map(|[l, t, r, b]| Rect::new(l, t, r, b))
        };
        let sk_paint = self.build_skia_paint(paint, true);
        let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::None);
        let dst_rect = Rect::new(dst[0], dst[1], dst[2], dst[3]);
        self.with_raster_canvas(canvas, |c| {
            if let Some(img) = image {
                if let Some(s) = src {
                    c.draw_image_rect_with_sampling_options(
                        img,
                        Some((&s, canvas::SrcRectConstraint::Strict)),
                        dst_rect,
                        sampling,
                        &sk_paint,
                    );
                } else {
                    c.draw_image_rect_with_sampling_options(
                        img,
                        None,
                        dst_rect,
                        sampling,
                        &sk_paint,
                    );
                }
            }
        })
    }

    // cite: frameworks-base BaseCanvas.java#drawBitmap
    pub(crate) fn raster_canvas_draw_bitmap_at(
        &self,
        canvas: &DexValue,
        bitmap: &DexValue,
        left: f32,
        top: f32,
        paint: &DexValue,
    ) -> Option<()> {
        let image = self.resolve_bitmap_skia_image(bitmap);
        let w = self.bitmap_int_value(bitmap, "width") as f32;
        let h = self.bitmap_int_value(bitmap, "height") as f32;
        let sk_paint = self.build_skia_paint(paint, true);
        let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::None);
        let dst_rect = Rect::from_xywh(left, top, w, h);
        self.with_raster_canvas(canvas, |c| {
            if let Some(img) = image {
                if w > 0.0 && h > 0.0 {
                    c.draw_image_rect_with_sampling_options(
                        img,
                        None,
                        dst_rect,
                        sampling,
                        &sk_paint,
                    );
                } else {
                    c.draw_image_with_sampling_options(img, (left, top), sampling, Some(&sk_paint));
                }
            }
        })
    }

    // cite: frameworks-base BaseCanvas.java#drawBitmap
    pub(crate) fn raster_canvas_draw_bitmap_matrix(
        &self,
        canvas: &DexValue,
        bitmap: &DexValue,
        matrix: &DexValue,
        paint: &DexValue,
    ) -> Option<()> {
        let image = self.resolve_bitmap_skia_image(bitmap);
        let w = self.bitmap_int_value(bitmap, "width") as f32;
        let h = self.bitmap_int_value(bitmap, "height") as f32;
        let vals = self.read_matrix_values(matrix);
        let sk_m = skia_matrix_from_values(&vals);
        let sk_paint = self.build_skia_paint(paint, true);
        let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::None);
        let dst_rect = Rect::from_xywh(0.0, 0.0, w, h);
        self.with_raster_canvas(canvas, |c| {
            if let Some(img) = image {
                let sc = c.save();
                c.concat(&sk_m);
                if w > 0.0 && h > 0.0 {
                    c.draw_image_rect_with_sampling_options(
                        img,
                        None,
                        dst_rect,
                        sampling,
                        &sk_paint,
                    );
                } else {
                    c.draw_image_with_sampling_options(img, (0.0, 0.0), sampling, Some(&sk_paint));
                }
                c.restore_to_count(sc);
            }
        })
    }
}

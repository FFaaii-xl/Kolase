use collage_core::{
    compute_stage_regions, BgKind, CellShape, CollageProject, ComputedLayout, PatternKind, Rect,
    SplitDir, StickerKind, StickerOverlay, TextOverlay, TitlePlacement,
};
use std::collections::HashMap;
use std::f64::consts::PI;
use wasm_bindgen::JsValue;
use web_sys::{CanvasRenderingContext2d, HtmlImageElement};

pub struct RenderOptions<'a> {
    pub interactive: bool,
    pub selected_cell_id: Option<&'a str>,
    pub selected_text_id: Option<&'a str>,
    pub selected_sticker_id: Option<&'a str>,
    pub hovered_divider: Option<(&'a str, usize)>,
    pub scale: f64,
}

pub fn render_collage(
    ctx: &CanvasRenderingContext2d,
    project: &CollageProject,
    photos: &HashMap<String, HtmlImageElement>,
    opts: &RenderOptions<'_>,
) -> ComputedLayout {
    let w = project.canvas_w as f64;
    let h = project.canvas_h as f64;

    ctx.save();
    let _ = ctx.scale(opts.scale, opts.scale);
    ctx.clear_rect(0.0, 0.0, w, h);

    // 1. Background
    draw_background(ctx, project, photos, w, h);

    // 2. Stage regions (grid + optional title banner)
    let (grid_rect, title_rect) =
        compute_stage_regions(w, h, project.margin, &project.title);

    // 3. Layout cells & dividers
    let computed = project.layout.compute_layout(grid_rect, project.gap);

    for cell_layout in &computed.cells {
        draw_cell(
            ctx,
            project,
            cell_layout.rect,
            &cell_layout.cell,
            photos,
            opts.interactive && opts.selected_cell_id == Some(cell_layout.id.as_str()),
        );
    }

    // 4. Optional rendered Title Banner (Header / Footer / Floating Badge)
    if let Some(t_rect) = title_rect {
        draw_title_banner(ctx, project, t_rect);
    }

    // 5. Text Overlays
    for txt in &project.texts {
        let is_sel = opts.interactive && opts.selected_text_id == Some(txt.id.as_str());
        draw_text_overlay(ctx, txt, w, h, is_sel);
    }

    // 6. Sticker Overlays
    for stk in &project.stickers {
        let is_sel = opts.interactive && opts.selected_sticker_id == Some(stk.id.as_str());
        draw_sticker_overlay(ctx, stk, photos, w, h, is_sel);
    }

    // 7. Interactive Divider Handles
    if opts.interactive {
        for div in &computed.dividers {
            let is_hover = opts
                .hovered_divider
                .map(|(sid, idx)| sid == div.split_id && idx == div.index)
                .unwrap_or(false);
            draw_divider_handle(ctx, div.rect, div.dir, is_hover);
        }
    }

    ctx.restore();
    computed
}

fn draw_background(
    ctx: &CanvasRenderingContext2d,
    project: &CollageProject,
    photos: &HashMap<String, HtmlImageElement>,
    w: f64,
    h: f64,
) {
    let bg = &project.background;
    match bg.kind {
        BgKind::Solid => {
            ctx.set_fill_style_str(&bg.color1);
            ctx.fill_rect(0.0, 0.0, w, h);
        }
        BgKind::Gradient => {
            let rad = bg.angle_deg.to_radians();
            let cx = w * 0.5;
            let cy = h * 0.5;
            let r = (w * w + h * h).sqrt() * 0.5;
            let dx = rad.cos() * r;
            let dy = rad.sin() * r;
            let grad = ctx.create_linear_gradient(cx - dx, cy - dy, cx + dx, cy + dy);
            let _ = grad.add_color_stop(0.0, &bg.color1);
            let _ = grad.add_color_stop(1.0, &bg.color2);
            ctx.set_fill_style_canvas_gradient(&grad);
            ctx.fill_rect(0.0, 0.0, w, h);
        }
        BgKind::Pattern => {
            ctx.set_fill_style_str(&bg.color1);
            ctx.fill_rect(0.0, 0.0, w, h);
            ctx.save();
            ctx.set_fill_style_str(&bg.color2);
            ctx.set_stroke_style_str(&bg.color2);
            let step = 36.0;
            match bg.pattern {
                PatternKind::Dots => {
                    let mut y = step * 0.5;
                    while y < h {
                        let mut x = step * 0.5;
                        while x < w {
                            ctx.begin_path();
                            let _ = ctx.arc(x, y, 3.2, 0.0, PI * 2.0);
                            ctx.fill();
                            x += step;
                        }
                        y += step;
                    }
                }
                PatternKind::Grid => {
                    ctx.set_line_width(1.5);
                    ctx.begin_path();
                    let mut x = 0.0;
                    while x <= w {
                        ctx.move_to(x, 0.0);
                        ctx.line_to(x, h);
                        x += step;
                    }
                    let mut y = 0.0;
                    while y <= h {
                        ctx.move_to(0.0, y);
                        ctx.line_to(w, y);
                        y += step;
                    }
                    ctx.stroke();
                }
                PatternKind::Diagonal => {
                    ctx.set_line_width(2.0);
                    ctx.begin_path();
                    let mut x = -h;
                    while x < w + h {
                        ctx.move_to(x, 0.0);
                        ctx.line_to(x + h, h);
                        x += step;
                    }
                    ctx.stroke();
                }
                PatternKind::Checker => {
                    let mut row = 0;
                    let mut y = 0.0;
                    while y < h {
                        let mut col = 0;
                        let mut x = 0.0;
                        while x < w {
                            if (row + col) % 2 == 0 {
                                ctx.fill_rect(x, y, step, step);
                            }
                            x += step;
                            col += 1;
                        }
                        y += step;
                        row += 1;
                    }
                }
            }
            ctx.restore();
        }
        BgKind::BlurredPhoto => {
            ctx.set_fill_style_str(&bg.color1);
            ctx.fill_rect(0.0, 0.0, w, h);
            let photo = bg
                .blur_photo_id
                .as_ref()
                .and_then(|id| photos.get(id))
                .or_else(|| photos.values().next());
            if let Some(img) = photo {
                let iw = img.natural_width() as f64;
                let ih = img.natural_height() as f64;
                if iw > 0.0 && ih > 0.0 {
                    ctx.save();
                    ctx.set_filter(&format!("blur({:.0}px)", bg.blur_px));
                    let scale = (w / iw).max(h / ih) * 1.15;
                    let dw = iw * scale;
                    let dh = ih * scale;
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        img,
                        (w - dw) * 0.5,
                        (h - dh) * 0.5,
                        dw,
                        dh,
                    );
                    ctx.restore();
                }
            }
            if bg.dim_opacity > 0.0 {
                ctx.save();
                ctx.set_global_alpha(bg.dim_opacity.clamp(0.0, 0.9));
                ctx.set_fill_style_str("#000000");
                ctx.fill_rect(0.0, 0.0, w, h);
                ctx.restore();
            }
        }
    }
}

fn draw_cell(
    ctx: &CanvasRenderingContext2d,
    project: &CollageProject,
    rect: Rect,
    cell: &collage_core::CellData,
    photos: &HashMap<String, HtmlImageElement>,
    is_selected: bool,
) {
    if rect.w <= 1.0 || rect.h <= 1.0 {
        return;
    }

    let shape = cell.shape.resolve(project.global_shape);
    let radius = project.corner_radius.min(rect.w * 0.5).min(rect.h * 0.5);

    // Optional drop shadow
    if project.shadow_blur > 0.0 {
        ctx.save();
        ctx.set_shadow_color("rgba(0, 0, 0, 0.28)");
        ctx.set_shadow_blur(project.shadow_blur);
        ctx.set_shadow_offset_y(project.shadow_blur * 0.25);
        trace_shape_path(ctx, rect, shape, radius);
        ctx.set_fill_style_str("#1E222A");
        ctx.fill();
        ctx.restore();
    }

    // Polaroid outer frame
    let photo_rect = if shape == CellShape::Polaroid {
        ctx.save();
        trace_round_rect(ctx, rect, radius.min(12.0));
        ctx.set_fill_style_str("#FAFAFA");
        ctx.fill();
        ctx.restore();
        let pad = (rect.w.min(rect.h) * 0.06).max(6.0);
        let bottom_pad = (rect.h * 0.18).max(pad * 2.2);
        Rect {
            x: rect.x + pad,
            y: rect.y + pad,
            w: (rect.w - pad * 2.0).max(4.0),
            h: (rect.h - pad - bottom_pad).max(4.0),
        }
    } else {
        rect
    };

    ctx.save();
    if shape == CellShape::Polaroid {
        trace_round_rect(ctx, photo_rect, 4.0);
    } else {
        trace_shape_path(ctx, photo_rect, shape, radius);
    }
    ctx.clip();

    if let Some(img) = cell.photo_id.as_ref().and_then(|id| photos.get(id)) {
        let iw = img.natural_width() as f64;
        let ih = img.natural_height() as f64;
        if iw > 0.0 && ih > 0.0 {
            ctx.save();
            ctx.set_filter(&cell.css_filter_string());

            let cx = photo_rect.x + photo_rect.w * 0.5 + cell.pan_x * photo_rect.w;
            let cy = photo_rect.y + photo_rect.h * 0.5 + cell.pan_y * photo_rect.h;
            let _ = ctx.translate(cx, cy);
            if cell.rotation.abs() > 0.01 {
                let _ = ctx.rotate(cell.rotation.to_radians());
            }
            let sx = if cell.flip_x { -1.0 } else { 1.0 };
            let sy = if cell.flip_y { -1.0 } else { 1.0 };
            if cell.flip_x || cell.flip_y {
                let _ = ctx.scale(sx, sy);
            }

            let base_scale = (photo_rect.w / iw).max(photo_rect.h / ih);
            let draw_w = iw * base_scale * cell.zoom;
            let draw_h = ih * base_scale * cell.zoom;
            let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                img,
                -draw_w * 0.5,
                -draw_h * 0.5,
                draw_w,
                draw_h,
            );
            ctx.restore();
        }
    } else {
        // Empty cell placeholder
        ctx.set_fill_style_str("#232730");
        ctx.fill_rect(photo_rect.x, photo_rect.y, photo_rect.w, photo_rect.h);
        ctx.set_fill_style_str("rgba(255,255,255,0.28)");
        ctx.set_font("600 16px 'Plus Jakarta Sans', sans-serif");
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        let _ = ctx.fill_text(
            "+ Drop Photo",
            photo_rect.x + photo_rect.w * 0.5,
            photo_rect.y + photo_rect.h * 0.5,
        );
    }
    ctx.restore();

    // Cell border
    if project.border_width > 0.0 {
        ctx.save();
        trace_shape_path(ctx, rect, shape, radius);
        ctx.set_stroke_style_str(&project.border_color);
        ctx.set_line_width(project.border_width);
        ctx.stroke();
        ctx.restore();
    }

    // Selected cell highlight
    if is_selected {
        ctx.save();
        trace_shape_path(ctx, rect, shape, radius);
        ctx.set_stroke_style_str("#3B82F6");
        ctx.set_line_width(4.0);
        ctx.stroke();
        ctx.restore();
    }
}

fn draw_title_banner(ctx: &CanvasRenderingContext2d, project: &CollageProject, rect: Rect) {
    let title = &project.title;
    ctx.save();
    let r = if title.placement == TitlePlacement::FloatingBadge {
        rect.h * 0.5
    } else {
        project.corner_radius.min(18.0)
    };
    trace_round_rect(ctx, rect, r);
    ctx.save();
    ctx.set_global_alpha(title.bar_opacity.clamp(0.0, 1.0));
    ctx.set_fill_style_str(&title.bar_color);
    ctx.fill();
    ctx.restore();

    ctx.set_fill_style_str(&title.text_color);
    ctx.set_font(&format!("700 {:.0}px {}", title.font_size, title.font_family));
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    let _ = ctx.fill_text(
        title.text.trim(),
        rect.x + rect.w * 0.5,
        rect.y + rect.h * 0.5,
    );
    ctx.restore();
}

fn draw_text_overlay(
    ctx: &CanvasRenderingContext2d,
    txt: &TextOverlay,
    canvas_w: f64,
    canvas_h: f64,
    is_selected: bool,
) {
    let cx = txt.x * canvas_w;
    let cy = txt.y * canvas_h;
    ctx.save();
    let _ = ctx.translate(cx, cy);
    if txt.rotation_deg.abs() > 0.01 {
        let _ = ctx.rotate(txt.rotation_deg.to_radians());
    }
    let weight = if txt.bold { "700" } else { "400" };
    let style = if txt.italic { "italic" } else { "normal" };
    ctx.set_font(&format!("{style} {weight} {:.0}px {}", txt.font_size, txt.font_family));
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");

    let metrics = ctx.measure_text(&txt.text).ok();
    let text_w = metrics.map(|m| m.width()).unwrap_or(txt.font_size * 3.0);
    let pad_x = txt.font_size * 0.45;
    let pad_y = txt.font_size * 0.28;
    let box_w = text_w + pad_x * 2.0;
    let box_h = txt.font_size * 1.2 + pad_y * 2.0;

    if txt.bg_opacity > 0.01 {
        ctx.save();
        ctx.set_global_alpha(txt.bg_opacity.clamp(0.0, 1.0));
        ctx.set_fill_style_str(&txt.bg_color);
        trace_round_rect(
            ctx,
            Rect {
                x: -box_w * 0.5,
                y: -box_h * 0.5,
                w: box_w,
                h: box_h,
            },
            10.0,
        );
        ctx.fill();
        ctx.restore();
    }

    if txt.stroke_width > 0.0 {
        ctx.set_stroke_style_str(&txt.stroke_color);
        ctx.set_line_width(txt.stroke_width);
        let _ = ctx.stroke_text(&txt.text, 0.0, 0.0);
    }

    ctx.set_fill_style_str(&txt.color);
    let _ = ctx.fill_text(&txt.text, 0.0, 0.0);

    if is_selected {
        ctx.set_stroke_style_str("#3B82F6");
        ctx.set_line_width(2.5);
        let _ = ctx.set_line_dash(&js_sys::Array::of2(&JsValue::from_f64(6.0), &JsValue::from_f64(4.0)));
        ctx.stroke_rect(-box_w * 0.5 - 4.0, -box_h * 0.5 - 4.0, box_w + 8.0, box_h + 8.0);
    }
    ctx.restore();
}

fn draw_sticker_overlay(
    ctx: &CanvasRenderingContext2d,
    stk: &StickerOverlay,
    photos: &HashMap<String, HtmlImageElement>,
    canvas_w: f64,
    canvas_h: f64,
    is_selected: bool,
) {
    let cx = stk.x * canvas_w;
    let cy = stk.y * canvas_h;
    let s = stk.size;
    ctx.save();
    let _ = ctx.translate(cx, cy);
    if stk.rotation_deg.abs() > 0.01 {
        let _ = ctx.rotate(stk.rotation_deg.to_radians());
    }
    ctx.set_global_alpha(stk.opacity.clamp(0.0, 1.0));

    match &stk.kind {
        StickerKind::CustomLogo { asset_id } => {
            if let Some(img) = photos.get(asset_id) {
                let iw = img.natural_width() as f64;
                let ih = img.natural_height() as f64;
                if iw > 0.0 && ih > 0.0 {
                    let aspect = iw / ih;
                    let dw = if aspect >= 1.0 { s } else { s * aspect };
                    let dh = if aspect >= 1.0 { s / aspect } else { s };
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        img,
                        -dw * 0.5,
                        -dh * 0.5,
                        dw,
                        dh,
                    );
                }
            }
        }
        StickerKind::Star => {
            trace_star(ctx, 0.0, 0.0, s * 0.5, s * 0.22, 5);
            ctx.set_fill_style_str("#FBBF24");
            ctx.fill();
            ctx.set_stroke_style_str("#FFFFFF");
            ctx.set_line_width(3.0);
            ctx.stroke();
        }
        StickerKind::Heart => {
            trace_heart(
                ctx,
                Rect {
                    x: -s * 0.5,
                    y: -s * 0.5,
                    w: s,
                    h: s,
                },
            );
            ctx.set_fill_style_str("#F43F5E");
            ctx.fill();
            ctx.set_stroke_style_str("#FFFFFF");
            ctx.set_line_width(3.0);
            ctx.stroke();
        }
        StickerKind::Tape => {
            ctx.set_fill_style_str("rgba(254, 240, 138, 0.82)");
            ctx.fill_rect(-s * 0.65, -s * 0.18, s * 1.3, s * 0.36);
        }
        StickerKind::Pin => {
            ctx.begin_path();
            let _ = ctx.arc(0.0, -s * 0.1, s * 0.2, 0.0, PI * 2.0);
            ctx.set_fill_style_str("#EF4444");
            ctx.fill();
            ctx.begin_path();
            ctx.move_to(0.0, s * 0.1);
            ctx.line_to(0.0, s * 0.35);
            ctx.set_stroke_style_str("#E2E8F0");
            ctx.set_line_width(4.0);
            ctx.stroke();
        }
        StickerKind::Sparkle => {
            trace_star(ctx, 0.0, 0.0, s * 0.48, s * 0.12, 4);
            ctx.set_fill_style_str("#38BDF8");
            ctx.fill();
        }
        StickerKind::CameraBadge | StickerKind::DateStamp => {
            let bw = s * 1.45;
            let bh = s * 0.48;
            trace_round_rect(
                ctx,
                Rect {
                    x: -bw * 0.5,
                    y: -bh * 0.5,
                    w: bw,
                    h: bh,
                },
                bh * 0.5,
            );
            ctx.set_fill_style_str("#181A1F");
            ctx.fill();
            ctx.set_stroke_style_str("#FBBF24");
            ctx.set_line_width(2.5);
            ctx.stroke();
            ctx.set_fill_style_str("#FFFFFF");
            ctx.set_font(&format!("700 {:.0}px 'JetBrains Mono', monospace", s * 0.18));
            ctx.set_text_align("center");
            ctx.set_text_baseline("middle");
            let label = if stk.label.is_empty() {
                "2026"
            } else {
                stk.label.as_str()
            };
            let _ = ctx.fill_text(label, 0.0, 0.0);
        }
    }

    if is_selected {
        ctx.set_global_alpha(1.0);
        ctx.set_stroke_style_str("#3B82F6");
        ctx.set_line_width(2.5);
        let _ = ctx.set_line_dash(&js_sys::Array::of2(&JsValue::from_f64(6.0), &JsValue::from_f64(4.0)));
        ctx.stroke_rect(-s * 0.6, -s * 0.6, s * 1.2, s * 1.2);
    }
    ctx.restore();
}

fn draw_divider_handle(
    ctx: &CanvasRenderingContext2d,
    rect: Rect,
    dir: SplitDir,
    is_hover: bool,
) {
    ctx.save();
    let cx = rect.x + rect.w * 0.5;
    let cy = rect.y + rect.h * 0.5;
    let (pw, ph) = match dir {
        SplitDir::Row => (8.0, 44.0_f64.min(rect.h * 0.6)),
        SplitDir::Col => (44.0_f64.min(rect.w * 0.6), 8.0),
    };
    trace_round_rect(
        ctx,
        Rect {
            x: cx - pw * 0.5,
            y: cy - ph * 0.5,
            w: pw,
            h: ph,
        },
        4.0,
    );
    ctx.set_fill_style_str(if is_hover {
        "#3B82F6"
    } else {
        "rgba(255, 255, 255, 0.55)"
    });
    ctx.fill();
    ctx.restore();
}

fn trace_shape_path(ctx: &CanvasRenderingContext2d, r: Rect, shape: CellShape, radius: f64) {
    match shape {
        CellShape::Inherit | CellShape::Rect | CellShape::Polaroid => {
            trace_round_rect(ctx, r, radius);
        }
        CellShape::Circle => {
            let side = r.w.min(r.h);
            ctx.begin_path();
            let _ = ctx.arc(r.x + r.w * 0.5, r.y + r.h * 0.5, side * 0.5, 0.0, PI * 2.0);
        }
        CellShape::Pill => {
            let pill_r = r.w.min(r.h) * 0.5;
            trace_round_rect(ctx, r, pill_r);
        }
        CellShape::Arch => {
            let arch_r = (r.w * 0.5).min(r.h * 0.65);
            ctx.begin_path();
            ctx.move_to(r.x, r.y + r.h);
            ctx.line_to(r.x, r.y + arch_r);
            let _ = ctx.arc(r.x + r.w * 0.5, r.y + arch_r, r.w * 0.5, PI, 0.0);
            ctx.line_to(r.x + r.w, r.y + r.h);
            ctx.close_path();
        }
        CellShape::Diamond => {
            let cx = r.x + r.w * 0.5;
            let cy = r.y + r.h * 0.5;
            ctx.begin_path();
            ctx.move_to(cx, r.y);
            ctx.line_to(r.x + r.w, cy);
            ctx.line_to(cx, r.y + r.h);
            ctx.line_to(r.x, cy);
            ctx.close_path();
        }
        CellShape::Hexagon => {
            let cx = r.x + r.w * 0.5;
            let cy = r.y + r.h * 0.5;
            let rx = r.w * 0.5;
            let ry = r.h * 0.5;
            ctx.begin_path();
            for i in 0..6 {
                let a = (i as f64) * PI / 3.0 - PI / 2.0;
                let px = cx + rx * a.cos();
                let py = cy + ry * a.sin();
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
        }
        CellShape::Heart => trace_heart(ctx, r),
        CellShape::Star => {
            let side = r.w.min(r.h);
            trace_star(ctx, r.x + r.w * 0.5, r.y + r.h * 0.5, side * 0.49, side * 0.22, 5);
        }
    }
}

fn trace_round_rect(ctx: &CanvasRenderingContext2d, r: Rect, radius: f64) {
    let rad = radius.max(0.0).min(r.w * 0.5).min(r.h * 0.5);
    ctx.begin_path();
    ctx.move_to(r.x + rad, r.y);
    ctx.line_to(r.x + r.w - rad, r.y);
    let _ = ctx.quadratic_curve_to(r.x + r.w, r.y, r.x + r.w, r.y + rad);
    ctx.line_to(r.x + r.w, r.y + r.h - rad);
    let _ = ctx.quadratic_curve_to(r.x + r.w, r.y + r.h, r.x + r.w - rad, r.y + r.h);
    ctx.line_to(r.x + rad, r.y + r.h);
    let _ = ctx.quadratic_curve_to(r.x, r.y + r.h, r.x, r.y + r.h - rad);
    ctx.line_to(r.x, r.y + rad);
    let _ = ctx.quadratic_curve_to(r.x, r.y, r.x + rad, r.y);
    ctx.close_path();
}

fn trace_heart(ctx: &CanvasRenderingContext2d, r: Rect) {
    let cx = r.x + r.w * 0.5;
    let top_y = r.y + r.h * 0.28;
    ctx.begin_path();
    ctx.move_to(cx, r.y + r.h * 0.92);
    ctx.bezier_curve_to(
        r.x + r.w * 0.05,
        r.y + r.h * 0.62,
        r.x + r.w * 0.04,
        r.y + r.h * 0.12,
        cx,
        top_y,
    );
    ctx.bezier_curve_to(
        r.x + r.w * 0.96,
        r.y + r.h * 0.12,
        r.x + r.w * 0.95,
        r.y + r.h * 0.62,
        cx,
        r.y + r.h * 0.92,
    );
    ctx.close_path();
}

fn trace_star(
    ctx: &CanvasRenderingContext2d,
    cx: f64,
    cy: f64,
    outer_r: f64,
    inner_r: f64,
    points: usize,
) {
    ctx.begin_path();
    let total = points * 2;
    for i in 0..total {
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        let a = (i as f64) * PI / (points as f64) - PI / 2.0;
        let px = cx + r * a.cos();
        let py = cy + r * a.sin();
        if i == 0 {
            ctx.move_to(px, py);
        } else {
            ctx.line_to(px, py);
        }
    }
    ctx.close_path();
}

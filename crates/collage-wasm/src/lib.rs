mod renderer;

use collage_core::{
    build_template_by_id, format_export_filename, layout_svg_thumbnail, next_uid,
    suggested_templates, ASPECT_PRESETS, BgKind, CellShape, CollageProject, ComputedLayout,
    FilterPreset, PatternKind, SavedPreset, SplitDir, StickerKind, StickerOverlay, TextOverlay,
    TitlePlacement, TEMPLATES,
};
use renderer::{render_collage, RenderOptions};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    CanvasRenderingContext2d, ClipboardEvent, Document, DragEvent, Element, Event, File,
    Url, HtmlAnchorElement, HtmlCanvasElement, HtmlElement, HtmlImageElement,
    HtmlInputElement, HtmlSelectElement, KeyboardEvent, PointerEvent, Storage, WheelEvent,
    Window,
};

const PRESETS_STORAGE_KEY: &str = "kolase_rust_presets_v1";
const DRAFT_STORAGE_KEY: &str = "kolase_rust_draft_v1";

#[derive(Clone)]
struct PhotoEntry {
    id: String,
    name: String,
    last_modified: f64,
    data_url: String,
    img: HtmlImageElement,
}

enum DragAction {
    None,
    Divider {
        split_id: String,
        index: usize,
        dir: SplitDir,
        start_x: f64,
        start_y: f64,
        start_w0: f64,
        start_w1: f64,
        avail_span: f64,
        total_weight: f64,
    },
    CellPan {
        cell_id: String,
        start_x: f64,
        start_y: f64,
        orig_pan_x: f64,
        orig_pan_y: f64,
        cell_w: f64,
        cell_h: f64,
    },
    TextMove {
        text_id: String,
        start_x: f64,
        start_y: f64,
        orig_x: f64,
        orig_y: f64,
    },
    StickerMove {
        sticker_id: String,
        start_x: f64,
        start_y: f64,
        orig_x: f64,
        orig_y: f64,
    },
}

struct AppState {
    project: CollageProject,
    projects: Vec<CollageProject>,
    active_idx: usize,
    photos: HashMap<String, PhotoEntry>,
    photo_order: Vec<String>,
    selected_cell_id: Option<String>,
    selected_text_id: Option<String>,
    selected_sticker_id: Option<String>,
    hovered_divider: Option<(String, usize)>,
    swap_mode: bool,
    swap_source_cell_id: Option<String>,
    drag: DragAction,
    last_layout: Option<ComputedLayout>,
    history: Vec<CollageProject>,
    redo_stack: Vec<CollageProject>,
    presets: Vec<SavedPreset>,
    raf_pending: bool,
}

impl AppState {
    fn new() -> Self {
        let project = Self::load_draft().unwrap_or_default();
        let selected_cell_id = project.layout.first_cell_id();
        let presets = Self::load_presets();
        Self {
            project: project.clone(),
            projects: vec![project],
            active_idx: 0,
            photos: HashMap::new(),
            photo_order: Vec::new(),
            selected_cell_id,
            selected_text_id: None,
            selected_sticker_id: None,
            hovered_divider: None,
            swap_mode: false,
            swap_source_cell_id: None,
            drag: DragAction::None,
            last_layout: None,
            history: Vec::new(),
            redo_stack: Vec::new(),
            presets,
            raf_pending: false,
        }
    }

    fn storage() -> Option<Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    fn load_draft() -> Option<CollageProject> {
        let st = Self::storage()?;
        let raw = st.get_item(DRAFT_STORAGE_KEY).ok().flatten()?;
        serde_json::from_str(&raw).ok()
    }

    fn save_draft(&self) {
        if let Some(st) = Self::storage() {
            if let Ok(json) = serde_json::to_string(&self.project) {
                let _ = st.set_item(DRAFT_STORAGE_KEY, &json);
            }
        }
    }

    fn load_presets() -> Vec<SavedPreset> {
        Self::storage()
            .and_then(|st| st.get_item(PRESETS_STORAGE_KEY).ok().flatten())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    fn save_presets(&self) {
        if let Some(st) = Self::storage() {
            if let Ok(json) = serde_json::to_string(&self.presets) {
                let _ = st.set_item(PRESETS_STORAGE_KEY, &json);
            }
        }
    }

    fn push_history(&mut self) {
        self.history.push(self.project.clone());
        if self.history.len() > 40 {
            self.history.remove(0);
        }
        self.redo_stack.clear();
    }

    fn undo(&mut self) -> bool {
        if let Some(prev) = self.history.pop() {
            self.redo_stack.push(self.project.clone());
            self.project = prev;
            true
        } else {
            false
        }
    }

    fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            self.history.push(self.project.clone());
            self.project = next;
            true
        } else {
            false
        }
    }

    fn photo_images_map(&self) -> HashMap<String, HtmlImageElement> {
        self.photos
            .iter()
            .map(|(k, v)| (k.clone(), v.img.clone()))
            .collect()
    }
}

type SharedState = Rc<RefCell<AppState>>;

fn window() -> Window {
    web_sys::window().expect("no global window")
}

fn document() -> Document {
    window().document().expect("no document")
}

fn el(id: &str) -> Option<Element> {
    document().get_element_by_id(id)
}

fn input_el(id: &str) -> Option<HtmlInputElement> {
    el(id)?.dyn_into::<HtmlInputElement>().ok()
}

fn select_el(id: &str) -> Option<HtmlSelectElement> {
    el(id)?.dyn_into::<HtmlSelectElement>().ok()
}

fn set_text(id: &str, text: &str) {
    if let Some(e) = el(id) {
        e.set_text_content(Some(text));
    }
}

fn show_toast(msg: &str) {
    if let Some(toast) = el("toast") {
        toast.set_text_content(Some(msg));
        let _ = toast.class_list().add_1("visible");
        let toast_clone = toast.clone();
        let cb = Closure::once(move || {
            let _ = toast_clone.class_list().remove_1("visible");
        });
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            2400,
        );
        cb.forget();
    }
}

fn schedule_render(state: &SharedState) {
    {
        let mut st = state.borrow_mut();
        if st.raf_pending {
            return;
        }
        st.raf_pending = true;
    }
    let st_clone = state.clone();
    let cb = Closure::once(move || {
        st_clone.borrow_mut().raf_pending = false;
        render_stage(&st_clone);
    });
    let _ = window().request_animation_frame(cb.as_ref().unchecked_ref());
    cb.forget();
}

fn render_stage(state: &SharedState) {
    let Some(canvas_el) = el("collage-canvas").and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
    else {
        return;
    };
    let Ok(Some(ctx_obj)) = canvas_el.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };

    let mut st = state.borrow_mut();
    let w = st.project.canvas_w;
    let h = st.project.canvas_h;
    if canvas_el.width() != w {
        canvas_el.set_width(w);
    }
    if canvas_el.height() != h {
        canvas_el.set_height(h);
    }

    let photos = st.photo_images_map();
    let hovered = st
        .hovered_divider
        .as_ref()
        .map(|(id, idx)| (id.as_str(), *idx));
    let opts = RenderOptions {
        interactive: true,
        selected_cell_id: st.selected_cell_id.as_deref(),
        selected_text_id: st.selected_text_id.as_deref(),
        selected_sticker_id: st.selected_sticker_id.as_deref(),
        hovered_divider: hovered,
        scale: 1.0,
    };

    let computed = render_collage(&ctx, &st.project, &photos, &opts);
    st.last_layout = Some(computed);
    st.save_draft();

    // Update live filename badge (project-wide title + collage index if multiple)
    let ext = select_el("export-format")
        .map(|s| s.value())
        .unwrap_or_else(|| "png".to_string());
    let base_title = if st.projects.len() > 1 {
        format!("{} - {}", st.project.title.text.trim(), st.active_idx + 1)
    } else {
        st.project.title.text.clone()
    };
    let filename = format_export_filename(&base_title, &ext);
    set_text("export-filename-preview", &filename);
    set_text(
        "canvas-dimensions-badge",
        &format!("{} × {} px", st.project.canvas_w, st.project.canvas_h),
    );
}

fn sync_controls_from_state(state: &SharedState) {
    let st = state.borrow();
    if let Some(inp) = input_el("collage-title-input") {
        if inp.value() != st.project.title.text {
            inp.set_value(&st.project.title.text);
        }
    }
    if let Some(sel) = select_el("title-placement-select") {
        sel.set_value(st.project.title.placement.id_str());
    }
    if let Some(inp) = input_el("gap-range") {
        inp.set_value(&format!("{:.0}", st.project.gap));
    }
    set_text("gap-val", &format!("{:.0}px", st.project.gap));

    if let Some(inp) = input_el("margin-range") {
        inp.set_value(&format!("{:.0}", st.project.margin));
    }
    set_text("margin-val", &format!("{:.0}px", st.project.margin));

    if let Some(inp) = input_el("radius-range") {
        inp.set_value(&format!("{:.0}", st.project.corner_radius));
    }
    set_text("radius-val", &format!("{:.0}px", st.project.corner_radius));

    if let Some(inp) = input_el("border-range") {
        inp.set_value(&format!("{:.0}", st.project.border_width));
    }
    set_text("border-val", &format!("{:.0}px", st.project.border_width));

    if let Some(inp) = input_el("shadow-range") {
        inp.set_value(&format!("{:.0}", st.project.shadow_blur));
    }
    set_text("shadow-val", &format!("{:.0}px", st.project.shadow_blur));

    if let Some(sel) = select_el("global-shape-select") {
        sel.set_value(st.project.global_shape.id_str());
    }
    if let Some(sel) = select_el("aspect-select") {
        sel.set_value(&st.project.aspect_id);
    }

    // Selected cell controls
    if let Some(cell_id) = &st.selected_cell_id {
        if let Some(cell) = st.project.layout.find_cell(cell_id) {
            if let Some(inp) = input_el("cell-zoom-range") {
                inp.set_value(&format!("{:.2}", cell.zoom));
            }
            set_text("cell-zoom-val", &format!("{:.0}%", cell.zoom * 100.0));
            if let Some(inp) = input_el("cell-rotate-range") {
                inp.set_value(&format!("{:.0}", cell.rotation));
            }
            set_text("cell-rotate-val", &format!("{:.0}°", cell.rotation));
            if let Some(sel) = select_el("cell-shape-select") {
                sel.set_value(cell.shape.id_str());
            }
            if let Some(inp) = input_el("filter-brightness") {
                inp.set_value(&format!("{:.0}", cell.brightness));
            }
            if let Some(inp) = input_el("filter-contrast") {
                inp.set_value(&format!("{:.0}", cell.contrast));
            }
            if let Some(inp) = input_el("filter-saturate") {
                inp.set_value(&format!("{:.0}", cell.saturate));
            }
        }
    }
}

fn rebuild_template_gallery(state: &SharedState) {
    let Some(grid_el) = el("templates-grid") else {
        return;
    };
    let Some(smart_el) = el("smart-templates-grid") else {
        return;
    };
    grid_el.set_inner_html("");
    smart_el.set_inner_html("");

    let photo_count = state.borrow().photo_order.len();
    let suggested = suggested_templates(photo_count);

    for tpl in suggested {
        let btn = create_template_button(state, tpl.id, tpl.name, tpl.count, (tpl.builder)());
        let _ = smart_el.append_child(&btn);
    }

    for tpl in TEMPLATES {
        let btn = create_template_button(state, tpl.id, tpl.name, tpl.count, (tpl.builder)());
        let _ = grid_el.append_child(&btn);
    }
}

fn create_template_button(
    state: &SharedState,
    id: &'static str,
    name: &'static str,
    count: usize,
    preview_tree: collage_core::LayoutNode,
) -> Element {
    let btn = document().create_element("button").unwrap();
    btn.set_class_name("template-card");
    btn.set_attribute("type", "button").ok();
    btn.set_attribute("title", &format!("{name} ({count} photos)"))
        .ok();
    let svg = layout_svg_thumbnail(&preview_tree);
    btn.set_inner_html(&format!(
        r#"<div class="tpl-thumb">{svg}</div><div class="tpl-meta"><span class="tpl-name">{name}</span><span class="tpl-count">{count}</span></div>"#
    ));

    let st_clone = state.clone();
    let cb = Closure::wrap(Box::new(move || {
        {
            let mut st = st_clone.borrow_mut();
            st.push_history();
            let mut next_layout = build_template_by_id(id);
            let existing_photos = st.project.layout.assigned_photo_ids();
            let pool: Vec<String> = if !existing_photos.is_empty() {
                existing_photos
                    .into_iter()
                    .chain(st.photo_order.iter().cloned())
                    .collect()
            } else {
                st.photo_order.clone()
            };
            next_layout.fill_photos(&pool, true);
            st.selected_cell_id = next_layout.first_cell_id();
            st.project.layout = next_layout;
        }
        sync_controls_from_state(&st_clone);
        render_stage(&st_clone);
    }) as Box<dyn FnMut()>);
    let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
    cb.forget();
    btn
}

fn rebuild_collage_tabs(state: &SharedState) {
    let Some(bar) = el("collage-tabs-bar") else {
        return;
    };
    bar.set_inner_html("");

    let (count, active_idx, titles): (usize, usize, Vec<String>) = {
        let mut st = state.borrow_mut();
        let idx = st.active_idx;
        if idx < st.projects.len() {
            st.projects[idx] = st.project.clone();
        }
        let t = (0..st.projects.len())
            .map(|i| format!("Collage {}", i + 1))
            .collect();
        (st.projects.len(), st.active_idx, t)
    };

    for (i, title) in titles.into_iter().enumerate() {
        let tab = document().create_element("div").unwrap();
        tab.set_class_name(if i == active_idx {
            "collage-tab active"
        } else {
            "collage-tab"
        });
        let close_html = if count > 1 {
            r#"<button type="button" class="collage-tab-close" title="Close collage">×</button>"#
        } else {
            ""
        };
        tab.set_inner_html(&format!(r#"<span>{title}</span>{close_html}"#));

        if let Ok(Some(close_btn)) = tab.query_selector(".collage-tab-close") {
            let st_clone = state.clone();
            let cb = Closure::wrap(Box::new(move |ev: Event| {
                ev.stop_propagation();
                {
                    let mut st = st_clone.borrow_mut();
                    if st.projects.len() > 1 {
                        st.projects.remove(i);
                        if st.active_idx >= st.projects.len() {
                            st.active_idx = st.projects.len() - 1;
                        }
                        st.project = st.projects[st.active_idx].clone();
                        st.selected_cell_id = st.project.layout.first_cell_id();
                        st.selected_text_id = None;
                        st.selected_sticker_id = None;
                    }
                }
                rebuild_collage_tabs(&st_clone);
                rebuild_photo_tray(&st_clone);
                sync_controls_from_state(&st_clone);
                render_stage(&st_clone);
            }) as Box<dyn FnMut(Event)>);
            let _ = close_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        let st_clone = state.clone();
        let cb = Closure::wrap(Box::new(move || {
            {
                let mut st = st_clone.borrow_mut();
                if i != st.active_idx && i < st.projects.len() {
                    let cur = st.active_idx;
                    st.projects[cur] = st.project.clone();
                    st.active_idx = i;
                    st.project = st.projects[i].clone();
                    st.selected_cell_id = st.project.layout.first_cell_id();
                    st.selected_text_id = None;
                    st.selected_sticker_id = None;
                }
            }
            rebuild_collage_tabs(&st_clone);
            rebuild_photo_tray(&st_clone);
            sync_controls_from_state(&st_clone);
            render_stage(&st_clone);
        }) as Box<dyn FnMut()>);
        let _ = tab.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();

        let _ = bar.append_child(&tab);
    }

    let add_btn = document().create_element("button").unwrap();
    add_btn.set_class_name("collage-tab-add");
    add_btn.set_attribute("type", "button").ok();
    add_btn.set_text_content(Some("+ New Collage"));
    let st_clone = state.clone();
    let cb = Closure::wrap(Box::new(move || {
        {
            let mut st = st_clone.borrow_mut();
            let cur = st.active_idx;
            st.projects[cur] = st.project.clone();
            let mut next = CollageProject::default();
            next.title.text = format!("Collage {}", st.projects.len() + 1);
            st.projects.push(next.clone());
            st.active_idx = st.projects.len() - 1;
            st.project = next;
            st.selected_cell_id = st.project.layout.first_cell_id();
            st.selected_text_id = None;
            st.selected_sticker_id = None;
        }
        rebuild_collage_tabs(&st_clone);
        rebuild_photo_tray(&st_clone);
        sync_controls_from_state(&st_clone);
        render_stage(&st_clone);
    }) as Box<dyn FnMut()>);
    let _ = add_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
    cb.forget();
    let _ = bar.append_child(&add_btn);
}

fn sort_photo_order(state: &SharedState) {
    let mode = select_el("photo-sort-select")
        .map(|s| s.value())
        .unwrap_or_else(|| "name_asc".to_string());
    let mut st = state.borrow_mut();
    let photos = st.photos.clone();
    st.photo_order.sort_by(|a, b| {
        let pa = photos.get(a);
        let pb = photos.get(b);
        match (pa, pb, mode.as_str()) {
            (Some(ea), Some(eb), "date_asc") => ea
                .last_modified
                .partial_cmp(&eb.last_modified)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| ea.name.to_lowercase().cmp(&eb.name.to_lowercase())),
            (Some(ea), Some(eb), "date_desc") => eb
                .last_modified
                .partial_cmp(&ea.last_modified)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| ea.name.to_lowercase().cmp(&eb.name.to_lowercase())),
            (Some(ea), Some(eb), _) => ea.name.to_lowercase().cmp(&eb.name.to_lowercase()),
            _ => std::cmp::Ordering::Equal,
        }
    });
}

fn auto_distribute_collages(state: &SharedState) {
    let per_collage: usize = select_el("photos-per-collage-select")
        .and_then(|s| s.value().parse().ok())
        .unwrap_or(4)
        .max(1);

    sort_photo_order(state);

    {
        let mut st = state.borrow_mut();
        if st.photo_order.is_empty() {
            return;
        }
        let template_base = st.project.clone();
        let chunks: Vec<Vec<String>> = st
            .photo_order
            .chunks(per_collage)
            .map(|c| c.to_vec())
            .collect();

        let mut next_projects = Vec::with_capacity(chunks.len());
        for chunk in chunks {
            let mut proj = template_base.clone();
            let tpl_id = suggested_templates(chunk.len())
                .first()
                .map(|t| t.id)
                .unwrap_or("quad-2x2");
            let mut layout = build_template_by_id(tpl_id);
            layout.fill_photos(&chunk, true);
            proj.layout = layout;
            next_projects.push(proj);
        }

        let total = next_projects.len();
        st.projects = next_projects;
        st.active_idx = 0;
        st.project = st.projects[0].clone();
        st.selected_cell_id = st.project.layout.first_cell_id();
        st.selected_text_id = None;
        st.selected_sticker_id = None;
        show_toast(&format!("Created {total} collages ({per_collage} photos/collage)"));
    }

    rebuild_collage_tabs(state);
    rebuild_photo_tray(state);
    sync_controls_from_state(state);
    render_stage(state);
}

fn rebuild_photo_tray(state: &SharedState) {
    let Some(tray) = el("photo-tray") else {
        return;
    };
    tray.set_inner_html("");
    let st = state.borrow();
    set_text("photo-count-badge", &format!("{} photos", st.photo_order.len()));

    if st.photo_order.is_empty() {
        tray.set_inner_html(
            r#"<div class="tray-empty">Drop photos here, click <strong>Add Photos</strong>, or press <kbd>Ctrl+V</kbd></div>"#,
        );
        return;
    }

    let used_ids = st.project.layout.assigned_photo_ids();
    for pid in &st.photo_order {
        if let Some(entry) = st.photos.get(pid) {
            let is_used = used_ids.contains(pid);
            let item = document().create_element("div").unwrap();
            item.set_class_name(if is_used { "tray-item used" } else { "tray-item" });
            item.set_attribute("draggable", "true").ok();
            let used_badge = if is_used {
                r#"<span class="tray-used-badge" title="Used in current collage">✓</span>"#
            } else {
                ""
            };
            item.set_inner_html(&format!(
                r#"<img src="{}" alt="{}" loading="lazy"/>{used_badge}<button class="tray-assign" title="Assign to selected cell">+</button>"#,
                entry.data_url, entry.name
            ));

            let pid_clone = pid.clone();
            let st_clone = state.clone();
            let cb = Closure::wrap(Box::new(move || {
                {
                    let mut st = st_clone.borrow_mut();
                    st.push_history();
                    let target = st
                        .selected_cell_id
                        .clone()
                        .or_else(|| st.project.layout.first_cell_id());
                    if let Some(cid) = target {
                        if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                            cell.photo_id = Some(pid_clone.clone());
                            cell.reset_transform();
                        }
                    }
                }
                rebuild_photo_tray(&st_clone);
                sync_controls_from_state(&st_clone);
                render_stage(&st_clone);
            }) as Box<dyn FnMut()>);
            let _ = item.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();

            let pid_drag = pid.clone();
            let drag_cb = Closure::wrap(Box::new(move |ev: DragEvent| {
                if let Some(dt) = ev.data_transfer() {
                    let _ = dt.set_data("text/x-kolase-photo", &pid_drag);
                }
            }) as Box<dyn FnMut(DragEvent)>);
            let _ = item.add_event_listener_with_callback("dragstart", drag_cb.as_ref().unchecked_ref());
            drag_cb.forget();

            let _ = tray.append_child(&item);
        }
    }
}

fn rebuild_presets_list(state: &SharedState) {
    let Some(list) = el("saved-presets-list") else {
        return;
    };
    list.set_inner_html("");
    let presets = state.borrow().presets.clone();
    if presets.is_empty() {
        list.set_inner_html(r#"<p class="muted-hint">No custom presets saved yet.</p>"#);
        return;
    }
    for preset in presets {
        let row = document().create_element("div").unwrap();
        row.set_class_name("preset-row");
        row.set_inner_html(&format!(
            r#"<span class="preset-name">{}</span><div class="preset-actions"><button class="btn-xs apply-btn">Apply</button><button class="btn-xs danger del-btn">×</button></div>"#,
            preset.name
        ));

        if let Ok(Some(apply_btn)) = row.query_selector(".apply-btn") {
            let p_proj = preset.project.clone();
            let st_clone = state.clone();
            let cb = Closure::wrap(Box::new(move || {
                {
                    let mut st = st_clone.borrow_mut();
                    st.push_history();
                    let mut next = p_proj.clone();
                    next.layout = next.layout.clone_fresh_ids(false);
                    let pool = st.photo_order.clone();
                    next.layout.fill_photos(&pool, true);
                    st.selected_cell_id = next.layout.first_cell_id();
                    st.project = next;
                }
                sync_controls_from_state(&st_clone);
                render_stage(&st_clone);
                show_toast("Preset applied");
            }) as Box<dyn FnMut()>);
            let _ = apply_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        if let Ok(Some(del_btn)) = row.query_selector(".del-btn") {
            let pid = preset.id.clone();
            let st_clone = state.clone();
            let cb = Closure::wrap(Box::new(move || {
                {
                    let mut st = st_clone.borrow_mut();
                    st.presets.retain(|p| p.id != pid);
                    st.save_presets();
                }
                rebuild_presets_list(&st_clone);
            }) as Box<dyn FnMut()>);
            let _ = del_btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
        }

        let _ = list.append_child(&row);
    }
}

fn ingest_file(state: &SharedState, file: File, as_logo_sticker: bool) {
    let name = file.name();
    let last_modified = file.last_modified();
    let Ok(obj_url) = Url::create_object_url_with_blob(&file) else {
        return;
    };
    let img = HtmlImageElement::new().unwrap();
    let img_clone = img.clone();
    let st_inner = state.clone();
    let name_inner = name.clone();
    let url_inner = obj_url.clone();

    let on_img_load = Closure::once(move || {
        let pid = next_uid("img");
        {
            let mut st = st_inner.borrow_mut();
            st.photos.insert(
                pid.clone(),
                PhotoEntry {
                    id: pid.clone(),
                    name: name_inner,
                    last_modified,
                    data_url: url_inner,
                    img: img_clone,
                },
            );
            if as_logo_sticker {
                st.push_history();
                let stk = StickerOverlay::new(
                    StickerKind::CustomLogo { asset_id: pid },
                    "Logo",
                );
                st.selected_sticker_id = Some(stk.id.clone());
                st.selected_text_id = None;
                st.project.stickers.push(stk);
            } else {
                st.photo_order.push(pid.clone());
                let pool = vec![pid];
                st.project.layout.fill_photos(&pool, false);
            }
        }
        if !as_logo_sticker {
            rebuild_photo_tray(&st_inner);
            rebuild_template_gallery(&st_inner);
        }
        sync_controls_from_state(&st_inner);
        render_stage(&st_inner);
    });
    img.set_onload(Some(on_img_load.as_ref().unchecked_ref()));
    on_img_load.forget();
    img.set_src(&obj_url);
}

fn export_collage(state: &SharedState) {
    let st = state.borrow();
    let scale: f64 = select_el("export-scale")
        .and_then(|s| s.value().parse().ok())
        .unwrap_or(2.0);
    let ext = select_el("export-format")
        .map(|s| s.value())
        .unwrap_or_else(|| "png".to_string());
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    };

    let base_title = if st.projects.len() > 1 {
        format!("{} - {}", st.project.title.text.trim(), st.active_idx + 1)
    } else {
        st.project.title.text.clone()
    };
    let filename = format_export_filename(&base_title, &ext);
    let out_canvas = document()
        .create_element("canvas")
        .unwrap()
        .dyn_into::<HtmlCanvasElement>()
        .unwrap();
    out_canvas.set_width((st.project.canvas_w as f64 * scale).round() as u32);
    out_canvas.set_height((st.project.canvas_h as f64 * scale).round() as u32);

    let ctx = out_canvas
        .get_context("2d")
        .unwrap()
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()
        .unwrap();

    let photos = st.photo_images_map();
    let opts = RenderOptions {
        interactive: false,
        selected_cell_id: None,
        selected_text_id: None,
        selected_sticker_id: None,
        hovered_divider: None,
        scale,
    };
    render_collage(&ctx, &st.project, &photos, &opts);

    let data_url = out_canvas
        .to_data_url_with_type(mime)
        .unwrap_or_default();
    if !data_url.is_empty() {
        let a = document()
            .create_element("a")
            .unwrap()
            .dyn_into::<HtmlAnchorElement>()
            .unwrap();
        a.set_href(&data_url);
        a.set_download(&filename);
        a.click();
        show_toast(&format!("Saved: {filename}"));
    }
}

fn export_all_collages(state: &SharedState) {
    let (projects, photos, total) = {
        let mut st = state.borrow_mut();
        let cur = st.active_idx;
        if cur < st.projects.len() {
            st.projects[cur] = st.project.clone();
        }
        (st.projects.clone(), st.photo_images_map(), st.projects.len())
    };

    let scale: f64 = select_el("export-scale")
        .and_then(|s| s.value().parse().ok())
        .unwrap_or(2.0);
    let ext = select_el("export-format")
        .map(|s| s.value())
        .unwrap_or_else(|| "png".to_string());
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    };

    for (idx, proj) in projects.iter().enumerate() {
        let base_title = if total > 1 {
            format!("{} - {}", proj.title.text.trim(), idx + 1)
        } else {
            proj.title.text.clone()
        };
        let filename = format_export_filename(&base_title, &ext);

        let out_canvas = document()
            .create_element("canvas")
            .unwrap()
            .dyn_into::<HtmlCanvasElement>()
            .unwrap();
        out_canvas.set_width((proj.canvas_w as f64 * scale).round() as u32);
        out_canvas.set_height((proj.canvas_h as f64 * scale).round() as u32);

        let ctx = out_canvas
            .get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();

        let opts = RenderOptions {
            interactive: false,
            selected_cell_id: None,
            selected_text_id: None,
            selected_sticker_id: None,
            hovered_divider: None,
            scale,
        };
        render_collage(&ctx, proj, &photos, &opts);

        let data_url = out_canvas.to_data_url_with_type(mime).unwrap_or_default();
        if !data_url.is_empty() {
            let a = document()
                .create_element("a")
                .unwrap()
                .dyn_into::<HtmlAnchorElement>()
                .unwrap();
            a.set_href(&data_url);
            a.set_download(&filename);
            a.click();
        }
    }
    show_toast(&format!("Saved {total} collage(s)"));
}

fn reset_project(state: &SharedState) {
    {
        let mut st = state.borrow_mut();
        st.photos.clear();
        st.photo_order.clear();
        let fresh = CollageProject::default();
        st.project = fresh.clone();
        st.projects = vec![fresh];
        st.active_idx = 0;
        st.selected_cell_id = st.project.layout.first_cell_id();
        st.selected_text_id = None;
        st.selected_sticker_id = None;
        st.history.clear();
        st.redo_stack.clear();
        if let Some(storage) = AppState::storage() {
            let _ = storage.remove_item(DRAFT_STORAGE_KEY);
        }
    }
    rebuild_collage_tabs(state);
    rebuild_photo_tray(state);
    rebuild_template_gallery(state);
    sync_controls_from_state(state);
    render_stage(state);
    show_toast("Project reset");
}

fn canvas_coords(canvas: &HtmlCanvasElement, client_x: f64, client_y: f64) -> (f64, f64) {
    let rect = canvas.get_bounding_client_rect();
    let sx = if rect.width() > 0.0 {
        (canvas.width() as f64) / rect.width()
    } else {
        1.0
    };
    let sy = if rect.height() > 0.0 {
        (canvas.height() as f64) / rect.height()
    } else {
        1.0
    };
    ((client_x - rect.left()) * sx, (client_y - rect.top()) * sy)
}

fn wire_canvas_interactions(state: &SharedState) {
    let Some(canvas) = el("collage-canvas").and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
    else {
        return;
    };

    // Pointer Down
    {
        let st_clone = state.clone();
        let canvas_clone = canvas.clone();
        let cb = Closure::wrap(Box::new(move |ev: PointerEvent| {
            let (px, py) = canvas_coords(&canvas_clone, ev.client_x() as f64, ev.client_y() as f64);
            let mut st = st_clone.borrow_mut();
            let cw = st.project.canvas_w as f64;
            let ch = st.project.canvas_h as f64;

            // 1. Check dividers first (with generous 14px hit padding)
            if let Some(layout) = st.last_layout.clone() {
                for div in &layout.dividers {
                    let hit = match div.dir {
                        SplitDir::Row => (px - div.center).abs() <= 14.0 && py >= div.rect.y && py <= div.rect.y + div.rect.h,
                        SplitDir::Col => (py - div.center).abs() <= 14.0 && px >= div.rect.x && px <= div.rect.x + div.rect.w,
                    };
                    if hit {
                        if let Some(weights) = st.project.layout.find_split_weights(&div.split_id) {
                            let w0 = weights.get(div.index).copied().unwrap_or(1.0);
                            let w1 = weights.get(div.index + 1).copied().unwrap_or(1.0);
                            st.push_history();
                            st.drag = DragAction::Divider {
                                split_id: div.split_id.clone(),
                                index: div.index,
                                dir: div.dir,
                                start_x: px,
                                start_y: py,
                                start_w0: w0,
                                start_w1: w1,
                                avail_span: div.avail_span,
                                total_weight: div.total_weight,
                            };
                            let _ = canvas_clone.set_pointer_capture(ev.pointer_id());
                            return;
                        }
                    }
                }
            }

            // 2. Check stickers (top-most first)
            for stk in st.project.stickers.iter().rev() {
                let sx = stk.x * cw;
                let sy = stk.y * ch;
                let half = stk.size * 0.65;
                if (px - sx).abs() <= half && (py - sy).abs() <= half {
                    let sid = stk.id.clone();
                    let ox = stk.x;
                    let oy = stk.y;
                    st.push_history();
                    st.selected_sticker_id = Some(sid.clone());
                    st.selected_text_id = None;
                    st.drag = DragAction::StickerMove {
                        sticker_id: sid,
                        start_x: px,
                        start_y: py,
                        orig_x: ox,
                        orig_y: oy,
                    };
                    let _ = canvas_clone.set_pointer_capture(ev.pointer_id());
                    drop(st);
                    render_stage(&st_clone);
                    return;
                }
            }

            // 3. Check text overlays
            for txt in st.project.texts.iter().rev() {
                let tx = txt.x * cw;
                let ty = txt.y * ch;
                let half_w = (txt.text.len() as f64 * txt.font_size * 0.32).max(60.0);
                let half_h = txt.font_size * 0.85;
                if (px - tx).abs() <= half_w && (py - ty).abs() <= half_h {
                    let tid = txt.id.clone();
                    let ox = txt.x;
                    let oy = txt.y;
                    st.push_history();
                    st.selected_text_id = Some(tid.clone());
                    st.selected_sticker_id = None;
                    st.drag = DragAction::TextMove {
                        text_id: tid,
                        start_x: px,
                        start_y: py,
                        orig_x: ox,
                        orig_y: oy,
                    };
                    let _ = canvas_clone.set_pointer_capture(ev.pointer_id());
                    drop(st);
                    render_stage(&st_clone);
                    return;
                }
            }

            // 4. Check cells (select, swap, or pan photo)
            if let Some(layout) = st.last_layout.clone() {
                if let Some(cell_l) = layout.cells.iter().find(|c| c.rect.contains(px, py)) {
                    let cid = cell_l.id.clone();
                    st.selected_text_id = None;
                    st.selected_sticker_id = None;

                    if st.swap_mode {
                        if let Some(src_id) = st.swap_source_cell_id.take() {
                            if src_id != cid {
                                st.push_history();
                                st.project.layout.swap_cells(&src_id, &cid);
                                st.swap_mode = false;
                                if let Some(btn) = el("btn-swap-mode") {
                                    let _ = btn.class_list().remove_1("active");
                                }
                                show_toast("Swapped cells");
                            }
                        } else {
                            st.swap_source_cell_id = Some(cid.clone());
                            show_toast("Click destination cell to swap");
                        }
                        st.selected_cell_id = Some(cid);
                        drop(st);
                        sync_controls_from_state(&st_clone);
                        render_stage(&st_clone);
                        return;
                    }

                    st.selected_cell_id = Some(cid.clone());
                    if cell_l.cell.photo_id.is_some() {
                        st.push_history();
                        st.drag = DragAction::CellPan {
                            cell_id: cid,
                            start_x: px,
                            start_y: py,
                            orig_pan_x: cell_l.cell.pan_x,
                            orig_pan_y: cell_l.cell.pan_y,
                            cell_w: cell_l.rect.w.max(1.0),
                            cell_h: cell_l.rect.h.max(1.0),
                        };
                        let _ = canvas_clone.set_pointer_capture(ev.pointer_id());
                    }
                    drop(st);
                    sync_controls_from_state(&st_clone);
                    render_stage(&st_clone);
                }
            }
        }) as Box<dyn FnMut(PointerEvent)>);
        let _ = canvas.add_event_listener_with_callback("pointerdown", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Pointer Move
    {
        let st_clone = state.clone();
        let canvas_clone = canvas.clone();
        let cb = Closure::wrap(Box::new(move |ev: PointerEvent| {
            let (px, py) = canvas_coords(&canvas_clone, ev.client_x() as f64, ev.client_y() as f64);
            let mut st = st_clone.borrow_mut();
            let cw = st.project.canvas_w as f64;
            let ch = st.project.canvas_h as f64;

            match &st.drag {
                DragAction::None => {
                    let mut next_hover = None;
                    let mut cursor = "default";
                    if let Some(layout) = &st.last_layout {
                        for div in &layout.dividers {
                            let hit = match div.dir {
                                SplitDir::Row => (px - div.center).abs() <= 14.0 && py >= div.rect.y && py <= div.rect.y + div.rect.h,
                                SplitDir::Col => (py - div.center).abs() <= 14.0 && px >= div.rect.x && px <= div.rect.x + div.rect.w,
                            };
                            if hit {
                                next_hover = Some((div.split_id.clone(), div.index));
                                cursor = match div.dir {
                                    SplitDir::Row => "col-resize",
                                    SplitDir::Col => "row-resize",
                                };
                                break;
                            }
                        }
                    }
                    let changed = st.hovered_divider != next_hover;
                    st.hovered_divider = next_hover;
                    if let Ok(html_el) = canvas_clone.clone().dyn_into::<HtmlElement>() {
                        let _ = html_el.style().set_property("cursor", cursor);
                    }
                    if changed {
                        drop(st);
                        render_stage(&st_clone);
                    }
                }
                DragAction::Divider {
                    split_id,
                    index,
                    dir,
                    start_x,
                    start_y,
                    start_w0,
                    start_w1,
                    avail_span,
                    total_weight,
                } => {
                    let delta = match dir {
                        SplitDir::Row => px - *start_x,
                        SplitDir::Col => py - *start_y,
                    };
                    let sid = split_id.clone();
                    let idx = *index;
                    let w0 = *start_w0;
                    let w1 = *start_w1;
                    let avail = *avail_span;
                    let tot = *total_weight;
                    st.project
                        .layout
                        .resize_divider(&sid, idx, w0, w1, delta, avail, tot);
                    drop(st);
                    schedule_render(&st_clone);
                }
                DragAction::CellPan {
                    cell_id,
                    start_x,
                    start_y,
                    orig_pan_x,
                    orig_pan_y,
                    cell_w,
                    cell_h,
                } => {
                    let cid = cell_id.clone();
                    let dx = (px - *start_x) / *cell_w;
                    let dy = (py - *start_y) / *cell_h;
                    let ox = *orig_pan_x;
                    let oy = *orig_pan_y;
                    if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                        cell.pan_x = (ox + dx).clamp(-1.5, 1.5);
                        cell.pan_y = (oy + dy).clamp(-1.5, 1.5);
                    }
                    drop(st);
                    schedule_render(&st_clone);
                }
                DragAction::TextMove {
                    text_id,
                    start_x,
                    start_y,
                    orig_x,
                    orig_y,
                } => {
                    let tid = text_id.clone();
                    let nx = (*orig_x + (px - *start_x) / cw).clamp(0.05, 0.95);
                    let ny = (*orig_y + (py - *start_y) / ch).clamp(0.05, 0.95);
                    if let Some(txt) = st.project.texts.iter_mut().find(|t| t.id == tid) {
                        txt.x = nx;
                        txt.y = ny;
                    }
                    drop(st);
                    schedule_render(&st_clone);
                }
                DragAction::StickerMove {
                    sticker_id,
                    start_x,
                    start_y,
                    orig_x,
                    orig_y,
                } => {
                    let sid = sticker_id.clone();
                    let nx = (*orig_x + (px - *start_x) / cw).clamp(0.05, 0.95);
                    let ny = (*orig_y + (py - *start_y) / ch).clamp(0.05, 0.95);
                    if let Some(stk) = st.project.stickers.iter_mut().find(|s| s.id == sid) {
                        stk.x = nx;
                        stk.y = ny;
                    }
                    drop(st);
                    schedule_render(&st_clone);
                }
            }
        }) as Box<dyn FnMut(PointerEvent)>);
        let _ = canvas.add_event_listener_with_callback("pointermove", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Pointer Up
    {
        let st_clone = state.clone();
        let cb = Closure::wrap(Box::new(move |_ev: PointerEvent| {
            st_clone.borrow_mut().drag = DragAction::None;
        }) as Box<dyn FnMut(PointerEvent)>);
        let _ = canvas.add_event_listener_with_callback("pointerup", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Double-click divider to equalize
    {
        let st_clone = state.clone();
        let canvas_clone = canvas.clone();
        let cb = Closure::wrap(Box::new(move |ev: web_sys::MouseEvent| {
            let (px, py) = canvas_coords(&canvas_clone, ev.client_x() as f64, ev.client_y() as f64);
            let mut st = st_clone.borrow_mut();
            if let Some(layout) = st.last_layout.clone() {
                for div in &layout.dividers {
                    let hit = match div.dir {
                        SplitDir::Row => (px - div.center).abs() <= 14.0 && py >= div.rect.y && py <= div.rect.y + div.rect.h,
                        SplitDir::Col => (py - div.center).abs() <= 14.0 && px >= div.rect.x && px <= div.rect.x + div.rect.w,
                    };
                    if hit {
                        st.push_history();
                        st.project.layout.equalize_divider(&div.split_id, div.index);
                        drop(st);
                        render_stage(&st_clone);
                        show_toast("Divider equalized");
                        return;
                    }
                }
            }
        }) as Box<dyn FnMut(web_sys::MouseEvent)>);
        let _ = canvas.add_event_listener_with_callback("dblclick", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Wheel zoom on hovered cell
    {
        let st_clone = state.clone();
        let canvas_clone = canvas.clone();
        let cb = Closure::wrap(Box::new(move |ev: WheelEvent| {
            ev.prevent_default();
            let (px, py) = canvas_coords(&canvas_clone, ev.client_x() as f64, ev.client_y() as f64);
            let mut st = st_clone.borrow_mut();
            if let Some(layout) = st.last_layout.clone() {
                if let Some(cell_l) = layout.cells.iter().find(|c| c.rect.contains(px, py)) {
                    let cid = cell_l.id.clone();
                    let delta = if ev.delta_y() < 0.0 { 0.08 } else { -0.08 };
                    if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                        cell.zoom = (cell.zoom + delta).clamp(0.4, 4.0);
                    }
                    drop(st);
                    sync_controls_from_state(&st_clone);
                    render_stage(&st_clone);
                }
            }
        }) as Box<dyn FnMut(WheelEvent)>);
        let _ = canvas.add_event_listener_with_callback("wheel", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn on_click(id: &str, mut f: impl FnMut() + 'static) {
    if let Some(target) = el(id) {
        let cb = Closure::wrap(Box::new(move || f()) as Box<dyn FnMut()>);
        let _ = target.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn on_input(id: &str, mut f: impl FnMut(String) + 'static) {
    if let Some(target) = el(id) {
        let tid = id.to_string();
        let cb = Closure::wrap(Box::new(move |_ev: Event| {
            if let Some(inp) = input_el(&tid) {
                f(inp.value());
            } else if let Some(sel) = select_el(&tid) {
                f(sel.value());
            }
        }) as Box<dyn FnMut(Event)>);
        let _ = target.add_event_listener_with_callback("input", cb.as_ref().unchecked_ref());
        let _ = target.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn wire_ui_controls(state: &SharedState) {
    // Aspect ratio select
    if let Some(sel) = select_el("aspect-select") {
        sel.set_inner_html("");
        for p in ASPECT_PRESETS {
            let opt = document().create_element("option").unwrap();
            opt.set_attribute("value", p.id).ok();
            opt.set_text_content(Some(&format!("{} — {}", p.label, p.sub)));
            let _ = sel.append_child(&opt);
        }
    }

    // Shapes select
    for sel_id in ["global-shape-select", "cell-shape-select"] {
        if let Some(sel) = select_el(sel_id) {
            sel.set_inner_html("");
            if sel_id == "cell-shape-select" {
                let opt = document().create_element("option").unwrap();
                opt.set_attribute("value", "inherit").ok();
                opt.set_text_content(Some("Follow Global"));
                let _ = sel.append_child(&opt);
            }
            for sh in CellShape::selectable_shapes() {
                let opt = document().create_element("option").unwrap();
                opt.set_attribute("value", sh.id_str()).ok();
                opt.set_text_content(Some(sh.label()));
                let _ = sel.append_child(&opt);
            }
        }
    }

    // Filter preset buttons
    if let Some(fp_wrap) = el("filter-presets-wrap") {
        fp_wrap.set_inner_html("");
        for fp in FilterPreset::all() {
            let btn = document().create_element("button").unwrap();
            btn.set_class_name("chip-btn");
            btn.set_attribute("type", "button").ok();
            btn.set_text_content(Some(fp.label()));
            let preset = *fp;
            let st_clone = state.clone();
            let cb = Closure::wrap(Box::new(move || {
                {
                    let mut st = st_clone.borrow_mut();
                    st.push_history();
                    if let Some(cid) = st.selected_cell_id.clone() {
                        if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                            cell.apply_preset(preset);
                        }
                    }
                }
                rebuild_photo_tray(&st_clone);
                sync_controls_from_state(&st_clone);
                render_stage(&st_clone);
            }) as Box<dyn FnMut()>);
            let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
            cb.forget();
            let _ = fp_wrap.append_child(&btn);
        }
    }

    // Pre-defined Title input & placement
    {
        let st_clone = state.clone();
        on_input("collage-title-input", move |val| {
            st_clone.borrow_mut().project.title.text = val;
            rebuild_collage_tabs(&st_clone);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("title-placement-select", move |val| {
            let mut st = st_clone.borrow_mut();
            st.push_history();
            st.project.title.placement = TitlePlacement::from_id(&val);
            drop(st);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("title-bar-color", move |val| {
            st_clone.borrow_mut().project.title.bar_color = val;
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("title-text-color", move |val| {
            st_clone.borrow_mut().project.title.text_color = val;
            render_stage(&st_clone);
        });
    }

    // Sort & Auto-Distribute Collages
    {
        let st_clone = state.clone();
        on_input("photo-sort-select", move |_| {
            sort_photo_order(&st_clone);
            rebuild_photo_tray(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_click("btn-auto-distribute", move || {
            auto_distribute_collages(&st_clone);
        });
    }

    // Export format / button
    {
        let st_clone = state.clone();
        on_input("export-format", move |_| render_stage(&st_clone));
    }
    {
        let st_clone = state.clone();
        on_click("btn-export", move || export_collage(&st_clone));
    }
    {
        let st_clone = state.clone();
        on_click("btn-export-all", move || export_all_collages(&st_clone));
    }
    {
        let st_clone = state.clone();
        on_click("btn-reset-project", move || reset_project(&st_clone));
    }

    // Undo / Redo
    {
        let st_clone = state.clone();
        on_click("btn-undo", move || {
            if st_clone.borrow_mut().undo() {
                sync_controls_from_state(&st_clone);
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_click("btn-redo", move || {
            if st_clone.borrow_mut().redo() {
                sync_controls_from_state(&st_clone);
                render_stage(&st_clone);
            }
        });
    }

    // Aspect Ratio
    {
        let st_clone = state.clone();
        on_input("aspect-select", move |val| {
            if let Some(p) = ASPECT_PRESETS.iter().find(|a| a.id == val) {
                let mut st = st_clone.borrow_mut();
                st.push_history();
                st.project.aspect_id = p.id.to_string();
                st.project.canvas_w = p.w;
                st.project.canvas_h = p.h;
                drop(st);
                render_stage(&st_clone);
            }
        });
    }

    // Geometry sliders
    {
        let st_clone = state.clone();
        on_input("gap-range", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                st_clone.borrow_mut().project.gap = v;
                set_text("gap-val", &format!("{v:.0}px"));
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_input("margin-range", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                st_clone.borrow_mut().project.margin = v;
                set_text("margin-val", &format!("{v:.0}px"));
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_input("radius-range", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                st_clone.borrow_mut().project.corner_radius = v;
                set_text("radius-val", &format!("{v:.0}px"));
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_input("border-range", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                st_clone.borrow_mut().project.border_width = v;
                set_text("border-val", &format!("{v:.0}px"));
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_input("border-color", move |val| {
            st_clone.borrow_mut().project.border_color = val;
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("shadow-range", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                st_clone.borrow_mut().project.shadow_blur = v;
                set_text("shadow-val", &format!("{v:.0}px"));
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_input("global-shape-select", move |val| {
            let mut st = st_clone.borrow_mut();
            st.push_history();
            st.project.global_shape = CellShape::from_id(&val);
            drop(st);
            render_stage(&st_clone);
        });
    }

    // Dynamic Split & Cell Actions
    {
        let st_clone = state.clone();
        on_click("btn-split-h", move || {
            let mut st = st_clone.borrow_mut();
            if let Some(cid) = st.selected_cell_id.clone() {
                st.push_history();
                if let Some(new_id) = st.project.layout.split_cell(&cid, SplitDir::Row) {
                    st.selected_cell_id = Some(new_id);
                }
            }
            drop(st);
            sync_controls_from_state(&st_clone);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_click("btn-split-v", move || {
            let mut st = st_clone.borrow_mut();
            if let Some(cid) = st.selected_cell_id.clone() {
                st.push_history();
                if let Some(new_id) = st.project.layout.split_cell(&cid, SplitDir::Col) {
                    st.selected_cell_id = Some(new_id);
                }
            }
            drop(st);
            sync_controls_from_state(&st_clone);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_click("btn-delete-cell", move || {
            let mut st = st_clone.borrow_mut();
            if let Some(cid) = st.selected_cell_id.clone() {
                st.push_history();
                if st.project.layout.remove_cell(&cid) {
                    st.selected_cell_id = st.project.layout.first_cell_id();
                } else {
                    show_toast("Cannot remove the last cell");
                }
            }
            drop(st);
            sync_controls_from_state(&st_clone);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_click("btn-swap-mode", move || {
            let mut st = st_clone.borrow_mut();
            st.swap_mode = !st.swap_mode;
            st.swap_source_cell_id = None;
            let active = st.swap_mode;
            drop(st);
            if let Some(btn) = el("btn-swap-mode") {
                if active {
                    let _ = btn.class_list().add_1("active");
                    show_toast("Swap mode: click cell A, then cell B");
                } else {
                    let _ = btn.class_list().remove_1("active");
                }
            }
        });
    }

    // Selected Cell Transform & Filters
    {
        let st_clone = state.clone();
        on_input("cell-shape-select", move |val| {
            let mut st = st_clone.borrow_mut();
            if let Some(cid) = st.selected_cell_id.clone() {
                st.push_history();
                if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                    cell.shape = CellShape::from_id(&val);
                }
            }
            drop(st);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("cell-zoom-range", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                let mut st = st_clone.borrow_mut();
                if let Some(cid) = st.selected_cell_id.clone() {
                    if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                        cell.zoom = v;
                    }
                }
                set_text("cell-zoom-val", &format!("{:.0}%", v * 100.0));
                drop(st);
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_input("cell-rotate-range", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                let mut st = st_clone.borrow_mut();
                if let Some(cid) = st.selected_cell_id.clone() {
                    if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                        cell.rotation = v;
                    }
                }
                set_text("cell-rotate-val", &format!("{v:.0}°"));
                drop(st);
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_click("btn-flip-x", move || {
            let mut st = st_clone.borrow_mut();
            if let Some(cid) = st.selected_cell_id.clone() {
                st.push_history();
                if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                    cell.flip_x = !cell.flip_x;
                }
            }
            drop(st);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_click("btn-flip-y", move || {
            let mut st = st_clone.borrow_mut();
            if let Some(cid) = st.selected_cell_id.clone() {
                st.push_history();
                if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                    cell.flip_y = !cell.flip_y;
                }
            }
            drop(st);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("filter-brightness", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                let mut st = st_clone.borrow_mut();
                if let Some(cid) = st.selected_cell_id.clone() {
                    if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                        cell.brightness = v;
                    }
                }
                drop(st);
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_input("filter-contrast", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                let mut st = st_clone.borrow_mut();
                if let Some(cid) = st.selected_cell_id.clone() {
                    if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                        cell.contrast = v;
                    }
                }
                drop(st);
                render_stage(&st_clone);
            }
        });
    }
    {
        let st_clone = state.clone();
        on_input("filter-saturate", move |val| {
            if let Ok(v) = val.parse::<f64>() {
                let mut st = st_clone.borrow_mut();
                if let Some(cid) = st.selected_cell_id.clone() {
                    if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                        cell.saturate = v;
                    }
                }
                drop(st);
                render_stage(&st_clone);
            }
        });
    }

    // Background controls
    {
        let st_clone = state.clone();
        on_input("bg-kind-select", move |val| {
            let mut st = st_clone.borrow_mut();
            st.push_history();
            st.project.background.kind = match val.as_str() {
                "gradient" => BgKind::Gradient,
                "pattern" => BgKind::Pattern,
                "blurred" => BgKind::BlurredPhoto,
                _ => BgKind::Solid,
            };
            drop(st);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("bg-color-1", move |val| {
            st_clone.borrow_mut().project.background.color1 = val;
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("bg-color-2", move |val| {
            st_clone.borrow_mut().project.background.color2 = val;
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_input("bg-pattern-select", move |val| {
            st_clone.borrow_mut().project.background.pattern = PatternKind::from_id(&val);
            render_stage(&st_clone);
        });
    }

    // Text & Sticker Overlays
    {
        let st_clone = state.clone();
        on_click("btn-add-text", move || {
            let text_val = input_el("new-text-input")
                .map(|i| i.value())
                .unwrap_or_default();
            let content = if text_val.trim().is_empty() {
                "New Caption".to_string()
            } else {
                text_val.trim().to_string()
            };
            let mut st = st_clone.borrow_mut();
            st.push_history();
            let mut t = TextOverlay::new(&content);
            if let Some(c) = input_el("new-text-color") {
                t.color = c.value();
            }
            st.selected_text_id = Some(t.id.clone());
            st.selected_sticker_id = None;
            st.project.texts.push(t);
            drop(st);
            render_stage(&st_clone);
        });
    }
    {
        let st_clone = state.clone();
        on_click("btn-delete-overlay", move || {
            let mut st = st_clone.borrow_mut();
            if let Some(tid) = st.selected_text_id.take() {
                st.push_history();
                st.project.texts.retain(|t| t.id != tid);
            } else if let Some(sid) = st.selected_sticker_id.take() {
                st.push_history();
                st.project.stickers.retain(|s| s.id != sid);
            }
            drop(st);
            render_stage(&st_clone);
        });
    }

    // Built-in vector stickers
    let sticker_buttons = [
        ("stk-star", StickerKind::Star, "Star"),
        ("stk-heart", StickerKind::Heart, "Heart"),
        ("stk-tape", StickerKind::Tape, "Tape"),
        ("stk-pin", StickerKind::Pin, "Pin"),
        ("stk-sparkle", StickerKind::Sparkle, "Sparkle"),
        ("stk-date", StickerKind::DateStamp, "2026"),
    ];
    for (btn_id, kind, label) in sticker_buttons {
        let st_clone = state.clone();
        on_click(btn_id, move || {
            let mut st = st_clone.borrow_mut();
            st.push_history();
            let s = StickerOverlay::new(kind.clone(), label);
            st.selected_sticker_id = Some(s.id.clone());
            st.selected_text_id = None;
            st.project.stickers.push(s);
            drop(st);
            render_stage(&st_clone);
        });
    }

    // Save custom preset
    {
        let st_clone = state.clone();
        on_click("btn-save-preset", move || {
            let name = input_el("preset-name-input")
                .map(|i| i.value().trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Custom Preset".to_string());
            {
                let mut st = st_clone.borrow_mut();
                let preset = SavedPreset {
                    id: next_uid("preset"),
                    name,
                    project: st.project.clone(),
                };
                st.presets.insert(0, preset);
                st.save_presets();
            }
            rebuild_presets_list(&st_clone);
            show_toast("Preset saved locally");
        });
    }

    // Photo & Logo file inputs
    if let Some(file_inp) = el("photo-upload-input") {
        let st_clone = state.clone();
        let cb = Closure::wrap(Box::new(move |_ev: Event| {
            if let Some(inp) = input_el("photo-upload-input") {
                if let Some(files) = inp.files() {
                    for i in 0..files.length() {
                        if let Some(f) = files.get(i) {
                            ingest_file(&st_clone, f, false);
                        }
                    }
                }
                inp.set_value("");
            }
        }) as Box<dyn FnMut(Event)>);
        let _ = file_inp.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    if let Some(logo_inp) = el("logo-upload-input") {
        let st_clone = state.clone();
        let cb = Closure::wrap(Box::new(move |_ev: Event| {
            if let Some(inp) = input_el("logo-upload-input") {
                if let Some(files) = inp.files() {
                    if let Some(f) = files.get(0) {
                        ingest_file(&st_clone, f, true);
                    }
                }
                inp.set_value("");
            }
        }) as Box<dyn FnMut(Event)>);
        let _ = logo_inp.add_event_listener_with_callback("change", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Drag & drop onto stage
    if let Some(stage) = el("stage-dropzone") {
        let over_cb = Closure::wrap(Box::new(move |ev: DragEvent| {
            ev.prevent_default();
        }) as Box<dyn FnMut(DragEvent)>);
        let _ = stage.add_event_listener_with_callback("dragover", over_cb.as_ref().unchecked_ref());
        over_cb.forget();

        let st_clone = state.clone();
        let drop_cb = Closure::wrap(Box::new(move |ev: DragEvent| {
            ev.prevent_default();
            if let Some(dt) = ev.data_transfer() {
                if let Ok(pid) = dt.get_data("text/x-kolase-photo") {
                    if !pid.is_empty() {
                        if let Some(canvas) =
                            el("collage-canvas").and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
                        {
                            let (px, py) =
                                canvas_coords(&canvas, ev.client_x() as f64, ev.client_y() as f64);
                            let mut st = st_clone.borrow_mut();
                            let target_cid = st
                                .last_layout
                                .as_ref()
                                .and_then(|l| l.cells.iter().find(|c| c.rect.contains(px, py)))
                                .map(|c| c.id.clone());
                            if let Some(cid) = target_cid {
                                st.push_history();
                                if let Some(cell) = st.project.layout.find_cell_mut(&cid) {
                                    cell.photo_id = Some(pid);
                                    cell.reset_transform();
                                }
                                st.selected_cell_id = Some(cid);
                                drop(st);
                                rebuild_photo_tray(&st_clone);
                                sync_controls_from_state(&st_clone);
                                render_stage(&st_clone);
                                return;
                            }
                        }
                    }
                }
                if let Some(files) = dt.files() {
                    for i in 0..files.length() {
                        if let Some(f) = files.get(i) {
                            ingest_file(&st_clone, f, false);
                        }
                    }
                }
            }
        }) as Box<dyn FnMut(DragEvent)>);
        let _ = stage.add_event_listener_with_callback("drop", drop_cb.as_ref().unchecked_ref());
        drop_cb.forget();
    }

    // Clipboard paste (Ctrl+V)
    {
        let st_clone = state.clone();
        let cb = Closure::wrap(Box::new(move |ev: ClipboardEvent| {
            if let Some(dt) = ev.clipboard_data() {
                let items = dt.items();
                for i in 0..items.length() {
                    if let Some(item) = items.get(i) {
                        if item.kind() == "file" {
                            if let Ok(Some(file)) = item.get_as_file() {
                                ingest_file(&st_clone, file, false);
                            }
                        }
                    }
                }
            }
        }) as Box<dyn FnMut(ClipboardEvent)>);
        let _ = window().add_event_listener_with_callback("paste", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Keyboard shortcuts (Ctrl+Z, Ctrl+Y, Delete overlay)
    {
        let st_clone = state.clone();
        let cb = Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            if (ev.ctrl_key() || ev.meta_key()) && ev.key().eq_ignore_ascii_case("z") {
                ev.prevent_default();
                if st_clone.borrow_mut().undo() {
                    sync_controls_from_state(&st_clone);
                    render_stage(&st_clone);
                }
            } else if (ev.ctrl_key() || ev.meta_key()) && ev.key().eq_ignore_ascii_case("y") {
                ev.prevent_default();
                if st_clone.borrow_mut().redo() {
                    sync_controls_from_state(&st_clone);
                    render_stage(&st_clone);
                }
            }
        }) as Box<dyn FnMut(KeyboardEvent)>);
        let _ = window().add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Tab switching
    if let Ok(tabs) = document().query_selector_all(".tab-btn") {
        for i in 0..tabs.length() {
            if let Some(tab_node) = tabs.get(i) {
                if let Ok(tab_el) = tab_node.dyn_into::<Element>() {
                    let tab_el_clone = tab_el.clone();
                    let cb = Closure::wrap(Box::new(move || {
                        let target_id = tab_el_clone.get_attribute("data-tab").unwrap_or_default();
                        if let Ok(all_tabs) = document().query_selector_all(".tab-btn") {
                            for j in 0..all_tabs.length() {
                                if let Some(Ok(t)) = all_tabs.get(j).map(|n| n.dyn_into::<Element>()) {
                                    let _ = t.class_list().remove_1("active");
                                }
                            }
                        }
                        if let Ok(all_panels) = document().query_selector_all(".tab-panel") {
                            for j in 0..all_panels.length() {
                                if let Some(Ok(p)) = all_panels.get(j).map(|n| n.dyn_into::<Element>()) {
                                    let _ = p.class_list().remove_1("active");
                                }
                            }
                        }
                        let _ = tab_el_clone.class_list().add_1("active");
                        if let Some(panel) = el(&target_id) {
                            let _ = panel.class_list().add_1("active");
                        }
                    }) as Box<dyn FnMut()>);
                    let _ = tab_el.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
                    cb.forget();
                }
            }
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let state = Rc::new(RefCell::new(AppState::new()));
    wire_ui_controls(&state);
    wire_canvas_interactions(&state);
    rebuild_collage_tabs(&state);
    rebuild_template_gallery(&state);
    rebuild_photo_tray(&state);
    rebuild_presets_list(&state);
    sync_controls_from_state(&state);
    render_stage(&state);
    Ok(())
}

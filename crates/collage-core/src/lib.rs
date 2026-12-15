use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(100);

pub fn next_uid(prefix: &str) -> String {
    let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}_{n}")
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SplitDir {
    /// Horizontal sequence of columns (left-to-right), separated by vertical dividers.
    Row,
    /// Vertical sequence of rows (top-to-bottom), separated by horizontal dividers.
    Col,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CellShape {
    Inherit,
    Rect,
    Circle,
    Arch,
    Pill,
    Polaroid,
    Hexagon,
    Diamond,
    Heart,
    Star,
}

impl CellShape {
    pub fn resolve(self, global: CellShape) -> CellShape {
        match self {
            CellShape::Inherit => match global {
                CellShape::Inherit => CellShape::Rect,
                other => other,
            },
            other => other,
        }
    }

    pub fn id_str(self) -> &'static str {
        match self {
            CellShape::Inherit => "inherit",
            CellShape::Rect => "rect",
            CellShape::Circle => "circle",
            CellShape::Arch => "arch",
            CellShape::Pill => "pill",
            CellShape::Polaroid => "polaroid",
            CellShape::Hexagon => "hexagon",
            CellShape::Diamond => "diamond",
            CellShape::Heart => "heart",
            CellShape::Star => "star",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s {
            "rect" => CellShape::Rect,
            "circle" => CellShape::Circle,
            "arch" => CellShape::Arch,
            "pill" => CellShape::Pill,
            "polaroid" => CellShape::Polaroid,
            "hexagon" => CellShape::Hexagon,
            "diamond" => CellShape::Diamond,
            "heart" => CellShape::Heart,
            "star" => CellShape::Star,
            _ => CellShape::Inherit,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CellShape::Inherit => "Follow Global",
            CellShape::Rect => "Rectangle",
            CellShape::Circle => "Circle",
            CellShape::Arch => "Arch",
            CellShape::Pill => "Pill",
            CellShape::Polaroid => "Polaroid",
            CellShape::Hexagon => "Hexagon",
            CellShape::Diamond => "Diamond",
            CellShape::Heart => "Heart",
            CellShape::Star => "Star",
        }
    }

    pub fn selectable_shapes() -> &'static [CellShape] {
        &[
            CellShape::Rect,
            CellShape::Circle,
            CellShape::Arch,
            CellShape::Pill,
            CellShape::Polaroid,
            CellShape::Hexagon,
            CellShape::Diamond,
            CellShape::Heart,
            CellShape::Star,
        ]
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FilterPreset {
    None,
    Vivid,
    Warm,
    Cool,
    Bw,
    Noir,
    Vintage,
    Fade,
}

impl FilterPreset {
    pub fn id_str(self) -> &'static str {
        match self {
            FilterPreset::None => "none",
            FilterPreset::Vivid => "vivid",
            FilterPreset::Warm => "warm",
            FilterPreset::Cool => "cool",
            FilterPreset::Bw => "bw",
            FilterPreset::Noir => "noir",
            FilterPreset::Vintage => "vintage",
            FilterPreset::Fade => "fade",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s {
            "vivid" => FilterPreset::Vivid,
            "warm" => FilterPreset::Warm,
            "cool" => FilterPreset::Cool,
            "bw" => FilterPreset::Bw,
            "noir" => FilterPreset::Noir,
            "vintage" => FilterPreset::Vintage,
            "fade" => FilterPreset::Fade,
            _ => FilterPreset::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FilterPreset::None => "Original",
            FilterPreset::Vivid => "Vivid",
            FilterPreset::Warm => "Warm Sun",
            FilterPreset::Cool => "Cool Slate",
            FilterPreset::Bw => "B&W",
            FilterPreset::Noir => "High Noir",
            FilterPreset::Vintage => "Vintage",
            FilterPreset::Fade => "Matte Fade",
        }
    }

    pub fn all() -> &'static [FilterPreset] {
        &[
            FilterPreset::None,
            FilterPreset::Vivid,
            FilterPreset::Warm,
            FilterPreset::Cool,
            FilterPreset::Bw,
            FilterPreset::Noir,
            FilterPreset::Vintage,
            FilterPreset::Fade,
        ]
    }

    pub fn values(self) -> (f64, f64, f64, f64, f64) {
        // (brightness, contrast, saturate, sepia, grayscale)
        match self {
            FilterPreset::None => (100.0, 100.0, 100.0, 0.0, 0.0),
            FilterPreset::Vivid => (104.0, 114.0, 138.0, 0.0, 0.0),
            FilterPreset::Warm => (105.0, 104.0, 118.0, 26.0, 0.0),
            FilterPreset::Cool => (102.0, 108.0, 92.0, 0.0, 10.0),
            FilterPreset::Bw => (102.0, 112.0, 0.0, 0.0, 100.0),
            FilterPreset::Noir => (95.0, 142.0, 0.0, 0.0, 100.0),
            FilterPreset::Vintage => (103.0, 94.0, 85.0, 42.0, 8.0),
            FilterPreset::Fade => (108.0, 84.0, 88.0, 12.0, 0.0),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CellData {
    pub id: String,
    pub photo_id: Option<String>,
    pub shape: CellShape,
    pub zoom: f64,
    pub pan_x: f64,
    pub pan_y: f64,
    pub rotation: f64,
    pub flip_x: bool,
    pub flip_y: bool,
    pub filter_preset: FilterPreset,
    pub brightness: f64,
    pub contrast: f64,
    pub saturate: f64,
    pub sepia: f64,
    pub grayscale: f64,
}

impl Default for CellData {
    fn default() -> Self {
        Self::new(CellShape::Inherit)
    }
}

impl CellData {
    pub fn new(shape: CellShape) -> Self {
        Self {
            id: next_uid("cell"),
            photo_id: None,
            shape,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            filter_preset: FilterPreset::None,
            brightness: 100.0,
            contrast: 100.0,
            saturate: 100.0,
            sepia: 0.0,
            grayscale: 0.0,
        }
    }

    pub fn apply_preset(&mut self, preset: FilterPreset) {
        self.filter_preset = preset;
        let (b, c, sat, sep, gray) = preset.values();
        self.brightness = b;
        self.contrast = c;
        self.saturate = sat;
        self.sepia = sep;
        self.grayscale = gray;
    }

    pub fn reset_transform(&mut self) {
        self.zoom = 1.0;
        self.pan_x = 0.0;
        self.pan_y = 0.0;
        self.rotation = 0.0;
        self.flip_x = false;
        self.flip_y = false;
    }

    pub fn css_filter_string(&self) -> String {
        let is_default = (self.brightness - 100.0).abs() < 0.1
            && (self.contrast - 100.0).abs() < 0.1
            && (self.saturate - 100.0).abs() < 0.1
            && self.sepia.abs() < 0.1
            && self.grayscale.abs() < 0.1;
        if is_default {
            "none".to_string()
        } else {
            format!(
                "brightness({:.0}%) contrast({:.0}%) saturate({:.0}%) sepia({:.0}%) grayscale({:.0}%)",
                self.brightness, self.contrast, self.saturate, self.sepia, self.grayscale
            )
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone)]
pub struct CellLayout {
    pub id: String,
    pub cell: CellData,
    pub rect: Rect,
}

#[derive(Debug, Clone)]
pub struct DividerLayout {
    pub split_id: String,
    pub index: usize,
    pub dir: SplitDir,
    pub center: f64,
    pub rect: Rect,
    pub avail_span: f64,
    pub total_weight: f64,
}

#[derive(Debug, Clone)]
pub struct ComputedLayout {
    pub cells: Vec<CellLayout>,
    pub dividers: Vec<DividerLayout>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LayoutNode {
    Cell(CellData),
    Split {
        id: String,
        dir: SplitDir,
        weights: Vec<f64>,
        children: Vec<LayoutNode>,
    },
}

impl LayoutNode {
    pub fn cell(shape: CellShape) -> Self {
        LayoutNode::Cell(CellData::new(shape))
    }

    pub fn split(dir: SplitDir, weights: Vec<f64>, children: Vec<LayoutNode>) -> Self {
        let normalized_weights = if weights.len() == children.len() {
            weights
        } else {
            vec![1.0; children.len()]
        };
        LayoutNode::Split {
            id: next_uid("split"),
            dir,
            weights: normalized_weights,
            children,
        }
    }

    pub fn clone_fresh_ids(&self, keep_photos: bool) -> Self {
        match self {
            LayoutNode::Cell(c) => {
                let mut copy = c.clone();
                copy.id = next_uid("cell");
                if !keep_photos {
                    copy.photo_id = None;
                }
                LayoutNode::Cell(copy)
            }
            LayoutNode::Split {
                dir,
                weights,
                children,
                ..
            } => LayoutNode::Split {
                id: next_uid("split"),
                dir: *dir,
                weights: weights.clone(),
                children: children
                    .iter()
                    .map(|ch| ch.clone_fresh_ids(keep_photos))
                    .collect(),
            },
        }
    }

    pub fn cell_count(&self) -> usize {
        match self {
            LayoutNode::Cell(_) => 1,
            LayoutNode::Split { children, .. } => children.iter().map(|c| c.cell_count()).sum(),
        }
    }

    pub fn collect_cells<'a>(&'a self, out: &mut Vec<&'a CellData>) {
        match self {
            LayoutNode::Cell(c) => out.push(c),
            LayoutNode::Split { children, .. } => {
                for ch in children {
                    ch.collect_cells(out);
                }
            }
        }
    }

    pub fn collect_cells_mut<'a>(&'a mut self, out: &mut Vec<&'a mut CellData>) {
        match self {
            LayoutNode::Cell(c) => out.push(c),
            LayoutNode::Split { children, .. } => {
                for ch in children {
                    ch.collect_cells_mut(out);
                }
            }
        }
    }

    pub fn first_cell_id(&self) -> Option<String> {
        match self {
            LayoutNode::Cell(c) => Some(c.id.clone()),
            LayoutNode::Split { children, .. } => children.first().and_then(|c| c.first_cell_id()),
        }
    }

    pub fn find_cell(&self, target_id: &str) -> Option<&CellData> {
        match self {
            LayoutNode::Cell(c) if c.id == target_id => Some(c),
            LayoutNode::Cell(_) => None,
            LayoutNode::Split { children, .. } => {
                children.iter().find_map(|ch| ch.find_cell(target_id))
            }
        }
    }

    pub fn find_cell_mut(&mut self, target_id: &str) -> Option<&mut CellData> {
        match self {
            LayoutNode::Cell(c) if c.id == target_id => Some(c),
            LayoutNode::Cell(_) => None,
            LayoutNode::Split { children, .. } => {
                children.iter_mut().find_map(|ch| ch.find_cell_mut(target_id))
            }
        }
    }

    pub fn find_split_weights(&self, split_id: &str) -> Option<&[f64]> {
        match self {
            LayoutNode::Cell(_) => None,
            LayoutNode::Split {
                id,
                weights,
                children,
                ..
            } => {
                if id == split_id {
                    Some(weights.as_slice())
                } else {
                    children
                        .iter()
                        .find_map(|ch| ch.find_split_weights(split_id))
                }
            }
        }
    }

    pub fn swap_cells(&mut self, id_a: &str, id_b: &str) -> bool {
        if id_a == id_b {
            return false;
        }
        let a_copy = match self.find_cell(id_a) {
            Some(c) => c.clone(),
            None => return false,
        };
        let b_copy = match self.find_cell(id_b) {
            Some(c) => c.clone(),
            None => return false,
        };
        if let Some(a) = self.find_cell_mut(id_a) {
            a.photo_id = b_copy.photo_id;
            a.zoom = b_copy.zoom;
            a.pan_x = b_copy.pan_x;
            a.pan_y = b_copy.pan_y;
            a.rotation = b_copy.rotation;
            a.flip_x = b_copy.flip_x;
            a.flip_y = b_copy.flip_y;
            a.filter_preset = b_copy.filter_preset;
            a.brightness = b_copy.brightness;
            a.contrast = b_copy.contrast;
            a.saturate = b_copy.saturate;
            a.sepia = b_copy.sepia;
            a.grayscale = b_copy.grayscale;
        }
        if let Some(b) = self.find_cell_mut(id_b) {
            b.photo_id = a_copy.photo_id;
            b.zoom = a_copy.zoom;
            b.pan_x = a_copy.pan_x;
            b.pan_y = a_copy.pan_y;
            b.rotation = a_copy.rotation;
            b.flip_x = a_copy.flip_x;
            b.flip_y = a_copy.flip_y;
            b.filter_preset = a_copy.filter_preset;
            b.brightness = a_copy.brightness;
            b.contrast = a_copy.contrast;
            b.saturate = a_copy.saturate;
            b.sepia = a_copy.sepia;
            b.grayscale = a_copy.grayscale;
        }
        true
    }

    pub fn assigned_photo_ids(&self) -> Vec<String> {
        let mut cells = Vec::new();
        self.collect_cells(&mut cells);
        cells
            .into_iter()
            .filter_map(|c| c.photo_id.clone())
            .collect()
    }

    pub fn fill_photos(&mut self, photo_ids: &[String], overwrite_existing: bool) {
        let mut cells = Vec::new();
        self.collect_cells_mut(&mut cells);
        if overwrite_existing {
            for (idx, cell) in cells.into_iter().enumerate() {
                cell.photo_id = photo_ids.get(idx).cloned();
                cell.reset_transform();
            }
        } else {
            let already_used: Vec<String> = cells
                .iter()
                .filter_map(|c| c.photo_id.clone())
                .collect();
            let mut unused_iter = photo_ids
                .iter()
                .filter(|id| !already_used.contains(id))
                .chain(photo_ids.iter());
            for cell in cells.into_iter() {
                if cell.photo_id.is_none() {
                    if let Some(pid) = unused_iter.next() {
                        cell.photo_id = Some(pid.clone());
                        cell.reset_transform();
                    }
                }
            }
        }
    }

    pub fn compute_layout(&self, bounds: Rect, gap: f64) -> ComputedLayout {
        let mut cells = Vec::new();
        let mut dividers = Vec::new();
        Self::walk_layout(self, bounds, gap, &mut cells, &mut dividers);
        ComputedLayout { cells, dividers }
    }

    fn walk_layout(
        node: &LayoutNode,
        rect: Rect,
        gap: f64,
        cells: &mut Vec<CellLayout>,
        dividers: &mut Vec<DividerLayout>,
    ) {
        match node {
            LayoutNode::Cell(c) => {
                cells.push(CellLayout {
                    id: c.id.clone(),
                    cell: c.clone(),
                    rect: Rect {
                        x: rect.x,
                        y: rect.y,
                        w: rect.w.max(0.0),
                        h: rect.h.max(0.0),
                    },
                });
            }
            LayoutNode::Split {
                id,
                dir,
                weights,
                children,
            } => {
                let n = children.len();
                if n == 0 {
                    return;
                }
                if n == 1 {
                    Self::walk_layout(&children[0], rect, gap, cells, dividers);
                    return;
                }

                let is_row = *dir == SplitDir::Row;
                let total_gap = gap * ((n - 1) as f64);
                let avail = ((if is_row { rect.w } else { rect.h }) - total_gap).max(0.0);
                let total_weight: f64 = (0..n)
                    .map(|i| weights.get(i).copied().unwrap_or(1.0).max(0.001))
                    .sum();
                let safe_total = if total_weight > 0.0 {
                    total_weight
                } else {
                    n as f64
                };

                let mut cursor = if is_row { rect.x } else { rect.y };
                for (i, child) in children.iter().enumerate() {
                    let w_i = weights.get(i).copied().unwrap_or(1.0).max(0.001);
                    let span = avail * (w_i / safe_total);
                    let child_rect = if is_row {
                        Rect {
                            x: cursor,
                            y: rect.y,
                            w: span,
                            h: rect.h,
                        }
                    } else {
                        Rect {
                            x: rect.x,
                            y: cursor,
                            w: rect.w,
                            h: span,
                        }
                    };

                    Self::walk_layout(child, child_rect, gap, cells, dividers);

                    if i < n - 1 {
                        let center = cursor + span + gap * 0.5;
                        let div_rect = if is_row {
                            Rect {
                                x: cursor + span,
                                y: rect.y,
                                w: gap,
                                h: rect.h,
                            }
                        } else {
                            Rect {
                                x: rect.x,
                                y: cursor + span,
                                w: rect.w,
                                h: gap,
                            }
                        };
                        dividers.push(DividerLayout {
                            split_id: id.clone(),
                            index: i,
                            dir: *dir,
                            center,
                            rect: div_rect,
                            avail_span: avail,
                            total_weight: safe_total,
                        });
                    }
                    cursor += span + gap;
                }
            }
        }
    }

    pub fn resize_divider(
        &mut self,
        target_split_id: &str,
        index: usize,
        start_w0: f64,
        start_w1: f64,
        delta_px: f64,
        avail_span: f64,
        total_weight: f64,
    ) -> bool {
        if avail_span <= 1.0 {
            return false;
        }
        match self {
            LayoutNode::Cell(_) => false,
            LayoutNode::Split {
                id,
                weights,
                children,
                ..
            } => {
                if id == target_split_id {
                    if index + 1 >= weights.len() {
                        return false;
                    }
                    let pair_sum = (start_w0 + start_w1).max(0.01);
                    let min_w = (pair_sum * 0.18).min(total_weight * 0.07).max(0.005);
                    let delta_w = (delta_px / avail_span) * total_weight;
                    let next_w0 = (start_w0 + delta_w).clamp(min_w, (pair_sum - min_w).max(min_w));
                    let next_w1 = (pair_sum - next_w0).max(min_w);
                    weights[index] = next_w0;
                    weights[index + 1] = next_w1;
                    true
                } else {
                    for ch in children {
                        if ch.resize_divider(
                            target_split_id,
                            index,
                            start_w0,
                            start_w1,
                            delta_px,
                            avail_span,
                            total_weight,
                        ) {
                            return true;
                        }
                    }
                    false
                }
            }
        }
    }

    pub fn equalize_divider(&mut self, target_split_id: &str, index: usize) -> bool {
        match self {
            LayoutNode::Cell(_) => false,
            LayoutNode::Split {
                id,
                weights,
                children,
                ..
            } => {
                if id == target_split_id {
                    if index + 1 >= weights.len() {
                        return false;
                    }
                    let avg = (weights[index] + weights[index + 1]) * 0.5;
                    weights[index] = avg;
                    weights[index + 1] = avg;
                    true
                } else {
                    children
                        .iter_mut()
                        .any(|ch| ch.equalize_divider(target_split_id, index))
                }
            }
        }
    }

    pub fn split_cell(&mut self, target_cell_id: &str, split_dir: SplitDir) -> Option<String> {
        let new_cell = CellData::default();
        let new_id = new_cell.id.clone();
        if Self::split_cell_inner(self, target_cell_id, split_dir, new_cell) {
            Some(new_id)
        } else {
            None
        }
    }

    fn split_cell_inner(
        node: &mut LayoutNode,
        target_cell_id: &str,
        split_dir: SplitDir,
        mut fresh_cell: CellData,
    ) -> bool {
        match node {
            LayoutNode::Cell(existing) => {
                if existing.id == target_cell_id {
                    fresh_cell.shape = existing.shape;
                    let old_clone = existing.clone();
                    *node = LayoutNode::split(
                        split_dir,
                        vec![1.0, 1.0],
                        vec![LayoutNode::Cell(old_clone), LayoutNode::Cell(fresh_cell)],
                    );
                    true
                } else {
                    false
                }
            }
            LayoutNode::Split {
                dir,
                weights,
                children,
                ..
            } => {
                if *dir == split_dir {
                    if let Some(pos) = children.iter().position(
                        |ch| matches!(ch, LayoutNode::Cell(c) if c.id == target_cell_id),
                    ) {
                        if let LayoutNode::Cell(existing) = &children[pos] {
                            fresh_cell.shape = existing.shape;
                        }
                        let half = weights.get(pos).copied().unwrap_or(1.0) * 0.5;
                        weights[pos] = half;
                        weights.insert(pos + 1, half);
                        children.insert(pos + 1, LayoutNode::Cell(fresh_cell));
                        return true;
                    }
                }
                for ch in children.iter_mut() {
                    if Self::split_cell_inner(ch, target_cell_id, split_dir, fresh_cell.clone()) {
                        return true;
                    }
                }
                false
            }
        }
    }

    pub fn remove_cell(&mut self, target_cell_id: &str) -> bool {
        if self.cell_count() <= 1 {
            return false;
        }
        if let Some(pruned) = Self::prune_cell(self.clone(), target_cell_id) {
            let before = self.cell_count();
            *self = pruned;
            self.cell_count() < before
        } else {
            false
        }
    }

    fn prune_cell(node: LayoutNode, target_cell_id: &str) -> Option<LayoutNode> {
        match node {
            LayoutNode::Cell(c) => {
                if c.id == target_cell_id {
                    None
                } else {
                    Some(LayoutNode::Cell(c))
                }
            }
            LayoutNode::Split {
                id,
                dir,
                weights,
                children,
            } => {
                let mut kept_children = Vec::new();
                let mut kept_weights = Vec::new();
                for (idx, ch) in children.into_iter().enumerate() {
                    let w = weights.get(idx).copied().unwrap_or(1.0);
                    if let Some(k) = Self::prune_cell(ch, target_cell_id) {
                        kept_children.push(k);
                        kept_weights.push(w);
                    }
                }
                match kept_children.len() {
                    0 => None,
                    1 => kept_children.into_iter().next(),
                    _ => Some(LayoutNode::Split {
                        id,
                        dir,
                        weights: kept_weights,
                        children: kept_children,
                    }),
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TitlePlacement {
    Off,
    TopHeader,
    BottomFooter,
    FloatingBadge,
}

impl TitlePlacement {
    pub fn id_str(self) -> &'static str {
        match self {
            TitlePlacement::Off => "off",
            TitlePlacement::TopHeader => "top_header",
            TitlePlacement::BottomFooter => "bottom_footer",
            TitlePlacement::FloatingBadge => "floating_badge",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s {
            "top_header" => TitlePlacement::TopHeader,
            "bottom_footer" => TitlePlacement::BottomFooter,
            "floating_badge" => TitlePlacement::FloatingBadge,
            _ => TitlePlacement::Off,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TitleConfig {
    /// Pre-defined collage title used both as the saved image filename and optional rendered banner.
    pub text: String,
    pub placement: TitlePlacement,
    pub font_family: String,
    pub font_size: f64,
    pub text_color: String,
    pub bar_color: String,
    pub bar_opacity: f64,
}

impl Default for TitleConfig {
    fn default() -> Self {
        Self {
            text: "My Photo Collage".to_string(),
            placement: TitlePlacement::Off,
            font_family: "Plus Jakarta Sans, sans-serif".to_string(),
            font_size: 42.0,
            text_color: "#181A1F".to_string(),
            bar_color: "#FFFFFF".to_string(),
            bar_opacity: 0.92,
        }
    }
}

pub fn compute_stage_regions(
    canvas_w: f64,
    canvas_h: f64,
    margin: f64,
    title: &TitleConfig,
) -> (Rect, Option<Rect>) {
    let has_text = !title.text.trim().is_empty();
    if !has_text || title.placement == TitlePlacement::Off {
        let grid = Rect {
            x: margin,
            y: margin,
            w: (canvas_w - margin * 2.0).max(40.0),
            h: (canvas_h - margin * 2.0).max(40.0),
        };
        return (grid, None);
    }

    let band_h = (title.font_size * 1.9).clamp(56.0, canvas_h * 0.22);
    match title.placement {
        TitlePlacement::TopHeader => {
            let title_rect = Rect {
                x: margin,
                y: margin,
                w: (canvas_w - margin * 2.0).max(40.0),
                h: band_h,
            };
            let grid_y = margin + band_h + (margin * 0.5).max(12.0);
            let grid = Rect {
                x: margin,
                y: grid_y,
                w: (canvas_w - margin * 2.0).max(40.0),
                h: (canvas_h - grid_y - margin).max(40.0),
            };
            (grid, Some(title_rect))
        }
        TitlePlacement::BottomFooter => {
            let gap_band = (margin * 0.5).max(12.0);
            let title_y = (canvas_h - margin - band_h).max(margin);
            let title_rect = Rect {
                x: margin,
                y: title_y,
                w: (canvas_w - margin * 2.0).max(40.0),
                h: band_h,
            };
            let grid = Rect {
                x: margin,
                y: margin,
                w: (canvas_w - margin * 2.0).max(40.0),
                h: (title_y - gap_band - margin).max(40.0),
            };
            (grid, Some(title_rect))
        }
        TitlePlacement::FloatingBadge => {
            let grid = Rect {
                x: margin,
                y: margin,
                w: (canvas_w - margin * 2.0).max(40.0),
                h: (canvas_h - margin * 2.0).max(40.0),
            };
            let badge_w = (canvas_w * 0.62).clamp(240.0, (canvas_w - margin * 2.0).max(120.0));
            let title_rect = Rect {
                x: (canvas_w - badge_w) * 0.5,
                y: (canvas_h - margin - band_h - 18.0).max(margin + 12.0),
                w: badge_w,
                h: band_h,
            };
            (grid, Some(title_rect))
        }
        TitlePlacement::Off => unreachable!(),
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BgKind {
    Solid,
    Gradient,
    Pattern,
    BlurredPhoto,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PatternKind {
    Dots,
    Grid,
    Diagonal,
    Checker,
}

impl PatternKind {
    pub fn id_str(self) -> &'static str {
        match self {
            PatternKind::Dots => "dots",
            PatternKind::Grid => "grid",
            PatternKind::Diagonal => "diagonal",
            PatternKind::Checker => "checker",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s {
            "grid" => PatternKind::Grid,
            "diagonal" => PatternKind::Diagonal,
            "checker" => PatternKind::Checker,
            _ => PatternKind::Dots,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BackgroundConfig {
    pub kind: BgKind,
    pub color1: String,
    pub color2: String,
    pub angle_deg: f64,
    pub pattern: PatternKind,
    pub blur_photo_id: Option<String>,
    pub blur_px: f64,
    pub dim_opacity: f64,
}

impl Default for BackgroundConfig {
    fn default() -> Self {
        Self {
            kind: BgKind::Solid,
            color1: "#FFFFFF".to_string(),
            color2: "#E2E8F0".to_string(),
            angle_deg: 135.0,
            pattern: PatternKind::Dots,
            blur_photo_id: None,
            blur_px: 28.0,
            dim_opacity: 0.18,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TextOverlay {
    pub id: String,
    pub text: String,
    pub x: f64, // normalized 0..1 across canvas width
    pub y: f64, // normalized 0..1 across canvas height
    pub font_family: String,
    pub font_size: f64,
    pub bold: bool,
    pub italic: bool,
    pub color: String,
    pub bg_color: String,
    pub bg_opacity: f64,
    pub stroke_color: String,
    pub stroke_width: f64,
    pub rotation_deg: f64,
}

impl TextOverlay {
    pub fn new(text: &str) -> Self {
        Self {
            id: next_uid("txt"),
            text: text.to_string(),
            x: 0.5,
            y: 0.5,
            font_family: "Plus Jakarta Sans, sans-serif".to_string(),
            font_size: 48.0,
            bold: true,
            italic: false,
            color: "#FFFFFF".to_string(),
            bg_color: "#181A1F".to_string(),
            bg_opacity: 0.72,
            stroke_color: "#000000".to_string(),
            stroke_width: 0.0,
            rotation_deg: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StickerKind {
    Star,
    Heart,
    Tape,
    Pin,
    Sparkle,
    CameraBadge,
    DateStamp,
    CustomLogo { asset_id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StickerOverlay {
    pub id: String,
    pub kind: StickerKind,
    pub label: String,
    pub x: f64, // normalized 0..1
    pub y: f64, // normalized 0..1
    pub size: f64,
    pub rotation_deg: f64,
    pub opacity: f64,
}

impl StickerOverlay {
    pub fn new(kind: StickerKind, label: &str) -> Self {
        Self {
            id: next_uid("stk"),
            kind,
            label: label.to_string(),
            x: 0.5,
            y: 0.5,
            size: 110.0,
            rotation_deg: 0.0,
            opacity: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CollageProject {
    pub title: TitleConfig,
    pub aspect_id: String,
    pub canvas_w: u32,
    pub canvas_h: u32,
    pub gap: f64,
    pub margin: f64,
    pub corner_radius: f64,
    pub global_shape: CellShape,
    pub border_width: f64,
    pub border_color: String,
    pub shadow_blur: f64,
    pub sync_aligned_dividers: bool,
    pub background: BackgroundConfig,
    pub layout: LayoutNode,
    pub texts: Vec<TextOverlay>,
    pub stickers: Vec<StickerOverlay>,
}

impl Default for CollageProject {
    fn default() -> Self {
        let tpl = build_template_by_id("quad-2x2");
        Self {
            title: TitleConfig::default(),
            aspect_id: "1:1".to_string(),
            canvas_w: 1200,
            canvas_h: 1200,
            gap: 16.0,
            margin: 24.0,
            corner_radius: 18.0,
            global_shape: CellShape::Rect,
            border_width: 0.0,
            border_color: "#FFFFFF".to_string(),
            shadow_blur: 0.0,
            sync_aligned_dividers: false,
            background: BackgroundConfig::default(),
            layout: tpl,
            texts: Vec::new(),
            stickers: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedPreset {
    pub id: String,
    pub name: String,
    pub project: CollageProject,
}

#[derive(Debug, Clone, Copy)]
pub struct AspectPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub sub: &'static str,
    pub w: u32,
    pub h: u32,
}

pub const ASPECT_PRESETS: &[AspectPreset] = &[
    AspectPreset { id: "1:1", label: "1:1 Square", sub: "Instagram Post", w: 1200, h: 1200 },
    AspectPreset { id: "4:5", label: "4:5 Portrait", sub: "IG Feed", w: 1200, h: 1500 },
    AspectPreset { id: "9:16", label: "9:16 Story", sub: "Reels / Story", w: 1080, h: 1920 },
    AspectPreset { id: "16:9", label: "16:9 Wide", sub: "Landscape HD", w: 1920, h: 1080 },
    AspectPreset { id: "4:3", label: "4:3 Classic", sub: "Standard Photo", w: 1600, h: 1200 },
    AspectPreset { id: "3:2", label: "3:2 Print 4R", sub: "DSLR / 4R", w: 1800, h: 1200 },
    AspectPreset { id: "a4", label: "A4 Sheet", sub: "Print Document", w: 1240, h: 1754 },
];

#[derive(Debug, Clone, Copy)]
pub struct TemplateSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub count: usize,
    pub builder: fn() -> LayoutNode,
}

fn grid(rows: usize, cols: usize, shape: CellShape) -> LayoutNode {
    if rows <= 1 && cols <= 1 {
        return LayoutNode::cell(shape);
    }
    if rows == 1 {
        return LayoutNode::split(
            SplitDir::Row,
            vec![1.0; cols],
            (0..cols).map(|_| LayoutNode::cell(shape)).collect(),
        );
    }
    if cols == 1 {
        return LayoutNode::split(
            SplitDir::Col,
            vec![1.0; rows],
            (0..rows).map(|_| LayoutNode::cell(shape)).collect(),
        );
    }
    LayoutNode::split(
        SplitDir::Col,
        vec![1.0; rows],
        (0..rows)
            .map(|_| {
                LayoutNode::split(
                    SplitDir::Row,
                    vec![1.0; cols],
                    (0..cols).map(|_| LayoutNode::cell(shape)).collect(),
                )
            })
            .collect(),
    )
}

fn c() -> LayoutNode {
    LayoutNode::cell(CellShape::Inherit)
}

fn cs(s: CellShape) -> LayoutNode {
    LayoutNode::cell(s)
}

pub const TEMPLATES: &[TemplateSpec] = &[
    // 1 Photo
    TemplateSpec { id: "solo-frame", name: "Solo Frame", count: 1, builder: || grid(1, 1, CellShape::Inherit) },
    TemplateSpec { id: "solo-polaroid", name: "Polaroid Single", count: 1, builder: || grid(1, 1, CellShape::Polaroid) },
    TemplateSpec { id: "solo-arch", name: "Gallery Arch", count: 1, builder: || grid(1, 1, CellShape::Arch) },
    // 2 Photos
    TemplateSpec { id: "duo-side", name: "Side by Side", count: 2, builder: || grid(1, 2, CellShape::Inherit) },
    TemplateSpec { id: "duo-stack", name: "Top & Bottom", count: 2, builder: || grid(2, 1, CellShape::Inherit) },
    TemplateSpec {
        id: "duo-editorial",
        name: "Editorial 65 / 35",
        count: 2,
        builder: || LayoutNode::split(SplitDir::Row, vec![65.0, 35.0], vec![c(), c()]),
    },
    TemplateSpec { id: "duo-polaroid", name: "Polaroid Pair", count: 2, builder: || grid(1, 2, CellShape::Polaroid) },
    // 3 Photos
    TemplateSpec { id: "trio-cols", name: "Triptych Columns", count: 3, builder: || grid(1, 3, CellShape::Inherit) },
    TemplateSpec { id: "trio-rows", name: "Three Strips", count: 3, builder: || grid(3, 1, CellShape::Inherit) },
    TemplateSpec {
        id: "trio-hero-left",
        name: "Hero Left + 2",
        count: 3,
        builder: || {
            LayoutNode::split(
                SplitDir::Row,
                vec![58.0, 42.0],
                vec![c(), LayoutNode::split(SplitDir::Col, vec![1.0, 1.0], vec![c(), c()])],
            )
        },
    },
    TemplateSpec {
        id: "trio-hero-top",
        name: "Hero Top + 2",
        count: 3,
        builder: || {
            LayoutNode::split(
                SplitDir::Col,
                vec![58.0, 42.0],
                vec![c(), LayoutNode::split(SplitDir::Row, vec![1.0, 1.0], vec![c(), c()])],
            )
        },
    },
    TemplateSpec { id: "trio-arches", name: "Three Arches", count: 3, builder: || grid(1, 3, CellShape::Arch) },
    // 4 Photos
    TemplateSpec { id: "quad-2x2", name: "Classic 2×2", count: 4, builder: || grid(2, 2, CellShape::Inherit) },
    TemplateSpec {
        id: "quad-hero-left",
        name: "Hero Left + 3",
        count: 4,
        builder: || {
            LayoutNode::split(
                SplitDir::Row,
                vec![60.0, 40.0],
                vec![
                    c(),
                    LayoutNode::split(SplitDir::Col, vec![1.0, 1.0, 1.0], vec![c(), c(), c()]),
                ],
            )
        },
    },
    TemplateSpec {
        id: "quad-hero-top",
        name: "Banner + 3 Row",
        count: 4,
        builder: || {
            LayoutNode::split(
                SplitDir::Col,
                vec![58.0, 42.0],
                vec![
                    c(),
                    LayoutNode::split(SplitDir::Row, vec![1.0, 1.0, 1.0], vec![c(), c(), c()]),
                ],
            )
        },
    },
    TemplateSpec {
        id: "quad-bento",
        name: "Asymmetric Bento",
        count: 4,
        builder: || {
            LayoutNode::split(
                SplitDir::Col,
                vec![52.0, 48.0],
                vec![
                    LayoutNode::split(SplitDir::Row, vec![64.0, 36.0], vec![c(), c()]),
                    LayoutNode::split(SplitDir::Row, vec![36.0, 64.0], vec![c(), c()]),
                ],
            )
        },
    },
    TemplateSpec { id: "quad-strip", name: "4-Frame Strip", count: 4, builder: || grid(4, 1, CellShape::Inherit) },
    // 5 Photos
    TemplateSpec {
        id: "five-bento",
        name: "2 Top + 3 Bottom",
        count: 5,
        builder: || {
            LayoutNode::split(
                SplitDir::Col,
                vec![54.0, 46.0],
                vec![
                    LayoutNode::split(SplitDir::Row, vec![1.0, 1.0], vec![c(), c()]),
                    LayoutNode::split(SplitDir::Row, vec![1.0, 1.0, 1.0], vec![c(), c(), c()]),
                ],
            )
        },
    },
    TemplateSpec {
        id: "five-hero-grid",
        name: "Hero + 2×2 Grid",
        count: 5,
        builder: || LayoutNode::split(SplitDir::Row, vec![48.0, 52.0], vec![c(), grid(2, 2, CellShape::Inherit)]),
    },
    TemplateSpec {
        id: "five-center",
        name: "Center Spotlight",
        count: 5,
        builder: || {
            LayoutNode::split(
                SplitDir::Row,
                vec![27.0, 46.0, 27.0],
                vec![
                    LayoutNode::split(SplitDir::Col, vec![1.0, 1.0], vec![c(), c()]),
                    cs(CellShape::Arch),
                    LayoutNode::split(SplitDir::Col, vec![1.0, 1.0], vec![c(), c()]),
                ],
            )
        },
    },
    // 6 Photos
    TemplateSpec { id: "six-3x2", name: "Classic 3×2", count: 6, builder: || grid(2, 3, CellShape::Inherit) },
    TemplateSpec { id: "six-2x3", name: "Portrait 2×3", count: 6, builder: || grid(3, 2, CellShape::Inherit) },
    TemplateSpec {
        id: "six-feature",
        name: "Feature + 5 Frame",
        count: 6,
        builder: || {
            LayoutNode::split(
                SplitDir::Col,
                vec![62.0, 38.0],
                vec![
                    LayoutNode::split(
                        SplitDir::Row,
                        vec![64.0, 36.0],
                        vec![c(), LayoutNode::split(SplitDir::Col, vec![1.0, 1.0], vec![c(), c()])],
                    ),
                    LayoutNode::split(SplitDir::Row, vec![1.0, 1.0, 1.0], vec![c(), c(), c()]),
                ],
            )
        },
    },
    // 7 Photos
    TemplateSpec {
        id: "seven-masonry",
        name: "2 + 3 + 2 Masonry",
        count: 7,
        builder: || {
            LayoutNode::split(
                SplitDir::Col,
                vec![35.0, 30.0, 35.0],
                vec![
                    LayoutNode::split(SplitDir::Row, vec![60.0, 40.0], vec![c(), c()]),
                    LayoutNode::split(SplitDir::Row, vec![1.0, 1.0, 1.0], vec![c(), c(), c()]),
                    LayoutNode::split(SplitDir::Row, vec![40.0, 60.0], vec![c(), c()]),
                ],
            )
        },
    },
    // 8 Photos
    TemplateSpec { id: "eight-4x2", name: "Wide 4×2 Grid", count: 8, builder: || grid(2, 4, CellShape::Inherit) },
    TemplateSpec { id: "eight-2x4", name: "Tall 2×4 Grid", count: 8, builder: || grid(4, 2, CellShape::Inherit) },
    // 9 Photos
    TemplateSpec { id: "nine-3x3", name: "Classic 3×3 Grid", count: 9, builder: || grid(3, 3, CellShape::Inherit) },
    TemplateSpec {
        id: "nine-brick",
        name: "Dynamic 9 Brick",
        count: 9,
        builder: || {
            LayoutNode::split(
                SplitDir::Col,
                vec![36.0, 32.0, 32.0],
                vec![
                    LayoutNode::split(SplitDir::Row, vec![45.0, 30.0, 25.0], vec![c(), c(), c()]),
                    LayoutNode::split(SplitDir::Row, vec![25.0, 45.0, 30.0], vec![c(), c(), c()]),
                    LayoutNode::split(SplitDir::Row, vec![35.0, 25.0, 40.0], vec![c(), c(), c()]),
                ],
            )
        },
    },
    // 12 Photos
    TemplateSpec { id: "twelve-3x4", name: "12-Photo Sheet", count: 12, builder: || grid(4, 3, CellShape::Inherit) },
];

pub fn build_template_by_id(id: &str) -> LayoutNode {
    TEMPLATES
        .iter()
        .find(|t| t.id == id)
        .map(|t| (t.builder)())
        .unwrap_or_else(|| grid(2, 2, CellShape::Inherit))
}

pub fn suggested_templates(photo_count: usize) -> Vec<&'static TemplateSpec> {
    if photo_count == 0 {
        return TEMPLATES.iter().filter(|t| t.count >= 2 && t.count <= 4).take(6).collect();
    }
    let exact: Vec<&'static TemplateSpec> =
        TEMPLATES.iter().filter(|t| t.count == photo_count).collect();
    if !exact.is_empty() {
        return exact;
    }
    let mut ranked: Vec<&'static TemplateSpec> = TEMPLATES.iter().collect();
    ranked.sort_by_key(|t| (t.count as isize - photo_count as isize).unsigned_abs());
    ranked.into_iter().take(4).collect()
}

pub fn layout_svg_thumbnail(node: &LayoutNode) -> String {
    let computed = node.compute_layout(
        Rect {
            x: 3.0,
            y: 3.0,
            w: 54.0,
            h: 54.0,
        },
        3.0,
    );
    let mut svg = String::from(
        r#"<svg viewBox="0 0 60 60" width="48" height="48" fill="none" xmlns="http://www.w3.org/2000/svg">"#,
    );
    for cell in computed.cells {
        let r = cell.rect;
        let rx = match cell.cell.shape {
            CellShape::Circle | CellShape::Pill => (r.w.min(r.h) * 0.45).min(14.0),
            CellShape::Arch => 8.0,
            _ => 3.0,
        };
        svg.push_str(&format!(
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="currentColor" fill-opacity="0.22" stroke="currentColor" stroke-width="1.3"/>"#,
            r.x, r.y, r.w.max(1.0), r.h.max(1.0), rx
        ));
    }
    svg.push_str("</svg>");
    svg
}

/// Formats the user's pre-defined collage title into a safe cross-platform filename.
pub fn format_export_filename(raw_title: &str, ext: &str) -> String {
    let clean_ext: String = ext
        .trim()
        .trim_start_matches('.')
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let final_ext = if clean_ext.is_empty() {
        "png".to_string()
    } else {
        clean_ext
    };

    let filtered: String = raw_title
        .chars()
        .filter(|&ch| {
            !matches!(
                ch,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
            ) && (ch as u32) >= 32
        })
        .collect();

    // Collapse repeated whitespace and trim leading/trailing dots & spaces
    let collapsed = filtered.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut base = collapsed.trim_matches(|c: char| c == '.' || c.is_whitespace()).to_string();

    if base.is_empty() {
        base = "Untitled Collage".to_string();
    }

    let upper = base.to_ascii_uppercase();
    let is_win_reserved = matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    if is_win_reserved {
        base.push_str("_collage");
    }

    format!("{base}.{final_ext}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_layout_and_draggable_divider_resize() {
        let mut tree = LayoutNode::split(
            SplitDir::Row,
            vec![1.0, 1.0],
            vec![LayoutNode::cell(CellShape::Rect), LayoutNode::cell(CellShape::Rect)],
        );
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            w: 1010.0,
            h: 500.0,
        };
        let initial = tree.compute_layout(bounds, 10.0);
        assert_eq!(initial.cells.len(), 2);
        assert_eq!(initial.dividers.len(), 1);
        assert!((initial.cells[0].rect.w - 500.0).abs() < 1e-6);
        assert!((initial.cells[1].rect.w - 500.0).abs() < 1e-6);

        let div = &initial.dividers[0];
        // Drag divider +150px right -> cell 0 becomes 650px, cell 1 becomes 350px
        let ok = tree.resize_divider(
            &div.split_id,
            div.index,
            1.0,
            1.0,
            150.0,
            div.avail_span,
            div.total_weight,
        );
        assert!(ok);

        let resized = tree.compute_layout(bounds, 10.0);
        assert!((resized.cells[0].rect.w - 650.0).abs() < 1e-4);
        assert!((resized.cells[1].rect.w - 350.0).abs() < 1e-4);

        // Extreme drag clamps safely without collapsing either cell to 0
        tree.resize_divider(
            &div.split_id,
            div.index,
            1.0,
            1.0,
            99999.0,
            div.avail_span,
            div.total_weight,
        );
        let clamped = tree.compute_layout(bounds, 10.0);
        assert!(clamped.cells[1].rect.w > 50.0);
    }

    #[test]
    fn test_dynamic_split_and_remove_cell() {
        let mut tree = build_template_by_id("duo-side");
        assert_eq!(tree.cell_count(), 2);
        let first_id = tree.first_cell_id().expect("has cell");

        let added_id = tree
            .split_cell(&first_id, SplitDir::Col)
            .expect("split succeeded");
        assert_eq!(tree.cell_count(), 3);

        assert!(tree.remove_cell(&added_id));
        assert_eq!(tree.cell_count(), 2);
    }

    #[test]
    fn test_smart_template_suggestion_by_photo_count() {
        let for_three = suggested_templates(3);
        assert!(!for_three.is_empty());
        assert!(for_three.iter().all(|t| t.count == 3));

        let for_ten = suggested_templates(10);
        assert!(!for_ten.is_empty());
        // Closest templates to 10 photos should be 9 or 12
        assert!(for_ten[0].count == 9 || for_ten[0].count == 12);
    }

    #[test]
    fn test_format_export_filename_from_predefined_title() {
        assert_eq!(
            format_export_filename("Summer Holiday: Bali 2026!", "png"),
            "Summer Holiday Bali 2026!.png"
        );
        assert_eq!(format_export_filename("   ...   ", ".jpg"), "Untitled Collage.jpg");
        assert_eq!(format_export_filename("CON", "webp"), "CON_collage.webp");
    }
}

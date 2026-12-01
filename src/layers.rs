//! Layers: sets of nodes and edges shown or hidden together, locked so they cannot be picked on the graph, faded,
//! or drawn in one colour. A layer is the data first opened, the files added as a layer (an edges file, a nodes file
//! or both, kept apart from every other file's nodes), or nodes and edges picked on the graph. A node or edge is in
//! one layer at most; what is in none is drawn as usual. They are handled in a small rounded panel at the top right
//! of the graph, which can be minimised to a pill.

use crate::app::App;
use crate::data::{EdgeMapping, NodeMapping, RawTable, Rows};
use crate::model::{Session, TableSrc};
use crate::theme::UiExt;
use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// No layer.
pub const NONE: u16 = u16::MAX;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    /// Its nodes and edges cannot be clicked, box-selected or dragged on the graph.
    pub locked: bool,
    /// 0 (invisible) to 1 (as drawn).
    pub opacity: f32,
    /// Every node and edge in the layer drawn in this colour.
    pub colour: Option<[u8; 3]>,
    /// The nodes, by id, and the edges, by the ids of their ends (source, target).
    pub nodes: Vec<String>,
    pub edges: Vec<[String; 2]>,
    /// The layer of the data first opened (File ▸ Open).
    pub base: bool,
    /// The layer's own files (`Session::layer_files`), when it has some; 0 when it has none.
    pub uid: u64,
}

impl Default for Layer {
    fn default() -> Self {
        Layer { name: String::new(), visible: true, locked: false, opacity: 1.0, colour: None, nodes: vec![], edges: vec![], base: false, uid: 0 }
    }
}

/// The files of a layer: an edges table, a nodes table, or both. Their node ids are kept apart from every other
/// file's by `key` in front of them ("Pipes:V12").
pub struct LayerFiles {
    pub uid: u64,
    pub key: String,
    pub edges: Option<TableSrc<EdgeMapping>>,
    pub nodes: Option<TableSrc<NodeMapping>>,
}

/// The tables of the data first opened and of every layer's files, merged into one edges table and one nodes table,
/// with which layer (its uid; 0 for the data first opened) each edge and each node came from. Columns of the same
/// name are one column; a cell a file does not have is empty.
pub struct Merged {
    pub edges: Option<(RawTable, EdgeMapping)>,
    pub nodes: Option<(RawTable, NodeMapping)>,
    pub edge_origin: Vec<u64>,
    pub node_origin: HashMap<String, u64>,
}

pub fn merge_tables(base_e: Option<&TableSrc<EdgeMapping>>, base_n: Option<&TableSrc<NodeMapping>>, extra: &[LayerFiles]) -> Merged {
    // the merged table's own columns; a file's column of the same name gets a "_" added
    fn place(headers: &mut Vec<String>, name: &str, reserved: &[&str]) -> usize {
        let name = if reserved.contains(&name) { format!("{name}_") } else { name.to_string() };
        match headers.iter().position(|h| *h == name) {
            Some(k) => k,
            None => {
                headers.push(name);
                headers.len() - 1
            }
        }
    }
    let mut edge_origin = Vec::new();
    let mut node_origin: HashMap<String, u64> = HashMap::new();
    let prefix = |key: &str, id: &str| if key.is_empty() { id.to_string() } else { format!("{key}:{id}") };

    // edges
    let e_parts: Vec<(u64, &str, &TableSrc<EdgeMapping>)> = base_e.map(|s| (0u64, "", s)).into_iter().chain(extra.iter().filter_map(|f| f.edges.as_ref().map(|s| (f.uid, f.key.as_str(), s)))).collect();
    let edges = (!e_parts.is_empty()).then(|| {
        let any_weight = e_parts.iter().any(|p| p.2.mapping.weight.is_some());
        let mut headers: Vec<String> = vec!["source".into(), "target".into(), "_direction".into()];
        if any_weight {
            headers.push("_weight".into());
        }
        let reserved = ["source", "target", "_direction", "_weight"];
        let cols: Vec<Vec<Option<usize>>> = e_parts
            .iter()
            .map(|(_, _, s)| s.table.headers.iter().enumerate().map(|(ci, h)| (ci != s.mapping.src && ci != s.mapping.dst).then(|| place(&mut headers, h, &reserved))).collect())
            .collect();
        let mut rows = Rows::new(headers.len());
        for ((uid, key, s), cols) in e_parts.iter().zip(&cols) {
            let m = &s.mapping;
            for r in s.table.rows.iter() {
                let (a, b) = (r[m.src].trim(), r[m.dst].trim());
                if a.is_empty() || b.is_empty() {
                    continue;
                }
                let mut cells = vec![String::new(); headers.len()];
                cells[0] = prefix(key, a);
                cells[1] = prefix(key, b);
                let dir = m.dir_col.and_then(|c| r.get(c)).and_then(crate::data::parse_direction).unwrap_or(m.directed);
                cells[2] = if dir { "directed" } else { "undirected" }.into();
                if let Some(w) = m.weight.and_then(|c| r.get(c)) {
                    cells[3] = w.to_string();
                }
                for (ci, to) in cols.iter().enumerate() {
                    if let (Some(to), Some(v)) = (to, r.get(ci)) {
                        cells[*to] = v.to_string();
                    }
                }
                node_origin.entry(cells[0].clone()).or_insert(*uid);
                node_origin.entry(cells[1].clone()).or_insert(*uid);
                rows.push_row(cells);
                edge_origin.push(*uid);
            }
        }
        rows.finish();
        let mapping = EdgeMapping { src: 0, dst: 1, weight: any_weight.then_some(3), directed: false, dir_col: Some(2) };
        (RawTable { headers, rows }, mapping)
    });

    // nodes
    let n_parts: Vec<(u64, &str, &TableSrc<NodeMapping>)> = base_n.map(|s| (0u64, "", s)).into_iter().chain(extra.iter().filter_map(|f| f.nodes.as_ref().map(|s| (f.uid, f.key.as_str(), s)))).collect();
    let nodes = (!n_parts.is_empty()).then(|| {
        let mut headers: Vec<String> = vec!["id".into()];
        let reserved = ["id"];
        let cols: Vec<Vec<Option<usize>>> = n_parts.iter().map(|(_, _, s)| s.table.headers.iter().enumerate().map(|(ci, h)| (ci != s.mapping.id).then(|| place(&mut headers, h, &reserved))).collect()).collect();
        let mut rows = Rows::new(headers.len());
        for ((uid, key, s), cols) in n_parts.iter().zip(&cols) {
            for r in s.table.rows.iter() {
                let id = r[s.mapping.id].trim();
                if id.is_empty() {
                    continue;
                }
                let mut cells = vec![String::new(); headers.len()];
                cells[0] = prefix(key, id);
                for (ci, to) in cols.iter().enumerate() {
                    if let (Some(to), Some(v)) = (to, r.get(ci)) {
                        cells[*to] = v.to_string();
                    }
                }
                node_origin.insert(cells[0].clone(), *uid);
                rows.push_row(cells);
            }
        }
        rows.finish();
        (RawTable { headers, rows }, NodeMapping { id: 0 })
    });
    Merged { edges, nodes, edge_origin, node_origin }
}

/// Which layer each node and edge is in (`NONE` for none), and how many of each every layer has.
#[derive(Default)]
pub struct LayerIndex {
    pub node: Vec<u16>,
    pub edge: Vec<u16>,
    pub counts: Vec<(usize, usize)>,
    key: Option<(usize, usize, u64)>,
}

impl Session {
    /// Work out which layer each node and edge is in again, when the layers or the graph have changed.
    pub fn update_layer_index(&mut self) {
        let key = Some((self.g.n(), self.g.edges.len(), self.layers_version));
        if key == self.layer_ix.key {
            return;
        }
        let g = &self.g;
        let mut node = vec![NONE; g.n()];
        let mut edge = vec![NONE; g.edges.len()];
        let mut counts = vec![(0usize, 0usize); self.layers.len()];
        if !self.layers.is_empty() {
            // what came from each layer's files, or from the data first opened
            for (k, l) in self.layers.iter().enumerate() {
                let origin = if l.base {
                    Some(0)
                } else if l.uid != 0 && self.layer_files.iter().any(|f| f.uid == l.uid) {
                    Some(l.uid)
                } else {
                    None
                };
                let Some(o) = origin else { continue };
                for (i, slot) in node.iter_mut().enumerate() {
                    if self.node_origin.get(i).copied().unwrap_or(0) == o {
                        *slot = k as u16;
                    }
                }
                for (e, slot) in edge.iter_mut().enumerate() {
                    if self.edge_origin.get(e).copied().unwrap_or(0) == o {
                        *slot = k as u16;
                    }
                }
            }
            // nodes and edges picked on the graph
            for (k, l) in self.layers.iter().enumerate() {
                for id in &l.nodes {
                    if let Some(&i) = g.index.get(id) {
                        node[i as usize] = k as u16;
                    }
                }
            }
            let by_ends: HashMap<(&str, &str), u16> = self.layers.iter().enumerate().flat_map(|(k, l)| l.edges.iter().map(move |[a, b]| ((a.as_str(), b.as_str()), k as u16))).collect();
            if !by_ends.is_empty() {
                for (e, &(a, b)) in g.edges.iter().enumerate() {
                    if let Some(&k) = by_ends.get(&(g.ids[a as usize].as_str(), g.ids[b as usize].as_str())) {
                        edge[e] = k;
                    }
                }
            }
            for &k in &node {
                if let Some(c) = counts.get_mut(k as usize) {
                    c.0 += 1;
                }
            }
            for &k in &edge {
                if let Some(c) = counts.get_mut(k as usize) {
                    c.1 += 1;
                }
            }
        }
        self.layer_ix = LayerIndex { node, edge, counts, key };
    }

    pub fn node_layer(&self, i: usize) -> Option<&Layer> {
        self.layer_ix.node.get(i).and_then(|&k| self.layers.get(k as usize))
    }

    pub fn edge_layer(&self, e: usize) -> Option<&Layer> {
        self.layer_ix.edge.get(e).and_then(|&k| self.layers.get(k as usize))
    }

    /// A node that cannot be picked on the graph.
    pub fn node_locked(&self, i: usize) -> bool {
        self.node_layer(i).is_some_and(|l| l.locked)
    }

    pub fn edge_locked(&self, e: usize) -> bool {
        self.edge_layer(e).is_some_and(|l| l.locked)
    }

    /// An edge whose layer is switched off.
    pub fn edge_layer_off(&self, e: usize) -> bool {
        self.edge_layer(e).is_some_and(|l| !l.visible)
    }

    /// Put the selected nodes, the selected edges and the edges between the selected nodes in layer `k` (taking them
    /// out of any other layer), or, with `k` = None, out of every layer.
    pub fn move_selection_to_layer(&mut self, k: Option<usize>) {
        let g = &self.g;
        let nodes: HashSet<String> = (0..g.n()).filter(|&i| self.sel[i]).map(|i| g.ids[i].clone()).collect();
        let mut edges: HashSet<[String; 2]> = self.sel_edges.iter().filter_map(|&e| g.edges.get(e as usize)).map(|&(a, b)| [g.ids[a as usize].clone(), g.ids[b as usize].clone()]).collect();
        for &(a, b) in &g.edges {
            if self.sel[a as usize] && self.sel[b as usize] {
                edges.insert([g.ids[a as usize].clone(), g.ids[b as usize].clone()]);
            }
        }
        for l in &mut self.layers {
            l.nodes.retain(|id| !nodes.contains(id));
            l.edges.retain(|e| !edges.contains(e));
        }
        if let Some(l) = k.and_then(|k| self.layers.get_mut(k)) {
            let mut n: Vec<String> = nodes.into_iter().collect();
            n.sort();
            l.nodes.extend(n);
            let mut e: Vec<[String; 2]> = edges.into_iter().collect();
            e.sort();
            l.edges.extend(e);
        }
        self.layers_changed();
    }

    /// After the layers' contents or switches change: work out what is shown again.
    pub fn layers_changed(&mut self) {
        self.layers_version += 1;
        self.update_layer_index();
        self.recompute_visibility();
    }
}

impl App {
    /// The layers panel: a rounded panel at the top right of the graph. Each layer has a row: shown or off, locked or
    /// not, its name, its opacity and colour, and a bin. Minimised, it is only a small pill with how many layers there are.
    pub fn layers_panel(&mut self, ui: &mut Ui, canvas: Rect, time_bar: Option<Rect>) {
        if self.s.g.n() == 0 || canvas.width() < 360.0 || canvas.height() < 200.0 {
            return;
        }
        self.s.update_layer_index();
        let width = 250.0;
        // under the full-screen button, and under the time bar when they would meet
        let mut top = canvas.top() + 48.0;
        if let Some(tb) = time_bar.filter(|tb| tb.right() > canvas.right() - width - 16.0) {
            top = top.max(tb.bottom() + 8.0);
        }
        let anchor = Pos2::new(canvas.right() - 12.0, top);
        let n = self.s.layers.len();
        let some = self.s.sel_count > 0 || !self.s.sel_edges.is_empty();
        let mut changed = false;
        let mut add = false;
        let mut pick_files = false;
        let mut remove = None;
        let mut actions: Vec<(usize, RowAction)> = Vec::new();
        egui::Area::new(egui::Id::unique("layers_panel")).pivot(Align2::RIGHT_TOP).fixed_pos(anchor).order(egui::Order::Foreground).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).corner_radius(14.0).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
                if !self.layers_open {
                    // minimised: how many layers there are
                    let text = match n {
                        0 => "Layers".to_string(),
                        1 => "1 layer".to_string(),
                        k => format!("{k} layers"),
                    };
                    let off = self.s.layers.iter().filter(|l| !l.visible).count();
                    let text = if off > 0 { format!("{text} · {off} off") } else { text };
                    if ui.add(egui::Label::new(text).sense(Sense::click())).on_hover_text("Show the layers").clicked() {
                        self.layers_open = true;
                    }
                    return;
                }
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.label(crate::theme::semibold("Layers"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, Icon::Minimise, false, "Minimise").clicked() {
                            self.layers_open = false;
                        }
                        if icon_button(ui, Icon::Files, false, "New layer from files: its edges file and its nodes file (their nodes stay apart from every other file's)").clicked() {
                            pick_files = true;
                        }
                        let tip = if some { "New layer from the selected nodes and edges (and the edges between them)" } else { "New empty layer (select nodes first to fill it)" };
                        if icon_button(ui, Icon::Plus, false, tip).clicked() {
                            add = true;
                        }
                    });
                });
                if n == 0 {
                    ui.weak("Add files as a layer, or select nodes and press +.");
                }
                for k in 0..n {
                    let (n_nodes, n_edges) = self.s.layer_ix.counts.get(k).copied().unwrap_or_default();
                    let files = self.layer_file_names(&self.s.layers[k]);
                    // a layer of files: has it its edges file and its nodes file?
                    let has = {
                        let l = &self.s.layers[k];
                        if l.base {
                            Some((self.s.edge_src.is_some(), self.s.node_src.is_some()))
                        } else {
                            self.s.layer_files.iter().find(|f| f.uid == l.uid && l.uid != 0).map(|f| (f.edges.is_some(), f.nodes.is_some()))
                        }
                    };
                    let editing = self.layer_edit == Some(k);
                    let renaming = self.layer_rename == Some(k);
                    let l = &mut self.s.layers[k];
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        if icon_button(ui, Icon::Eye(l.visible), false, if l.visible { "Shown: click to switch the layer off" } else { "Off: click to show it" }).clicked() {
                            l.visible = !l.visible;
                            changed = true;
                        }
                        if icon_button(ui, Icon::Lock(l.locked), l.locked, if l.locked { "Locked: its nodes and edges cannot be picked on the graph. Click to unlock" } else { "Lock: its nodes and edges cannot be clicked, box-selected or dragged" }).clicked() {
                            l.locked = !l.locked;
                            changed = true;
                        }
                        ui.add_space(4.0);
                        // a dot in the layer's own colour
                        if let Some(c) = l.colour {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 4.5, Color32::from_rgb(c[0], c[1], c[2]));
                        }
                        let name_w = ui.available_width() - 48.0;
                        if renaming {
                            let resp = ui.add(egui::TextEdit::singleline(&mut l.name).id_salt(("layer_name", k)).desired_width(name_w));
                            if !resp.has_focus() && !resp.lost_focus() {
                                resp.request_focus();
                            }
                            if resp.lost_focus() {
                                actions.push((k, RowAction::EndRename));
                            }
                        } else {
                            let text = if l.visible { egui::RichText::new(&l.name) } else { egui::RichText::new(&l.name).weak() };
                            let resp = ui.allocate_ui_with_layout(Vec2::new(name_w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(text).truncate().sense(Sense::click()))).inner;
                            let from = if files.is_empty() { String::new() } else { format!("\nFrom {}", files.join(", ")) };
                            let resp = resp.on_hover_text(format!("{n_nodes} {} · {n_edges} {}{from}\nDouble-click to rename; right-click for more", if n_nodes == 1 { "node" } else { "nodes" }, if n_edges == 1 { "edge" } else { "edges" }));
                            if resp.double_clicked() {
                                actions.push((k, RowAction::Rename));
                            }
                            resp.context_menu(|ui| {
                                if ui.button("Layer files (edges, nodes)…").on_hover_text("Choose or change the layer's edges file and nodes file").clicked() {
                                    actions.push((k, RowAction::AddFiles));
                                    ui.close();
                                }
                                if ui.add_enabled(some, egui::Button::new("Add the selection")).on_hover_text("Takes it out of any other layer").clicked() {
                                    actions.push((k, RowAction::AddSelection));
                                    ui.close();
                                }
                                if ui.add_enabled(n_nodes + n_edges > 0, egui::Button::new("Select its nodes and edges")).clicked() {
                                    actions.push((k, RowAction::Select));
                                    ui.close();
                                }
                                if ui.button("Rename").clicked() {
                                    actions.push((k, RowAction::Rename));
                                    ui.close();
                                }
                                ui.separator();
                                ui.weak(format!("{n_nodes} nodes · {n_edges} edges"));
                            });
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let tip = if files.is_empty() { "Delete the layer (its nodes and edges stay)" } else { "Delete the layer and take its files out of the graph" };
                            if icon_button(ui, Icon::Trash, false, tip).clicked() {
                                remove = Some(k);
                            }
                            let faded = l.opacity < 0.999 || l.colour.is_some();
                            if icon_button(ui, Icon::Opacity, editing || faded, &format!("Transparency and colour ({:.0}% opaque)", l.opacity * 100.0)).clicked() {
                                actions.push((k, RowAction::ToggleEdit));
                            }
                        });
                    });
                    // a missing file of the two, one click away
                    if let Some((e, nn)) = has.filter(|&(e, nn)| !(e && nn)) {
                        ui.horizontal(|ui| {
                            ui.add_space(46.0);
                            let what = if !e { "No edges file" } else { "No nodes file" };
                            ui.weak(if !e && !nn { "No files" } else { what });
                            if ui.small_button(if !e { "+ edges file" } else { "+ nodes file" }).clicked() {
                                actions.push((k, RowAction::AddFiles));
                            }
                        });
                    }
                    if editing {
                        ui.indent(("layer_edit", k), |ui| {
                            if has.is_some() {
                                ui.horizontal(|ui| {
                                    ui.weak(if files.is_empty() { "No files".to_string() } else { files.join(", ") });
                                    if ui.small_button("Files…").on_hover_text("The layer's edges file and nodes file").clicked() {
                                        actions.push((k, RowAction::AddFiles));
                                    }
                                });
                            }
                            ui.horizontal(|ui| {
                                ui.weak("Opacity");
                                ui.add(egui::Slider::new(&mut l.opacity, 0.0..=1.0).custom_formatter(|v, _| format!("{:.0}%", v * 100.0)));
                            });
                            ui.horizontal(|ui| {
                                let mut one = l.colour.is_some();
                                if ui.switch(&mut one, "One colour").changed() {
                                    l.colour = one.then_some([255, 159, 10]);
                                }
                                if let Some(c) = &mut l.colour {
                                    ui.color_edit_button_srgb(c);
                                }
                            });
                        });
                    }
                }
                if n > 0 {
                    ui.add_space(2.0);
                    ui.weak("Right-click a layer for more");
                }
            });
        });
        if add {
            let name = self.next_layer_name();
            self.s.layers.push(Layer { name, ..Default::default() });
            let k = self.s.layers.len() - 1;
            if some {
                self.s.move_selection_to_layer(Some(k));
            } else {
                self.s.layers_changed();
            }
        }
        if pick_files {
            self.open_layer_dialog(None);
        }
        for (k, a) in actions {
            match a {
                RowAction::AddFiles => {
                    let Some(l) = self.s.layers.get(k) else { continue };
                    let into = if l.base {
                        0
                    } else if l.uid != 0 && self.s.layer_files.iter().any(|f| f.uid == l.uid) {
                        l.uid
                    } else {
                        // a layer of picked nodes gets files of its own
                        let uid = self.s.layer_files.iter().map(|f| f.uid).chain(self.s.layers.iter().map(|l| l.uid)).max().unwrap_or(0) + 1;
                        let key = self.s.new_key(&l.name.clone());
                        self.s.layer_files.push(LayerFiles { uid, key, edges: None, nodes: None });
                        self.s.layers[k].uid = uid;
                        uid
                    };
                    self.open_layer_dialog(Some(into));
                }
                RowAction::Rename => self.layer_rename = Some(k),
                RowAction::EndRename => self.layer_rename = None,
                RowAction::ToggleEdit => self.layer_edit = if self.layer_edit == Some(k) { None } else { Some(k) },
                RowAction::AddSelection => self.s.move_selection_to_layer(Some(k)),
                RowAction::Select => {
                    self.walk = None;
                    self.s.clear_selection();
                    for i in 0..self.s.g.n() {
                        if self.s.layer_ix.node[i] == k as u16 {
                            self.s.set_selected(i, true);
                        }
                    }
                    for e in 0..self.s.g.edges.len() {
                        if self.s.layer_ix.edge[e] == k as u16 {
                            self.s.set_edge_selected(e, true);
                        }
                    }
                }
            }
        }
        if let Some(k) = remove {
            let l = self.s.layers.remove(k);
            self.layer_edit = None;
            self.layer_rename = None;
            changed = true;
            // a layer of files takes them out of the graph
            let had_files = self.s.layer_files.iter().any(|f| f.uid == l.uid && l.uid != 0);
            if l.base {
                self.s.edge_src = None;
                self.s.node_src = None;
            }
            if had_files {
                self.s.layer_files.retain(|f| f.uid != l.uid);
            }
            if l.base || had_files {
                self.rebuild();
            }
        }
        if changed {
            self.s.layers_changed();
            self.table.dirty = true;
        }
    }

    /// "Put in a layer" for the right-click menu on the graph: a new layer, an existing one, or out of every layer.
    pub fn layer_menu(&mut self, ui: &mut Ui) {
        let names: Vec<String> = self.s.layers.iter().map(|l| l.name.clone()).collect();
        ui.menu_button("Put in a layer", |ui| {
            if ui.button("New layer").clicked() {
                let name = self.next_layer_name();
                self.s.layers.push(Layer { name, ..Default::default() });
                let k = self.s.layers.len() - 1;
                self.s.move_selection_to_layer(Some(k));
                self.layers_open = true;
                ui.close();
            }
            for (k, name) in names.iter().enumerate() {
                if ui.button(name).clicked() {
                    self.s.move_selection_to_layer(Some(k));
                    ui.close();
                }
            }
            if !names.is_empty() {
                ui.separator();
                if ui.button("Out of its layer").clicked() {
                    self.s.move_selection_to_layer(None);
                    ui.close();
                }
            }
        });
    }

    fn next_layer_name(&self) -> String {
        (1..).map(|k| format!("Layer {k}")).find(|n| !self.s.layers.iter().any(|l| &l.name == n)).unwrap()
    }

    /// Copy one attribute of every selected node to the clipboard, the values separated by commas (nodes without a
    /// value are left out). `col` None copies the ids.
    pub fn copy_selected_values(&mut self, ctx: &egui::Context, col: Option<&str>) {
        let sel = self.s.selected_list();
        let g = &self.s.g;
        let vals: Vec<String> = match col {
            None => sel.iter().map(|&i| g.ids[i as usize].clone()).collect(),
            Some(c) => match g.node_col(c) {
                Some(c) => sel.iter().filter_map(|&i| c.label_at(i as usize)).collect(),
                None => return,
            },
        };
        let what = col.unwrap_or("id");
        let missing = sel.len() - vals.len();
        ctx.copy_text(vals.join(", "));
        let more = if missing > 0 { format!(" ({missing} without a value left out)") } else { String::new() };
        self.toast(ctx, format!("Copied {} {} of “{what}”{more}", vals.len(), if vals.len() == 1 { "value" } else { "values" }));
    }

    /// A menu of the attributes to copy from the selected nodes.
    pub fn copy_values_menu(&mut self, ui: &mut Ui, short: bool) {
        let n = self.s.sel_count;
        let cols: Vec<String> = self.s.g.node_cols.iter().map(|c| c.name.clone()).collect();
        let title = if short { "Copy values".to_string() } else { format!("Copy an attribute of the {n} selected") };
        ui.menu_button(title, |ui| {
            ui.weak("Values separated by commas");
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                if ui.button("id").clicked() {
                    self.copy_selected_values(&ui.ctx().clone(), None);
                    ui.close();
                }
                for c in &cols {
                    if ui.button(c).clicked() {
                        self.copy_selected_values(&ui.ctx().clone(), Some(c));
                        ui.close();
                    }
                }
            });
        });
    }
}

impl Session {
    /// The data first opened is a layer, named after its file; without that data there is no such layer.
    pub fn sync_base_layer(&mut self) {
        let name = self.edge_src.as_ref().map(|s| s.name.clone()).or_else(|| self.node_src.as_ref().map(|s| s.name.clone()));
        match name {
            Some(name) if !self.layers.iter().any(|l| l.base) => {
                self.layers.insert(0, Layer { name: file_stem(&name), base: true, ..Default::default() });
            }
            None => self.layers.retain(|l| !l.base),
            _ => {}
        }
    }

    /// A key for a new layer's files, from its name: letters and digits, not used by another layer.
    fn new_key(&self, name: &str) -> String {
        let base: String = name.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
        let base = if base.is_empty() { "layer".to_string() } else { base };
        (1..).map(|k| if k == 1 { base.clone() } else { format!("{base}{k}") }).find(|k| !self.layer_files.iter().any(|f| &f.key == k)).unwrap()
    }
}

/// A file's name without its folder and extension.
pub fn file_stem(name: &str) -> String {
    std::path::Path::new(name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| name.to_string())
}

/// The window for a layer's two files, the edges file and the nodes file: for a new layer (`into` None), or for the
/// files of a layer (its uid; 0 for the data first opened). `*_now` are the files it has, the others those chosen.
pub struct LayerDialog {
    pub into: Option<u64>,
    pub name: String,
    pub edges: Option<std::path::PathBuf>,
    pub nodes: Option<std::path::PathBuf>,
    pub edges_now: Option<String>,
    pub nodes_now: Option<String>,
}

impl App {
    /// Open the window for a new layer's files (`into` None) or a layer's files.
    pub fn open_layer_dialog(&mut self, into: Option<u64>) {
        let (edges_now, nodes_now) = match into {
            Some(0) => (self.s.edge_src.as_ref().map(|s| s.name.clone()), self.s.node_src.as_ref().map(|s| s.name.clone())),
            Some(u) => match self.s.layer_files.iter().find(|f| f.uid == u) {
                Some(f) => (f.edges.as_ref().map(|s| s.name.clone()), f.nodes.as_ref().map(|s| s.name.clone())),
                None => (None, None),
            },
            None => (None, None),
        };
        self.layer_dialog = Some(LayerDialog { into, name: String::new(), edges: None, nodes: None, edges_now, nodes_now });
    }

    /// The layer files window, while it is open.
    pub fn layer_dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.layer_dialog.take() else { return };
        let new = d.into.is_none();
        let title = if new { "New layer" } else { "Layer files" };
        let mut done = false;
        let mut cancel = false;
        egui::Window::new(title).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.set_width(380.0);
            if new {
                ui.horizontal(|ui| {
                    ui.label("Name");
                    ui.add(egui::TextEdit::singleline(&mut d.name).hint_text("named after the edges file").desired_width(f32::INFINITY));
                });
                ui.add_space(4.0);
            }
            ui.weak("A graph is an edges file and a nodes file; a JSON graph file carries both.");
            ui.add_space(6.0);
            let pick = |title: &str| rfd::FileDialog::new().add_filter("Tables and graphs", &["csv", "tsv", "txt", "json"]).set_title(title).pick_file();
            for (label, what, chosen, now) in [("Edges file", "source, target, …", &mut d.edges, &d.edges_now), ("Nodes file", "id, attributes, …", &mut d.nodes, &d.nodes_now)] {
                ui.label(crate::theme::semibold(label));
                ui.horizontal(|ui| {
                    let shown = chosen.as_ref().and_then(|p| p.file_name()).map(|s| s.to_string_lossy().to_string()).or_else(|| now.clone());
                    match (&shown, chosen.is_some()) {
                        (Some(n), true) => ui.label(egui::RichText::new(n).color(Color32::from_rgb(10, 132, 255))),
                        (Some(n), false) => ui.label(n),
                        (None, _) => ui.weak(format!("none ({what})")),
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(if shown.is_some() { "Change…" } else { "Choose…" }).clicked() {
                            if let Some(p) = pick(&format!("{label} for the layer ({what})")) {
                                *chosen = Some(p);
                            }
                        }
                    });
                });
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let ready = d.edges.is_some() || d.nodes.is_some();
                if ui.add_enabled(ready, egui::Button::new(if new { "Add layer" } else { "Use these files" })).clicked() {
                    done = true;
                }
                if ui.button("Cancel").clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancel = true;
                }
            });
        });
        if done {
            let mut files = Vec::new();
            if let Some(p) = d.edges.take() {
                files.push((p, crate::app::PendKindHint::Edges));
            }
            if let Some(p) = d.nodes.take() {
                files.push((p, crate::app::PendKindHint::Nodes));
            }
            let name = Some(d.name.trim().to_string()).filter(|n| !n.is_empty());
            self.add_layer_files(files, d.into, name);
        } else if !cancel {
            self.layer_dialog = Some(d);
        }
    }

    /// Read files into a layer: a new one (`into` None; named `name`, or after the first file), the layer with these
    /// files (its uid), or the data first opened (0). Each is read as the edges or the nodes file it was chosen as;
    /// one whose columns are not clear opens the import window.
    pub fn add_layer_files(&mut self, files: Vec<(std::path::PathBuf, crate::app::PendKindHint)>, into: Option<u64>, name: Option<String>) {
        use crate::app::PendKindHint;
        if files.is_empty() {
            return;
        }
        if into == Some(0) {
            for (p, hint) in files {
                self.load_path(p, Some(hint));
            }
            return;
        }
        let uid = match into {
            Some(u) => u,
            None => {
                let name = name.unwrap_or_else(|| file_stem(&files[0].0.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()));
                let name = (1..).map(|k| if k == 1 { name.clone() } else { format!("{name} {k}") }).find(|n| !self.s.layers.iter().any(|l| &l.name == n)).unwrap();
                let uid = self.s.layer_files.iter().map(|f| f.uid).chain(self.s.layers.iter().map(|l| l.uid)).max().unwrap_or(0) + 1;
                let key = self.s.new_key(&name);
                self.s.layer_files.push(LayerFiles { uid, key, edges: None, nodes: None });
                self.s.layers.push(Layer { name, uid, ..Default::default() });
                uid
            }
        };
        let mut errors = Vec::new();
        for (path, hint) in files {
            let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            if ext == "json" || ext == "geojson" {
                match crate::data::read_json(&path) {
                    Ok(j) => {
                        let Some(f) = self.s.layer_files.iter_mut().find(|f| f.uid == uid) else { return };
                        let mut em = crate::data::auto_edge_mapping(&j.edges);
                        em.directed = j.directed.unwrap_or(false);
                        f.edges = Some(TableSrc { name: name.clone(), path: Some(path.clone()), table: j.edges, mapping: em });
                        if let Some(t) = j.nodes {
                            let m = crate::data::auto_node_mapping(&t);
                            f.nodes = Some(TableSrc { name: name.clone(), path: Some(path.clone()), table: t, mapping: m });
                        }
                    }
                    Err(e) => errors.push(format!("{e:#}")),
                }
                continue;
            }
            let table = match crate::data::read_csv(&path) {
                Ok(t) => t,
                Err(e) => {
                    errors.push(format!("{e:#}"));
                    continue;
                }
            };
            let (kind, confident) = match hint {
                PendKindHint::Edges => (crate::app::PendKind::Edges(crate::data::auto_edge_mapping(&table)), crate::data::looks_like_edges(&table)),
                PendKindHint::Nodes => {
                    let sure = table.headers.iter().any(|h| ["id", "node", "name", "key", "node_id", "nodeid", "label", "vertex"].contains(&h.to_lowercase().as_str()));
                    (crate::app::PendKind::Nodes(crate::data::auto_node_mapping(&table)), sure)
                }
            };
            let p = crate::app::Pending { name, path: Some(path.clone()), table, kind, layer: Some(uid) };
            if confident || self.pending.is_some() {
                self.put_in_layer(p);
            } else {
                self.pending = Some(p);
            }
        }
        if !errors.is_empty() {
            self.error = Some(errors.join("\n"));
        }
        self.layers_open = true;
        self.rebuild();
    }

    /// An imported table into the layer it was read for.
    pub fn put_in_layer(&mut self, p: crate::app::Pending) {
        let Some(f) = self.s.layer_files.iter_mut().find(|f| Some(f.uid) == p.layer) else { return };
        match p.kind {
            crate::app::PendKind::Edges(m) => f.edges = Some(TableSrc { name: p.name, path: p.path, table: p.table, mapping: m }),
            crate::app::PendKind::Nodes(m) => f.nodes = Some(TableSrc { name: p.name, path: p.path, table: p.table, mapping: m }),
        }
    }

    /// The files a layer was read from, for its tooltip.
    pub fn layer_file_names(&self, l: &Layer) -> Vec<String> {
        if l.base {
            return self.s.edge_src.iter().map(|s| s.name.clone()).chain(self.s.node_src.iter().map(|s| s.name.clone())).collect();
        }
        match self.s.layer_files.iter().find(|f| f.uid == l.uid && l.uid != 0) {
            Some(f) => {
                let mut v: Vec<String> = f.edges.iter().map(|s| s.name.clone()).chain(f.nodes.iter().map(|s| s.name.clone())).collect();
                v.dedup();
                v
            }
            None => vec![],
        }
    }
}

/// What a click on a layer's row asks for (done after the panel is drawn).
enum RowAction {
    AddFiles,
    Rename,
    EndRename,
    ToggleEdit,
    AddSelection,
    Select,
}

/// The small drawn icons of the layers panel.
#[derive(Clone, Copy)]
enum Icon {
    /// Shown (open eye) or off (struck through).
    Eye(bool),
    /// Locked (closed padlock) or not (open).
    Lock(bool),
    Opacity,
    Trash,
    Plus,
    Minimise,
    /// A page with a plus: add files.
    Files,
}

/// A 20-pixel icon button; `on` draws it in the accent colour.
fn icon_button(ui: &mut Ui, icon: Icon, on: bool, tip: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    let v = ui.visuals().clone();
    if resp.hovered() {
        ui.painter().rect_filled(r, 5.0, v.widgets.hovered.bg_fill);
    }
    let accent = Color32::from_rgb(10, 132, 255);
    let ink = if on { accent } else if resp.hovered() { v.strong_text_color() } else { v.text_color() };
    let p = ui.painter();
    let c = r.center();
    let s = Stroke::new(1.4, ink);
    let arc = |cx: Pos2, rad: f32, a0: f32, a1: f32| -> Vec<Pos2> { (0..=14).map(|k| a0 + (a1 - a0) * k as f32 / 14.0).map(|a| cx + Vec2::new(rad * a.cos(), rad * a.sin())).collect() };
    match icon {
        Icon::Eye(open) => {
            let ink = if open { ink } else { v.weak_text_color() };
            let s = Stroke::new(1.4, ink);
            // an almond: two arcs meeting at the corners of the eye
            let w = 7.0f32;
            let top: Vec<Pos2> = (0..=14).map(|k| -w + 2.0 * w * k as f32 / 14.0).map(|x| c + Vec2::new(x, -4.6 * (1.0 - (x / w).powi(2)))).collect();
            let bottom: Vec<Pos2> = top.iter().map(|q| Pos2::new(q.x, 2.0 * c.y - q.y)).collect();
            p.add(egui::Shape::line(top, s));
            p.add(egui::Shape::line(bottom, s));
            if open {
                p.circle_filled(c, 2.2, ink);
            } else {
                p.circle_stroke(c, 2.0, s);
                p.line_segment([c + Vec2::new(-6.5, 6.0), c + Vec2::new(6.5, -6.0)], Stroke::new(1.6, ink));
            }
        }
        Icon::Lock(locked) => {
            let body = Rect::from_min_max(c + Vec2::new(-5.0, -1.0), c + Vec2::new(5.0, 6.5));
            if locked {
                p.rect_filled(body, 1.5, ink);
                p.add(egui::Shape::line(arc(c + Vec2::new(0.0, -1.0), 3.3, std::f32::consts::PI, 2.0 * std::f32::consts::PI), s));
            } else {
                p.rect_stroke(body, 1.5, s, egui::StrokeKind::Inside);
                // the shackle raised and swung open
                let sc = c + Vec2::new(2.0, -3.0);
                p.add(egui::Shape::line(arc(sc, 3.3, std::f32::consts::PI, 2.0 * std::f32::consts::PI), s));
                p.line_segment([sc + Vec2::new(3.3, 0.0), sc + Vec2::new(3.3, 2.0)], s);
            }
        }
        Icon::Opacity => {
            p.circle_stroke(c, 6.0, s);
            // the left half filled
            let mut half = arc(c, 6.0, std::f32::consts::FRAC_PI_2, 1.5 * std::f32::consts::PI);
            half.push(c);
            p.add(egui::Shape::convex_polygon(half, ink, Stroke::NONE));
        }
        Icon::Trash => {
            p.line_segment([c + Vec2::new(-6.0, -4.0), c + Vec2::new(6.0, -4.0)], s);
            p.line_segment([c + Vec2::new(-2.0, -6.0), c + Vec2::new(2.0, -6.0)], s);
            p.add(egui::Shape::line(vec![c + Vec2::new(-4.5, -4.0), c + Vec2::new(-3.5, 6.5), c + Vec2::new(3.5, 6.5), c + Vec2::new(4.5, -4.0)], s));
            p.line_segment([c + Vec2::new(-1.2, -1.5), c + Vec2::new(-1.0, 4.0)], Stroke::new(1.0, ink));
            p.line_segment([c + Vec2::new(1.2, -1.5), c + Vec2::new(1.0, 4.0)], Stroke::new(1.0, ink));
        }
        Icon::Plus => {
            p.line_segment([c + Vec2::new(-6.0, 0.0), c + Vec2::new(6.0, 0.0)], Stroke::new(1.6, ink));
            p.line_segment([c + Vec2::new(0.0, -6.0), c + Vec2::new(0.0, 6.0)], Stroke::new(1.6, ink));
        }
        Icon::Files => {
            // a page with its corner folded
            let (l, t, r, b) = (c.x - 5.0, c.y - 7.0, c.x + 4.0, c.y + 7.0);
            p.add(egui::Shape::line(vec![Pos2::new(r - 3.5, t), Pos2::new(l, t), Pos2::new(l, b), Pos2::new(r, b), Pos2::new(r, t + 3.5), Pos2::new(r - 3.5, t), Pos2::new(r - 3.5, t + 3.5), Pos2::new(r, t + 3.5)], s));
            // and a plus
            let pc = c + Vec2::new(4.5, 3.5);
            p.circle_filled(pc, 4.2, v.window_fill());
            p.line_segment([pc + Vec2::new(-3.0, 0.0), pc + Vec2::new(3.0, 0.0)], Stroke::new(1.5, ink));
            p.line_segment([pc + Vec2::new(0.0, -3.0), pc + Vec2::new(0.0, 3.0)], Stroke::new(1.5, ink));
        }
        Icon::Minimise => {
            p.line_segment([c + Vec2::new(-5.5, 3.0), c + Vec2::new(5.5, 3.0)], Stroke::new(1.6, ink));
        }
    }
    resp.on_hover_text(tip)
}

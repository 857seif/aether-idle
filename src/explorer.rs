use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use egui::{Id, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::highlight::Language;
use crate::theme::{self, ca, mix, Theme};
use crate::widgets;

#[derive(Clone)]
pub struct TreeNode {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub ignored: bool,
    pub children: Option<Vec<TreeNode>>,
    pub expanded: bool,
}

impl TreeNode {
    fn new(path: &Path, name: String, is_dir: bool, ignored: bool) -> Self {
        Self {
            name,
            path: path.to_path_buf(),
            is_dir,
            ignored,
            children: None,
            expanded: false,
        }
    }

    fn load_children(&mut self, ignored: &HashSet<String>) {
        if !self.is_dir {
            return;
        }
        if self.children.is_some() {
            return;
        }
        let mut entries: Vec<TreeNode> = Vec::new();
        if let Ok(read) = std::fs::read_dir(&self.path) {
            for entry in read.flatten() {
                let path = entry.path();
                let file_type = match entry.file_type() {
                    Ok(t) => t,
                    Err(_) => continue,
                };
                let name = entry.file_name().to_string_lossy().to_string();
                let is_dir = file_type.is_dir();
                let ignored = ignored.contains(&name) || (!is_dir && name.starts_with('.'));
                entries.push(TreeNode::new(&path, name, is_dir, ignored));
            }
        }
        entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        self.children = Some(entries);
    }
}

fn refresh_loaded_children(node: &mut TreeNode, old: &TreeNode, ignored: &HashSet<String>) {
    let Some(old_children) = old.children.as_ref() else { return };
    node.children = None;
    node.load_children(ignored);
    let Some(children) = node.children.as_mut() else { return };
    for child in children {
        if let Some(previous) = old_children.iter().find(|item| item.path == child.path) {
            child.expanded = previous.expanded;
            if previous.children.is_some() {
                refresh_loaded_children(child, previous, ignored);
            }
        }
    }
}

pub enum FileAction {
    Open(PathBuf),
    Reveal(PathBuf),
    CopyPath(PathBuf),
    Copy(PathBuf),
    Cut(PathBuf),
    Paste(PathBuf),
    Delete(PathBuf),
}

pub struct FileTree {
    pub root: Option<PathBuf>,
    pub root_node: Option<TreeNode>,
    pub version: u64,
    pub scroll_id: Id,
}

impl FileTree {
    pub fn new() -> Self {
        Self {
            root: None,
            root_node: None,
            version: 0,
            scroll_id: Id::new("arther-explorer"),
        }
    }

    pub fn open_folder(&mut self, path: PathBuf) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace")
            .to_owned();
        let mut node = TreeNode::new(&path, name, true, false);
        node.load_children(ignored_dirs());
        node.expanded = true;
        self.root = Some(path);
        self.root_node = Some(node);
        self.version = self.version.wrapping_add(1);
    }

    pub fn refresh(&mut self) {
        if let Some(root) = self.root.clone() {
            let name = root
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("workspace")
                .to_owned();
            let mut node = TreeNode::new(&root, name, true, false);
            node.expanded = true;
            node.load_children(ignored_dirs());

            if let Some(old_root) = self.root_node.as_ref() {
                refresh_loaded_children(&mut node, old_root, ignored_dirs());
            }
            self.root_node = Some(node);
            self.version = self.version.wrapping_add(1);
        }
    }

    pub fn collapse_all(&mut self) {
        fn collapse(node: &mut TreeNode) {
            node.expanded = false;
            if let Some(children) = node.children.as_mut() {
                for child in children.iter_mut() {
                    collapse(child);
                }
            }
        }
        if let Some(root) = self.root_node.as_mut() {
            collapse(root);
            root.expanded = true;
        }
        self.version = self.version.wrapping_add(1);
    }

    pub fn draw(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        width: f32,
        active: Option<&Path>,
        now: f64,
    ) -> Option<FileAction> {
        let mut action = None;
        let mut node = self.root_node.take();
        if let Some(node) = node.as_mut() {
            egui::ScrollArea::vertical()
                .id_salt(self.scroll_id)
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let available = width.max(40.0);
                    ui.set_min_width(available);
                    self.draw_node(ui, theme, node, 0, available, active, now, &mut action);
                });
        }
        self.root_node = node;
        action
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_node(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        node: &mut TreeNode,
        depth: usize,
        width: f32,
        active: Option<&Path>,
        _now: f64,
        action: &mut Option<FileAction>,
    ) {
        let row_h = 26.0;
        let indent = 8.0 + depth as f32 * 14.0;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::click());
        let hovered = response.hovered();
        let hover_t = ui
            .ctx()
            .animate_bool_with_time(response.id.with("hover"), hovered, 0.14);

        let is_active = active.map(|p| p == node.path).unwrap_or(false);

        let painter = ui.painter().clone();
        if is_active {
            painter.rect_filled(
                Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), row_h - 3.0)),
                5.0,
                ca(theme.accent, 34),
            );
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.left() + 1.5, rect.top() + row_h * 0.5 - 7.0),
                    Vec2::new(2.0, 14.0),
                ),
                1.0,
                theme.accent,
            );
        } else if hover_t > 0.01 {
            painter.rect_filled(
                Rect::from_min_size(rect.left_top(), Vec2::new(rect.width(), row_h - 3.0)),
                5.0,
                ca(theme::c(0xFFFFFF), (10.0 * hover_t) as u8),
            );
        }

        if node.is_dir {
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.left() + indent - 6.0, rect.top() + 6.0),
                    Vec2::new(1.0, row_h - 14.0),
                ),
                0.0,
                ca(theme::c(0xFFFFFF), 12),
            );
        }

        let chevron_rect = Rect::from_center_size(
            Pos2::new(rect.left() + indent + 4.0, rect.top() + row_h * 0.5 - 1.0),
            Vec2::splat(15.0),
        );
        let mut chevron_clicked = false;
        if node.is_dir {
            let chevron = ui.interact(chevron_rect, response.id.with("chevron"), Sense::click());
            let t = ui
                .ctx()
                .animate_bool_with_time(response.id.with("open"), node.expanded, 0.22);
            if chevron.clicked() {
                chevron_clicked = true;
                toggle_dir(node);
            }
            let color = if hovered {
                theme.text_dim
            } else {
                theme.text_muted
            };
            let center = chevron_rect.center();
            let half = 5.5;

            if t < 0.98 {
                let a = ((1.0 - t) * 190.0) as u8;
                painter.add(egui::Shape::line(
                    vec![
                        center + Vec2::new(-half * 0.7, -half),
                        center + Vec2::new(half * 0.5, 0.0),
                        center + Vec2::new(-half * 0.7, half),
                    ],
                    Stroke::new(1.4, ca(color, a)),
                ));
            }
            if t > 0.02 {
                let a = (t * 190.0) as u8;
                painter.add(egui::Shape::line(
                    vec![
                        center + Vec2::new(-half, -half * 0.7),
                        center + Vec2::new(0.0, half * 0.5),
                        center + Vec2::new(half, -half * 0.7),
                    ],
                    Stroke::new(1.4, ca(color, a)),
                ));
            }
        }

        let glyph_rect = Rect::from_center_size(
            Pos2::new(rect.left() + indent + 21.0, rect.top() + row_h * 0.5 - 1.0),
            Vec2::splat(16.0),
        );
        if node.is_dir {
            let color = if node.expanded {
                theme.solar
            } else {
                theme::c(0xD7A96A)
            };
            widgets::folder_glyph(&painter, glyph_rect, node.expanded && node.children.is_some());
            let _ = color;
        } else {
            widgets::file_glyph(
                &painter,
                glyph_rect,
                Language::from_path(&node.path),
                node.ignored,
            );
        }

        let label_color = if node.ignored {
            theme.text_faint
        } else if is_active {
            mix(theme.text, theme.accent, 0.25)
        } else {
            mix(theme.text_muted, theme.text, hover_t)
        };
        painter.text(
            Pos2::new(rect.left() + indent + 33.0, rect.top() + row_h * 0.5 - 1.0),
            egui::Align2::LEFT_CENTER,
            &node.name,
            theme.medium(11.5),
            label_color,
        );

        if response.clicked() && !chevron_clicked {
            if node.is_dir {
                toggle_dir(node);
            } else {
                *action = Some(FileAction::Open(node.path.clone()));
            }
        }
        response.context_menu(|ui| {
            if ui
                .button(egui::RichText::new("Open").font(theme.medium(11.5)))
                .clicked()
            {
                *action = Some(FileAction::Open(node.path.clone()));
                ui.close();
            }
            ui.separator();
            if ui
                .button(egui::RichText::new("Copy").font(theme.medium(11.5)))
                .clicked()
            {
                *action = Some(FileAction::Copy(node.path.clone()));
                ui.close();
            }
            if ui
                .button(egui::RichText::new("Cut").font(theme.medium(11.5)))
                .clicked()
            {
                *action = Some(FileAction::Cut(node.path.clone()));
                ui.close();
            }
            let paste_target = if node.is_dir {
                node.path.clone()
            } else {
                node.path.parent().unwrap_or(&node.path).to_path_buf()
            };
            if ui
                .add_enabled(true, egui::Button::new(egui::RichText::new("Paste into folder").font(theme.medium(11.5))))
                .clicked()
            {
                *action = Some(FileAction::Paste(paste_target));
                ui.close();
            }
            if ui
                .button(egui::RichText::new("Copy path").font(theme.medium(11.5)))
                .clicked()
            {
                *action = Some(FileAction::CopyPath(node.path.clone()));
                ui.close();
            }
            if ui
                .button(egui::RichText::new("Reveal in Explorer").font(theme.medium(11.5)))
                .clicked()
            {
                *action = Some(FileAction::Reveal(node.path.clone()));
                ui.close();
            }
            ui.separator();
            if node.path.as_path() != self.root.as_deref().unwrap_or(Path::new(""))
                && ui
                    .button(egui::RichText::new("Delete").color(theme.error).font(theme.medium(11.5)))
                    .clicked()
            {
                *action = Some(FileAction::Delete(node.path.clone()));
                ui.close();
            }
        });

        if node.is_dir {
            if node.expanded {
                if let Some(children) = node.children.as_mut() {
                    for child in children.iter_mut() {
                        self.draw_node(
                            ui,
                            theme,
                            child,
                            depth + 1,
                            width,
                            active,
                            _now,
                            action,
                        );
                    }
                }
            }
        }
    }
}

fn toggle_dir(node: &mut TreeNode) {
    node.expanded = !node.expanded;
    if node.expanded {
        node.load_children(ignored_dirs());
    }
}

pub fn ignored_dirs() -> &'static HashSet<String> {
    static IGNORED: OnceLock<HashSet<String>> = OnceLock::new();
    IGNORED.get_or_init(|| {
        HashSet::from([
            ".git".to_owned(),
            "target".to_owned(),
            "node_modules".to_owned(),
            "__pycache__".to_owned(),
            ".svn".to_owned(),
            ".hg".to_owned(),
            ".venv".to_owned(),
            "venv".to_owned(),
        ])
    })
}

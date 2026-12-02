use super::*;

impl App {
    pub(crate) fn open_file(&mut self, path: &std::path::Path, goto: Option<usize>, announce: bool) -> usize {
        let path = path.to_path_buf();
        if let Some(index) = self.docs.iter().position(|d| d.path.as_deref() == Some(path.as_path())) {
            let tab = self
                .tabs
                .iter()
                .position(|t| *t == index)
                .unwrap_or(0);
            self.active_tab = tab;
            if let Some(line) = goto {
                if let Some(doc) = self.docs.get_mut(index) {
                    doc.goto_line(line);
                    let row = line as f32;
                    doc.scroll_target.y = (row * self.theme.line_height).max(0.0);
                }
            }
            return index;
        }
        match Document::open(&path, self.settings.tab_size as usize) {
            Ok(doc) => {
                self.settings.recent_files.retain(|p| p != &path);
                self.settings.recent_files.insert(0, path.clone());
                self.settings.recent_files.truncate(15);
                self.settings.save();
                let index = self.docs.len();
                self.docs.push(doc);
                self.tabs.push(index);
                self.active_tab = self.tabs.len() - 1;
                if let Some(line) = goto {
                    let doc = &mut self.docs[index];
                    doc.goto_line(line);
                    doc.scroll_target.y = (line as f32 * self.theme.line_height).max(0.0);
                }
                if announce {
                    self.toast(
                        format!("Opened {}", path.file_name().unwrap_or_default().to_string_lossy()),
                        Icon::File,
                    );
                }
                index
            }
            Err(e) => {
                self.toast(format!("Cannot open file: {e}"), Icon::Error);
                usize::MAX
            }
        }
    }

    pub(crate) fn new_file(&mut self) {
        let mut n = self.docs.len() + 1;
        while self.docs.iter().any(|d| d.name == format!("untitled-{n}")) {
            n += 1;
        }
        self.new_file_dialog = NewFileDialog {
            open: true,
            name: format!("untitled-{n}"),
            ext: "rs".into(),
            error: None,
            focus_pending: true,
        };
    }

    pub(crate) fn create_new_file(&mut self) {
        let name = self.new_file_dialog.name.trim().to_owned();
        let ext = self
            .new_file_dialog
            .ext
            .trim()
            .trim_start_matches('.')
            .trim()
            .to_owned();
        let valid_part = |s: &str| {
            !s.is_empty()
                && !s.ends_with('.')
                && !s.ends_with(' ')
                && !s.chars().any(|c| {
                    c.is_control()
                        || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
                })
        };
        if !valid_part(&name) || (!ext.is_empty() && !valid_part(&ext)) {
            self.new_file_dialog.error = Some(
                "Use a name without / \\ : * ? \" < > | and no trailing dot or space.".into(),
            );
            return;
        }
        let full = if ext.is_empty() {
            name
        } else {
            format!("{name}.{ext}")
        };
        let mut doc = Document::empty(self.settings.tab_size as usize);
        doc.name = full.clone();
        doc.lang = Language::from_path(Path::new(&full));
        doc.lines = vec![String::new()];
        doc.relex();
        self.new_file_dialog = NewFileDialog::default();
        let index = self.docs.len();
        self.docs.push(doc);
        self.tabs.push(index);
        self.active_tab = self.tabs.len() - 1;
        self.toast(format!("Created {full}"), Icon::Plus);
    }

    pub(crate) fn active_doc(&self) -> Option<&Document> {
        self.tabs.get(self.active_tab).map(|i| &self.docs[*i])
    }

    pub(crate) fn active_doc_mut(&mut self) -> Option<&mut Document> {
        let index = self.tabs.get(self.active_tab).copied()?;
        self.docs.get_mut(index)
    }

    pub(crate) fn active_path(&self) -> Option<PathBuf> {
        self.active_doc().and_then(|d| d.path.clone())
    }

    pub(crate) fn request_close_tab(&mut self, tab: usize) {
        let Some(doc_index) = self.tabs.get(tab).copied() else { return };
        let doc = &self.docs[doc_index];
        if doc.dirty {
            self.closing = Some(ConfirmClose {
                doc_index,
                name: doc.name.clone(),
            });
        } else {
            self.close_tab_immediate(tab);
        }
    }

    pub(crate) fn close_tab_immediate(&mut self, tab: usize) {
        if tab >= self.tabs.len() {
            return;
        }
        let doc_index = self.tabs.remove(tab);
        if let Some(path) = self.docs[doc_index].path.clone() {
            self.closed_paths.push(path);
            if self.closed_paths.len() > 20 {
                self.closed_paths.remove(0);
            }
        }

        if !self.tabs.contains(&doc_index) {
            self.docs.remove(doc_index);

            for t in self.tabs.iter_mut() {
                if *t > doc_index {
                    *t -= 1;
                }
            }
        }
        self.active_tab = self.active_tab.min(self.tabs.len().saturating_sub(1));
    }

    pub(crate) fn paste_explorer_item(&mut self, target_dir: &Path) {
        let Some((source, is_cut)) = self.file_clipboard.clone() else {
            self.toast("Explorer clipboard is empty", Icon::Warning);
            return;
        };
        if !source.exists() || !target_dir.is_dir() {
            self.toast("Source or destination no longer exists", Icon::Warning);
            self.file_clipboard = None;
            return;
        }
        if source == target_dir || target_dir.starts_with(&source) {
            self.toast("Cannot paste a folder into itself", Icon::Warning);
            return;
        }
        let Some(name) = source.file_name() else {
            self.toast("Cannot paste this item", Icon::Warning);
            return;
        };
        if is_cut && source.parent() == Some(target_dir) {
            self.toast("Item is already in this folder", Icon::Warning);
            return;
        }
        let destination = unique_destination(&target_dir.join(name));
        if is_cut && self.docs.iter().any(|doc| {
            doc.path.as_deref().is_some_and(|open_path| open_path == source.as_path() || open_path.starts_with(source.as_path()))
        }) {
            self.toast("Close files inside this folder before moving it", Icon::Warning);
            return;
        }
        let result = if is_cut {
            std::fs::rename(&source, &destination)
        } else {
            copy_path_recursive(&source, &destination)
        };
        if result.is_err() && destination.exists() {
            if destination.is_dir() { let _ = std::fs::remove_dir_all(&destination); }
            else { let _ = std::fs::remove_file(&destination); }
        }
        match result {
            Ok(()) => {
                if is_cut { self.file_clipboard = None; }
                self.tree.refresh();
                self.toast(if is_cut { "Item moved" } else { "Item pasted" }, Icon::Check);
            }
            Err(error) => self.toast(&format!("Paste failed: {error}"), Icon::Warning),
        }
    }

    pub(crate) fn delete_explorer_item(&mut self, path: &Path) {
        if self.docs.iter().any(|doc| {
            doc.path.as_deref().is_some_and(|open_path| open_path == path || open_path.starts_with(path))
        }) {
            self.toast("Close files inside this item before deleting it", Icon::Warning);
            return;
        }
        let result = if path.is_dir() {
            std::fs::remove_dir_all(path)
        } else {
            std::fs::remove_file(path)
        };
        match result {
            Ok(()) => {
                        if self.file_clipboard.as_ref().is_some_and(|(p, _)| p.as_path() == path || p.starts_with(path)) {
                    self.file_clipboard = None;
                }
                self.tree.refresh();
                self.toast("Item deleted", Icon::Trash);
            }
            Err(error) => self.toast(&format!("Delete failed: {error}"), Icon::Warning),
        }
    }

    pub(crate) fn save_active(&mut self) {
        let needs_path = self.active_doc().map(|doc| doc.path.is_none()).unwrap_or(false);
        if needs_path {
            self.save_as_active();
            return;
        }
        if let Some(doc) = self.active_doc_mut() {
            let name = doc.name.clone();
            match doc.save() {
                Ok(()) => self.toast(format!("Saved {name}"), Icon::Check),
                Err(e) => self.toast(format!("Could not save {name}: {e}"), Icon::Error),
            }
        }
    }

    pub(crate) fn save_as_active(&mut self) {
        let Some(doc) = self.active_doc() else { return };
        let name = doc.name.clone();
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Save As")
            .set_file_name(&name)
            .save_file()
        {
            let Some(doc) = self.active_doc_mut() else { return };
            match doc.save_as(path) {
                Ok(()) => {
                    let name = doc.name.clone();
                    self.toast(format!("Saved {name}"), Icon::Check);
                }
                Err(e) => self.toast(format!("Could not save: {e}"), Icon::Error),
            }
            self.rebuild_file_index();
        }
    }

    pub(crate) fn save_all(&mut self) {
        let mut saved = 0usize;
        let mut failed = 0usize;
        for doc in self.docs.iter_mut() {
            if !doc.dirty {
                continue;
            }
            if doc.path.is_none() {
                continue;
            }
            match doc.save() {
                Ok(()) => saved += 1,
                Err(_) => failed += 1,
            }
        }
        self.toast(
            if failed == 0 {
                format!("Saved {saved} file(s)")
            } else {
                format!("Saved {saved}, {failed} failed")
            },
            Icon::Check,
        );
    }

    pub(crate) fn open_workspace(&mut self, path: PathBuf, announce: bool) {
        if let Some(current) = self.tree.root.clone() {
            if current != path {
                self.workspace_back.push(current);
                if self.workspace_back.len() > 40 { self.workspace_back.remove(0); }
                self.workspace_forward.clear();
            }
        }
        self.set_workspace_root(path, announce);
    }

    pub(crate) fn set_workspace_root(&mut self, path: PathBuf, announce: bool) {
        self.tree.open_folder(path.clone());
        self.search.set_root(Some(path.clone()));
        self.toolchains.set_root(Some(path.clone()));
        self.scm.set_root(Some(path.clone()));
        self.scm.refresh();
        self.git_branch = self.scm.branch.clone();
        self.rebuild_file_index();
        self.settings.recent_folders.retain(|p| p != &path);
        self.settings.recent_folders.insert(0, path.clone());
        self.settings.recent_folders.truncate(12);
        self.settings.last_folder = Some(path);
        self.settings.save();
        if announce {
            self.toast("Workspace opened", Icon::Folder);
        }
    }

    pub(crate) fn navigate_workspace(&mut self, back: bool) {
        let target = if back { self.workspace_back.pop() } else { self.workspace_forward.pop() };
        let Some(target) = target else { return; };
        if let Some(current) = self.tree.root.clone() {
            let stack = if back { &mut self.workspace_forward } else { &mut self.workspace_back };
            stack.push(current);
        }
        self.set_workspace_root(target, true);
    }
}

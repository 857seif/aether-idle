use super::*;

impl App {
    pub(crate) fn command_entries(&self) -> Vec<PaletteEntry> {
        let mut entries = vec![
            PaletteEntry { title: "Copy Workspace Path".into(), category: "Navigation".into(), hint: "copy the open project folder".into(), keywords: "copy workspace root directory path".into(), action: Action::CopyWorkspacePath, icon: Icon::Copy, keycap: None },
            PaletteEntry { title: "Copy File Path".into(), category: "Editor".into(), hint: "copy the active file's absolute path".into(), keywords: "copy absolute filename location".into(), action: Action::CopyFilePath, icon: Icon::Copy, keycap: None },
            PaletteEntry { title: "Copy Relative File Path".into(), category: "Editor".into(), hint: "copy the active file path relative to the workspace".into(), keywords: "copy relative path".into(), action: Action::CopyRelativePath, icon: Icon::Copy, keycap: None },
            PaletteEntry { title: "Copy Selection".into(), category: "Editor".into(), hint: "copy selected source text".into(), keywords: "clipboard selected text".into(), action: Action::CopySelection, icon: Icon::Copy, keycap: None },
            PaletteEntry { title: "Copy Current Line".into(), category: "Editor".into(), hint: "copy the line containing the caret".into(), keywords: "clipboard line".into(), action: Action::CopyCurrentLine, icon: Icon::Copy, keycap: None },
            PaletteEntry { title: "Insert File Path".into(), category: "Editor".into(), hint: "insert the active file path at the caret".into(), keywords: "paste path filename".into(), action: Action::InsertFilePath, icon: Icon::File, keycap: None },
            PaletteEntry { title: "Toggle AI Assistant".into(), category: "View".into(), hint: "show or hide the AI panel".into(), keywords: "gemini assistant chat".into(), action: Action::ToggleAi, icon: Icon::Sparkle, keycap: Some("Ctrl 1") },
            PaletteEntry { title: "Toggle Outline".into(), category: "View".into(), hint: "expand or collapse the symbol outline".into(), keywords: "symbols structure outline".into(), action: Action::ToggleOutline, icon: Icon::Layers, keycap: None },
            PaletteEntry { title: "Jump to Matching Bracket".into(), category: "Editor".into(), hint: "move the caret to the matching bracket".into(), keywords: "parentheses braces brackets pair".into(), action: Action::JumpToMatchingBracket, icon: Icon::ArrowRight, keycap: None },
            PaletteEntry { title: "Select Current Line".into(), category: "Editor".into(), hint: "select the entire line under the caret".into(), keywords: "highlight line selection".into(), action: Action::SelectCurrentLine, icon: Icon::Check, keycap: None },
            PaletteEntry { title: "Fold Bracket Block".into(), category: "Editor".into(), hint: "collapse the block at the caret".into(), keywords: "fold collapse hide block bracket".into(), action: Action::FoldBlock, icon: Icon::Collapse, keycap: Some("Ctrl Shift [") },
            PaletteEntry { title: "Join Lines".into(), category: "Editor".into(), hint: "join the current line with the next".into(), keywords: "join merge lines".into(), action: Action::JoinLines, icon: Icon::Split, keycap: Some("Ctrl J") },
            PaletteEntry {
                title: "Languages & Toolchains".into(),
                category: "View".into(),
                hint: "install compilers and runtimes".into(),
                keywords: "languages toolchains compilers install python mingw gcc cargo rust node java go winget".into(),
                action: Action::Toolchains,
                icon: Icon::Layers,
                keycap: Some("Ctrl Shift X"),
            },
            PaletteEntry {
                title: "Toggle Terminal".into(),
                category: "View".into(),
                hint: "show or hide the terminal".into(),
                keywords: "terminal shell prompt command line".into(),
                action: Action::ToggleTerminal,
                icon: Icon::Terminal,
                keycap: Some("`"),
            },
            PaletteEntry {
                title: "Toggle Sidebar".into(),
                category: "View".into(),
                hint: "show or hide the explorer".into(),
                keywords: "sidebar explorer tree".into(),
                action: Action::ToggleSidebar,
                icon: Icon::Files,
                keycap: Some("B"),
            },
            PaletteEntry {
                title: "Save File".into(),
                category: "File".into(),
                hint: "save the current buffer".into(),
                keywords: "save write persist".into(),
                action: Action::Save,
                icon: Icon::Save,
                keycap: Some("S"),
            },
            PaletteEntry {
                title: "Save All Files".into(),
                category: "File".into(),
                hint: "save every open buffer".into(),
                keywords: "save all write persist everything".into(),
                action: Action::SaveAll,
                icon: Icon::Save,
                keycap: None,
            },
            PaletteEntry {
                title: "New File".into(),
                category: "File".into(),
                hint: "choose the file name and extension".into(),
                keywords: "new untitled buffer document".into(),
                action: Action::NewFile,
                icon: Icon::Plus,
                keycap: Some("N"),
            },
            PaletteEntry {
                title: "Open Folder…".into(),
                category: "File".into(),
                hint: "choose a workspace folder".into(),
                keywords: "open folder workspace directory project".into(),
                action: Action::OpenFolder,
                icon: Icon::Folder,
                keycap: None,
            },
            PaletteEntry {
                title: "Toggle Minimap".into(),
                category: "View".into(),
                hint: "show or hide the minimap".into(),
                keywords: "minimap overview scroll".into(),
                action: Action::ToggleMinimap,
                icon: Icon::Layout,
                keycap: Some("M"),
            },
            PaletteEntry {
                title: "Reveal Current File".into(),
                category: "File".into(),
                hint: "show in the system file manager".into(),
                keywords: "reveal explorer finder show path".into(),
                action: Action::RevealCurrent,
                icon: Icon::External,
                keycap: None,
            },
            PaletteEntry {
                title: "Find in File".into(),
                category: "Edit".into(),
                hint: "search inside the current file".into(),
                keywords: "find search match current document".into(),
                action: Action::FindInFile,
                icon: Icon::Search,
                keycap: Some("Ctrl F"),
            },
            PaletteEntry {
                title: "Replace in File".into(),
                category: "Edit".into(),
                hint: "find and replace inside the current file".into(),
                keywords: "replace substitute swap text current document".into(),
                action: Action::ReplaceInFile,
                icon: Icon::Search,
                keycap: Some("Ctrl H"),
            },
            PaletteEntry {
                title: "Refresh File Tree".into(),
                category: "View".into(),
                hint: "rescan the workspace".into(),
                keywords: "refresh reload rescan tree explorer".into(),
                action: Action::RefreshTree,
                icon: Icon::Refresh,
                keycap: Some("R"),
            },
            PaletteEntry {
                title: "Restart Terminal".into(),
                category: "Terminal".into(),
                hint: "kill and respawn the shell".into(),
                keywords: "restart reload terminal shell kill".into(),
                action: Action::RestartTerminal,
                icon: Icon::Refresh,
                keycap: None,
            },
            PaletteEntry {
                title: "Clear Terminal".into(),
                category: "Terminal".into(),
                hint: "clear the output buffer".into(),
                keywords: "clear terminal output wipe".into(),
                action: Action::ClearTerminal,
                icon: Icon::Trash,
                keycap: None,
            },
            PaletteEntry {
                title: "Reload File From Disk".into(),
                category: "File".into(),
                hint: "discard buffer and re-read".into(),
                keywords: "reload revert disk refresh file".into(),
                action: Action::ReloadFile,
                icon: Icon::Refresh,
                keycap: None,
            },
            PaletteEntry {
                title: "Increase Editor Font".into(),
                category: "Editor".into(),
                hint: "zoom in the code view".into(),
                keywords: "font size zoom bigger".into(),
                action: Action::IncreaseFont,
                icon: Icon::Plus,
                keycap: Some("+"),
            },
            PaletteEntry {
                title: "Decrease Editor Font".into(),
                category: "Editor".into(),
                hint: "zoom out the code view".into(),
                keywords: "font size zoom smaller".into(),
                action: Action::DecreaseFont,
                icon: Icon::Minus,
                keycap: Some("-"),
            },
            PaletteEntry {
                title: "Accent: Aurora".into(),
                category: "Appearance".into(),
                hint: "switch to mint neon".into(),
                keywords: "accent aurora mint green cyan theme color".into(),
                action: Action::SetAccent(Accent::Aurora),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Iris".into(),
                category: "Appearance".into(),
                hint: "switch to violet neon".into(),
                keywords: "accent iris violet purple theme color".into(),
                action: Action::SetAccent(Accent::Iris),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Solar".into(),
                category: "Appearance".into(),
                hint: "switch to amber neon".into(),
                keywords: "accent solar amber gold warm theme color".into(),
                action: Action::SetAccent(Accent::Solar),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Frost".into(),
                category: "Appearance".into(),
                hint: "switch to ice neon".into(),
                keywords: "accent frost ice blue cold theme color".into(),
                action: Action::SetAccent(Accent::Frost),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Rose".into(),
                category: "Appearance".into(),
                hint: "switch to rose pink blush".into(),
                keywords: "rose pink blush accent theme color".into(),
                action: Action::SetAccent(Accent::Rose),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Crimson".into(),
                category: "Appearance".into(),
                hint: "switch to crimson red ember".into(),
                keywords: "crimson red ember accent theme color".into(),
                action: Action::SetAccent(Accent::Crimson),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Amber".into(),
                category: "Appearance".into(),
                hint: "switch to amber gold warm".into(),
                keywords: "amber gold warm accent theme color".into(),
                action: Action::SetAccent(Accent::Amber),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Lime".into(),
                category: "Appearance".into(),
                hint: "switch to lime green fresh".into(),
                keywords: "lime green fresh accent theme color".into(),
                action: Action::SetAccent(Accent::Lime),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Teal".into(),
                category: "Appearance".into(),
                hint: "switch to teal turquoise sea".into(),
                keywords: "teal turquoise sea accent theme color".into(),
                action: Action::SetAccent(Accent::Teal),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Accent: Indigo".into(),
                category: "Appearance".into(),
                hint: "switch to indigo deep blue".into(),
                keywords: "indigo deep blue accent theme color".into(),
                action: Action::SetAccent(Accent::Indigo),
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Toggle Ambient Particles".into(),
                category: "Appearance".into(),
                hint: "drifting dust motes".into(),
                keywords: "particles dust ambient atmosphere".into(),
                action: Action::ToggleParticles,
                icon: Icon::Sparkle,
                keycap: None,
            },
            PaletteEntry {
                title: "Toggle Cinematic Animations".into(),
                category: "Appearance".into(),
                hint: "window motion and glow".into(),
                keywords: "animations motion cinematic transition".into(),
                action: Action::ToggleAnimations,
                icon: Icon::Sparkle,
                keycap: None,
            },
        ];

        let line_tools: [(&str, &str, &str, Action); 10] = [
            ("Sort Lines Ascending", "sort the selected lines, or the whole file", "sort order alphabetical lines", Action::SortLines(false)),
            ("Sort Lines Descending", "sort the selected lines in reverse", "sort reverse descending lines", Action::SortLines(true)),
            ("Reverse Lines", "reverse the order of the selected lines", "reverse flip lines order", Action::ReverseLines),
            ("Remove Duplicate Lines", "keep the first copy of each line", "unique duplicate dedupe lines", Action::UniqueLines),
            ("Remove Blank Lines", "delete empty lines in the selection or file", "blank empty lines remove", Action::RemoveBlankLines),
            ("Trim Trailing Whitespace", "strip spaces at the end of lines", "trim whitespace trailing spaces", Action::TrimTrailing),
            ("Transform to Uppercase", "make the selection UPPERCASE", "upper case capital letters", Action::ChangeCase(crate::doc::CaseMode::Upper)),
            ("Transform to Lowercase", "make the selection lowercase", "lower case small letters", Action::ChangeCase(crate::doc::CaseMode::Lower)),
            ("Transform to Title Case", "capitalise each word", "title case words capital", Action::ChangeCase(crate::doc::CaseMode::Title)),
            ("Transform to snake_case", "convert the selection to snake_case", "snake case underscore rename", Action::ChangeCase(crate::doc::CaseMode::Snake)),
        ];
        for (title, hint, keywords, action) in line_tools {
            entries.push(PaletteEntry {
                title: title.into(),
                category: "Editor".into(),
                hint: hint.into(),
                keywords: keywords.into(),
                action,
                icon: Icon::Split,
                keycap: None,
            });
        }
        entries.push(PaletteEntry {
            title: "Transform to camelCase".into(),
            category: "Editor".into(),
            hint: "convert the selection to camelCase".into(),
            keywords: "camel case rename".into(),
            action: Action::ChangeCase(crate::doc::CaseMode::Camel),
            icon: Icon::Split,
            keycap: None,
        });

        for (index, tool) in crate::toolchains::CATALOG.iter().enumerate() {
            entries.push(PaletteEntry {
                title: format!("Get {}", tool.name),
                category: "Toolchain".into(),
                hint: tool.what.into(),
                keywords: format!("{} {} {}", tool.name, tool.keys, tool.exe),
                action: Action::InstallToolchain(index),
                icon: Icon::Layers,
                keycap: None,
            });
        }
        entries
    }

    pub(crate) fn file_entries(&self) -> Vec<PaletteEntry> {
        let root = self.tree.root.clone();
        self.file_index
            .iter()
            .take(3500)
            .map(|path| {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file")
                    .to_owned();
                let relative = root
                    .as_ref()
                    .and_then(|root| path.strip_prefix(root).ok())
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| path.clone());
                PaletteEntry {
                    title: name,
                    category: relative
                        .parent()
                        .and_then(|p| p.to_str())
                        .map(|s| if s.is_empty() { "root".to_owned() } else { s.to_owned() })
                        .unwrap_or_else(|| "root".to_owned()),
                    hint: relative.display().to_string(),
                    keywords: relative.to_string_lossy().into_owned(),
                    action: Action::OpenFile(path.clone()),
                    icon: Icon::File,
                    keycap: None,
                }
            })
            .collect()
    }

    pub(crate) fn symbol_entries(&self) -> Vec<PaletteEntry> {
        let Some(doc) = self.active_doc() else {
            return Vec::new();
        };
        doc.symbols
            .iter()
            .map(|symbol| PaletteEntry {
                title: symbol.name.clone(),
                category: crate::highlight::Language::from_path(
                    std::path::Path::new(&doc.name),
                )
                .label()
                .to_owned(),
                hint: format!("line {}", symbol.line + 1),
                keywords: format!("{} symbol", symbol.name),
                action: Action::GotoLine(symbol.line),
                icon: match symbol.kind {
                    crate::highlight::Kind::Type => Icon::Blocks,
                    _ => Icon::Sparkle,
                },
                keycap: None,
            })
            .collect()
    }
}

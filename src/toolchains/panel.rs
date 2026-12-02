use super::*;

impl ToolchainsPanel {

    pub fn set_root(&mut self, root: Option<PathBuf>) {
        self.root = root;
        self.project_needs.clear();
        let Some(root) = self.root.clone() else {
            return;
        };
        let markers: &[(&str, &[&str])] = &[
            ("Cargo.toml", &["cargo"]),
            ("go.mod", &["go"]),
            ("package.json", &["node"]),
            ("tsconfig.json", &["tsc"]),
            ("requirements.txt", &["python"]),
            ("pyproject.toml", &["python"]),
            ("setup.py", &["python"]),
            ("pom.xml", &["javac"]),
            ("build.gradle", &["javac"]),
            ("build.gradle.kts", &["javac"]),
            ("CMakeLists.txt", &["cmake", "gcc"]),
            ("Makefile", &["make"]),
            ("pubspec.yaml", &["flutter"]),
            ("Gemfile", &["ruby"]),
            ("composer.json", &["php"]),
            ("*.sln", &["dotnet"]),
            ("main.rs", &["cargo"]),
        ];
        let mut wanted: Vec<&str> = Vec::new();
        for (marker, exes) in markers {
            let hit = if let Some(name) = marker.strip_prefix("*.") {
                std::fs::read_dir(&root)
                    .map(|entries| {
                        entries.flatten().any(|entry| {
                            entry
                                .path()
                                .extension()
                                .and_then(|ext| ext.to_str())
                                == Some(name)
                        })
                    })
                    .unwrap_or(false)
            } else {
                root.join(marker).exists()
            };
            if hit {
                for exe in *exes {
                    if !wanted.contains(exe) {
                        wanted.push(exe);
                    }
                }
            }
        }
        for exe in wanted {
            if let Some(index) = CATALOG.iter().position(|tool| tool.exe == exe) {
                self.project_needs.push(index);
            }
        }
    }

    pub fn rescan(&mut self) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.status = vec![Status::default(); CATALOG.len()];
        let (tx, rx) = channel();
        self.scan_rx = Some(rx);
        std::thread::spawn(move || {
            for (index, tool) in CATALOG.iter().enumerate() {
                let _ = tx.send(ScanMsg::Item(index, probe(tool)));
            }
            let winget = run_capture("winget", &["--version"], Duration::from_millis(1800))
                .filter(|(ok, _)| *ok)
                .map(|(_, text)| first_line(&text))
                .filter(|v| !v.is_empty());
            let _ = tx.send(ScanMsg::Winget(winget));
            let choco = run_capture("choco", &["--version"], Duration::from_millis(1800))
                .filter(|(ok, _)| *ok)
                .or_else(|| {

                    run_capture(
                        r"C:\ProgramData\chocolatey\bin\choco.exe",
                        &["--version"],
                        Duration::from_millis(1800),
                    )
                })
                .filter(|(ok, _)| *ok)
                .map(|(_, text)| first_line(&text))
                .filter(|v| !v.is_empty());
            let _ = tx.send(ScanMsg::Choco(choco));
            let _ = tx.send(ScanMsg::Done);
        });
    }

    pub(crate) fn pump(&mut self) {
        if let Some(rx) = self.scan_rx.take() {
            let mut done = false;
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    ScanMsg::Item(index, status) => {
                        if let Some(slot) = self.status.get_mut(index) {
                            *slot = status.unwrap_or_default();
                        }
                    }
                    ScanMsg::Winget(version) => self.winget = version,
                    ScanMsg::Choco(version) => self.choco = version,
                    ScanMsg::Done => done = true,
                }
            }
            if done {
                self.scanning = false;
                self.scanned = true;
            } else {
                self.scan_rx = Some(rx);
            }
        }

        let mut failure_notice = None;
        if let Some(job) = self.job.as_mut() {
            if job.state == JobState::Running {
                let mut finished = None;
                while let Ok(msg) = job.rx.try_recv() {
                    match msg {
                        JobMsg::Line(line) => job.push(line),
                        JobMsg::Done(ok, code) => finished = Some((ok, code)),
                    }
                }
                if let Some((ok, code)) = finished {
                    job.state = if ok { JobState::Ok } else { JobState::Failed };
                    job.exit = code;
                    if !ok {
                        failure_notice = Some(match job.method {
                            Method::Winget => "winget failed · try cmd or Auto below".to_owned(),
                            Method::Chocolatey => {
                                "Chocolatey failed · try cmd or the download page".to_owned()
                            }
                            Method::Cmd => "Direct install failed · see log, or try the page".to_owned(),
                            _ => "Install failed · try another method below".to_owned(),
                        });
                    }
                }
            }
        }
        if let Some(text) = failure_notice {
            self.set_notice(text);
        }
        if !self.job_rescanned
            && matches!(self.job.as_ref().map(|j| j.state), Some(JobState::Ok))
            && !self.scanning
        {

            if self.job.as_ref().map(|j| j.started.elapsed() > Duration::from_millis(900)).unwrap_or(false)
            {
                self.job_rescanned = true;
                self.rescan();
            }
        }

        if self.job_rescanned && !self.scanning && self.job.is_some() {
            if let Some(next) = self.install_queue.pop_front() {
                self.job = None;
                self.job_rescanned = false;
                self.begin_install(next);
            }
        }
    }

    pub(crate) fn set_notice(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), Instant::now()));
    }

    #[allow(dead_code)]
    pub(crate) fn node_ready(&self) -> bool {
        CATALOG
            .iter()
            .position(|entry| entry.exe == "node")
            .and_then(|i| self.status.get(i))
            .and_then(|status| status.version.as_ref())
            .is_some()
    }

    pub fn install(&mut self, index: usize) {
        self.begin_install(index);
    }

    pub(crate) fn begin_install(&mut self, index: usize) {
        if self.job.is_some() {
            if !self.install_queue.contains(&index) {
                self.install_queue.push_back(index);
            }
            return;
        }
        let Some(tool) = CATALOG.get(index) else {
            return;
        };

        if self.scanning {
            self.set_notice("Checking available installers… try again shortly");
            return;
        }

        let _ = (self.method, self.winget.is_some(), self.choco.is_some());
        open_url(tool.url);
        self.set_notice("Opened the official download page");
    }

    pub(crate) fn matching(&self) -> Vec<usize> {
        let mut found: Vec<usize> = CATALOG
            .iter()
            .enumerate()
            .filter(|(index, _)| match self.filter {
                Filter::All => true,
                Filter::Ready => self.status.get(*index).and_then(|s| s.version.as_ref()).is_some(),
                Filter::Missing => self.status.get(*index).and_then(|s| s.version.as_ref()).is_none(),
                Filter::Project => self.project_needs.contains(index),
            })
            .map(|(index, _)| index)
            .collect();
        if matches!(self.filter, Filter::Project) {
            found.sort_by_key(|index| {
                self.project_needs
                    .iter()
                    .position(|need| need == index)
                    .unwrap_or(usize::MAX)
            });
        }
        found
    }

    pub fn draw(&mut self, ui: &mut Ui, theme: &Theme, rect: Rect) {
        self.pump();
        if !self.scanned && !self.scanning && self.scan_rx.is_none() {
            self.rescan();
        }

        let painter = ui.painter().clone();

        let status_y = rect.top() + 14.0;

        let matches = self.matching();
        let installed = matches
            .iter()
            .filter(|index| self.status[**index].version.is_some())
            .count();

        let notice = self
            .notice
            .as_ref()
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(7))
            .map(|(text, _)| text.clone());
        if notice.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        } else {
            self.notice = None;
        }
        let (scan_text, status_color) = if let Some(text) = notice {
            (clip(&text, 34), theme.warning)
        } else if self.scanning {
            ("scanning PATH…".to_owned(), theme.text_faint)
        } else {
            (
                format!("{} shown · {} installed", matches.len(), installed),
                theme.text_faint,
            )
        };
        painter.text(
            Pos2::new(rect.left() + 13.0, status_y),
            Align2::LEFT_BOTTOM,
            scan_text,
            theme.ui(9.5),
            status_color,
        );

        let filter_row = Rect::from_min_size(
            Pos2::new(rect.left() + 12.0, status_y + 8.0),
            Vec2::new(rect.width() - 24.0, 19.0),
        );
        let ready_count = self.status.iter().filter(|s| s.version.is_some()).count();
        let filters = [
            (Filter::All, "All", CATALOG.len(), theme.iris),
            (Filter::Ready, "Ready", ready_count, theme.success),
            (Filter::Missing, "Missing", CATALOG.len() - ready_count, theme.warning),
            (
                Filter::Project,
                "Project",
                self.project_needs.len(),
                theme.accent,
            ),
        ];
        let chip_w = (filter_row.width() - 12.0) / filters.len() as f32;
        for (i, (filter, label, count, tint)) in filters.iter().enumerate() {
            let chip = Rect::from_min_size(
                Pos2::new(
                    filter_row.left() + i as f32 * (chip_w + 4.0),
                    filter_row.top(),
                ),
                Vec2::new(chip_w, filter_row.height()),
            );
            let selected = self.filter == *filter;
            let resp = ui.interact(chip, Id::new(("arther-toolchains-filter", i)), Sense::click());
            let hover = resp.hovered();
            painter.rect_filled(
                chip,
                5.0,
                if selected {
                    ca(*tint, 50)
                } else if hover {
                    ca(Color32::WHITE, 14)
                } else {
                    ca(theme::c(0xFFFFFF), 5)
                },
            );
            painter.rect_stroke(
                chip,
                5.0,
                Stroke::new(
                    1.0,
                    if selected { ca(*tint, 190) } else { theme.hairline },
                ),
                StrokeKind::Inside,
            );
            let text = format!("{label} {count}");
            painter.text(
                chip.center(),
                Align2::CENTER_CENTER,
                text,
                theme.medium(8.5),
                if selected {
                    *tint
                } else if hover {
                    theme.text
                } else {
                    theme.text_muted
                },
            );
            if resp.clicked() {
                self.filter = *filter;
            }
        }

        let mut content_bottom = filter_row.bottom();
        let mut project_install: Option<usize> = None;
        if !self.project_needs.is_empty() {
            let banner = Rect::from_min_size(
                Pos2::new(rect.left() + 10.0, filter_row.bottom() + 5.0),
                Vec2::new(rect.width() - 20.0, 26.0),
            );
            crate::fx::glass(&painter, banner, 8.0, theme, 0.85);
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(banner.left(), banner.top()),
                    Vec2::new(2.0, banner.height()),
                ),
                1.0,
                theme.accent,
            );
            widgets::icon(
                &painter,
                Rect::from_center_size(
                    Pos2::new(banner.left() + 16.0, banner.center().y),
                    Vec2::splat(13.0),
                ),
                Icon::Sparkle,
                theme.solar,
            );
            let names: Vec<&str> = self
                .project_needs
                .iter()
                .take(3)
                .filter_map(|i| CATALOG.get(*i).map(|tool| tool.name))
                .collect();
            let mut label = format!("PROJECT NEEDS · {}", names.join(" · "));
            if self.project_needs.len() > 3 {
                label.push_str(&format!(" +{}", self.project_needs.len() - 3));
            }
            painter.text(
                Pos2::new(banner.left() + 28.0, banner.center().y),
                Align2::LEFT_CENTER,
                clip(&label, 24),
                theme.semibold(8.5),
                theme.text_dim,
            );
            let missing: Vec<usize> = self
                .project_needs
                .iter()
                .copied()
                .filter(|i| {
                    self.status
                        .get(*i)
                        .and_then(|s| s.version.as_ref())
                        .is_none()
                })
                .collect();
            let btn = Rect::from_center_size(
                Pos2::new(banner.right() - 38.0, banner.center().y),
                Vec2::new(62.0, 18.0),
            );
            let resp = ui.interact(btn, Id::new("arther-toolchains-project"), Sense::click());
            let hover = resp.hovered() && !missing.is_empty();
            painter.rect_filled(btn, 5.0, ca(theme.accent, if hover { 60 } else { 32 }));
            painter.rect_stroke(
                btn,
                5.0,
                Stroke::new(1.0, ca(theme.accent, if hover { 190 } else { 100 })),
                StrokeKind::Inside,
            );
            painter.text(
                btn.center(),
                Align2::CENTER_CENTER,
                if missing.is_empty() { "Ready" } else { "Get" },
                theme.medium(8.5),
                if missing.is_empty() {
                    theme.success
                } else {
                    theme.accent
                },
            );
            if resp.clicked() {
                if let Some(index) = missing.first() {
                    project_install = Some(*index);
                } else {
                    self.filter = Filter::Project;
                }
            }
            content_bottom = banner.bottom();
        }

        let job_h = if self.job.is_some() { JOB_H } else { 0.0 };
        let mut list = Rect::from_min_max(
            Pos2::new(rect.left() + 6.0, content_bottom + 6.0),
            Pos2::new(rect.right() - 6.0, rect.bottom() - 8.0 - job_h),
        );
        if list.height() < 40.0 {
            list.max.y = list.min.y + 40.0;
        }

        let mut install_click: Option<usize> = None;
        let mut open_click: Option<&'static str> = None;

        let builder = egui::UiBuilder::new()
            .max_rect(list)
            .layout(egui::Layout::top_down(egui::Align::LEFT))
            .id_salt("arther-toolchains-list");
        let mut child = ui.new_child(builder);
        ScrollArea::vertical()
            .id_salt("arther-toolchains-scroll")
            .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                if matches.is_empty() {
                    ui.add_space(18.0);
                    ui.painter().text(
                        Pos2::new(list.center().x, list.top() + 18.0),
                        Align2::CENTER_TOP,
                        "No tools in this filter",
                        theme.medium(11.5),
                        theme.text_muted,
                    );
                    ui.painter().text(
                        Pos2::new(list.center().x, list.top() + 38.0),
                        Align2::CENTER_TOP,
                        "Switch to All above, or search with Ctrl+P",
                        theme.ui(10.0),
                        theme.text_faint,
                    );
                }

                for &index in &matches {
                    let tool = &CATALOG[index];
                    let status = &self.status[index];
                    let is_installed = status.version.is_some();
                    let busy = self.job.as_ref().map(|j| j.tool == index).unwrap_or(false);

                    let (r, response) =
                        ui.allocate_exact_size(Vec2::new(list.width(), ROW_H), Sense::click());
                    let row = Rect::from_min_size(r.left_top(), r.size());
                    let p = ui.painter();
                    if response.hovered() {
                        p.rect_filled(row.shrink2(Vec2::new(2.0, 1.0)), 8.0, ca(Color32::WHITE, 8));
                    }

                    let tile = Rect::from_center_size(
                        Pos2::new(row.left() + 24.0, row.center().y),
                        Vec2::splat(28.0),
                    );
                    let tint = tool_color(tool);

                    p.rect_filled(
                        Rect::from_min_size(
                            row.left_top() + Vec2::new(2.0, 8.0),
                            Vec2::new(2.0, ROW_H - 16.0),
                        ),
                        1.0,
                        ca(tint, if is_installed { 190 } else { 90 }),
                    );
                    p.rect_filled(tile, 8.0, ca(tint, 34));
                    p.rect_stroke(tile, 8.0, Stroke::new(1.0, ca(tint, 110)), StrokeKind::Inside);
                    p.text(
                        tile.center(),
                        Align2::CENTER_CENTER,
                        tool.name.chars().next().unwrap_or('?'),
                        theme.mono_bold(11.5),
                        tint,
                    );

                    let name_color = if response.hovered() {
                        theme.text
                    } else {
                        theme.text_dim
                    };
                    let name_galley =
                        p.layout_no_wrap(tool.name.to_owned(), theme.semibold(12.0), name_color);
                    p.galley(
                        Pos2::new(row.left() + 46.0, row.top() + 7.0),
                        name_galley.clone(),
                        name_color,
                    );

                    let cat_label = tool_category(tool);
                    let cat_galley =
                        p.layout_no_wrap(cat_label.to_owned(), theme.ui(7.0), ca(tint, 230));
                    let cat_x = row.left() + 52.0 + name_galley.size().x;
                    if cat_x + cat_galley.size().x + 12.0 < row.right() - 78.0 {
                        let cat_rect = Rect::from_min_size(
                            Pos2::new(cat_x, row.top() + 8.0),
                            Vec2::new(cat_galley.size().x + 10.0, 13.0),
                        );
                        p.rect_filled(cat_rect, 4.0, ca(tint, 28));
                        p.galley(
                            cat_rect.left_top() + Vec2::new(5.0, 1.0),
                            cat_galley,
                            ca(tint, 230),
                        );
                    }
                    let sub = if let Some(version) = &status.version {
                        version.clone()
                    } else if let Some(needs) = tool.needs {
                        format!("needs {needs} · {}", tool.what)
                    } else {
                        tool.what.to_owned()
                    };
                    let sub_color = if is_installed { theme.text_muted } else { theme.text_faint };
                    p.text(
                        Pos2::new(row.left() + 46.0, row.top() + 28.0),
                        Align2::LEFT_TOP,
                        clip(&sub, 34),
                        theme.ui(9.5),
                        sub_color,
                    );

                    if is_installed {
                        p.circle_filled(
                            Pos2::new(row.right() - 56.0, row.center().y),
                            3.2,
                            theme.success,
                        );
                        p.text(
                            Pos2::new(row.right() - 49.0, row.center().y),
                            Align2::LEFT_CENTER,
                            "Ready",
                            theme.medium(9.5),
                            theme.success,
                        );
                    } else {
                        let btn = Rect::from_center_size(
                            Pos2::new(row.right() - 40.0, row.center().y),
                            Vec2::new(64.0, 24.0),
                        );
                        let btn_id = Id::new(("arther-toolchain-install", index));
                        let bresp = ui.interact(btn, btn_id, Sense::click());
                        let (label, enabled) = if busy {
                            ("Installing…", false)
                        } else {
                            ("Get", true)
                        };
                        let hover = bresp.hovered() && enabled;
                        let fill = if hover {
                            ca(theme.accent, 52)
                        } else {
                            ca(theme.accent, 30)
                        };
                        p.rect_filled(btn, 7.0, fill);
                        p.rect_stroke(
                            btn,
                            7.0,
                            Stroke::new(1.0, ca(theme.accent, if hover { 140 } else { 70 })),
                            StrokeKind::Inside,
                        );
                        p.text(
                            btn.center(),
                            Align2::CENTER_CENTER,
                            label,
                            theme.medium(10.0),
                            if enabled { theme.accent } else { theme.text_muted },
                        );
                        if bresp.clicked() && enabled {
                            if tool.winget.is_some() || tool.npm.is_some() {
                                install_click = Some(index);
                            } else {
                                open_click = Some(tool.url);
                            }
                        }
                        if hover {
                            let mut tip = "Open the official download page".to_owned();
                            if let Some(needs) = tool.needs {
                                tip.push_str(&format!(" · needs {needs}"));
                            }
                            widgets::tooltip_at(ui.ctx(), theme, btn, &tip);
                        }
                    }

                    if response.clicked() {
                        open_click = Some(tool.url);
                    }
                    ui.add_space(1.0);
                }
                ui.add_space(6.0);
            });

        if let Some(index) = install_click {
            self.begin_install(index);
        }
        if let Some(index) = project_install {
            let missing: Vec<usize> = self
                .project_needs
                .iter()
                .copied()
                .filter(|i| {
                    self.status
                        .get(*i)
                        .and_then(|s| s.version.as_ref())
                        .is_none()
                })
                .collect();
            for &other in &missing {
                if other != index {
                    self.begin_install(other);
                }
            }
            self.begin_install(index);
        }
        if let Some(url) = open_click {
            open_url(url);
        }

        if self.job.is_some() {
            self.draw_job(ui, theme, rect);
        }
    }

    pub(crate) fn draw_job(&mut self, ui: &mut Ui, theme: &Theme, rect: Rect) {
        let Some(job) = self.job.as_mut() else {
            return;
        };
        let painter = ui.painter().clone();
        let card = Rect::from_min_max(
            Pos2::new(rect.left() + 10.0, rect.bottom() - JOB_H + 2.0),
            Pos2::new(rect.right() - 10.0, rect.bottom() - 8.0),
        );
        crate::fx::glass(&painter, card, 10.0, theme, 0.92);
        let method_tint = match job.method {
            Method::Winget => theme.accent,
            Method::Chocolatey => theme.solar,
            Method::Cmd => theme.iris,
            _ => theme.accent,
        };
        painter.rect_stroke(
            card,
            10.0,
            Stroke::new(1.0, ca(method_tint, 110)),
            StrokeKind::Inside,
        );

        let method_label = match job.method {
            Method::Auto => "auto",
            Method::Winget => "winget",
            Method::Chocolatey => "choco",
            Method::Cmd => "direct",
            Method::Page => "page",
        };
        let (title, color) = match job.state {
            JobState::Running => (
                format!("Installing {} · {}", job.title, method_label),
                theme.accent,
            ),
            JobState::Ok => (
                format!("{} installed · {}", job.title, method_label),
                theme.success,
            ),
            JobState::Failed => (
                format!("{} failed ({}, exit {})", job.title, method_label, job.exit),
                theme.error,
            ),
            JobState::Cancelled => (format!("{} cancelled", job.title), theme.text_muted),
        };

        if job.state == JobState::Running {
            let t = ui.input(|i| i.time) as f32;
            let center = Pos2::new(card.left() + 16.0, card.top() + 17.0);
            for k in 0..10 {
                let angle = t * 3.2 + k as f32 * (std::f32::consts::TAU / 10.0);
                let pos = center + Vec2::angled(angle) * 6.0;
                let mix = k as f32 / 9.0;
                let dot = theme::mix(theme.accent, theme.iris, mix);
                let dot = theme::mix(dot, theme.solar, mix * 0.45);
                painter.circle_filled(pos, 1.3 + mix, ca(dot, 100 + (k * 12) as u8));
            }
            let shimmer = Rect::from_min_size(
                Pos2::new(card.left() + 10.0, card.top() + 30.0),
                Vec2::new(
                    (card.width() - 20.0) * ((t * 0.7).sin().abs()),
                    1.5,
                ),
            );
            painter.rect_filled(shimmer, 0.0, ca(theme.iris, 130));
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        } else {
            let icon = if job.state == JobState::Ok {
                Icon::Check
            } else {
                Icon::Warning
            };
            widgets::icon(
                &painter,
                Rect::from_center_size(
                    Pos2::new(card.left() + 17.0, card.top() + 17.0),
                    Vec2::splat(13.0),
                ),
                icon,
                color,
            );
        }

        painter.text(
            Pos2::new(card.left() + 29.0, card.top() + 10.0),
            Align2::LEFT_TOP,
            &title,
            theme.semibold(11.5),
            color,
        );

        let close = Rect::from_center_size(
            Pos2::new(card.right() - 15.0, card.top() + 17.0),
            Vec2::splat(20.0),
        );
        let close_resp = ui.interact(close, Id::new("arther-toolchain-job-close"), Sense::click());
        if close_resp.hovered() {
            painter.rect_filled(close, 5.0, ca(Color32::WHITE, 12));
        }
        widgets::icon(
            &painter,
            close.shrink(5.0),
            Icon::Close,
            if close_resp.hovered() { theme.text } else { theme.text_muted },
        );
        if close_resp.clicked() {
            self.job = None;
            return;
        }

        if job.state == JobState::Running {
            let cancel = Rect::from_center_size(
                Pos2::new(card.right() - 48.0, card.top() + 17.0),
                Vec2::new(44.0, 20.0),
            );
            let resp = ui.interact(cancel, Id::new("arther-toolchain-cancel"), Sense::click());
            if resp.hovered() {
                painter.rect_filled(cancel, 5.0, ca(theme.error, 34));
            }
            painter.text(
                cancel.center(),
                Align2::CENTER_CENTER,
                "Cancel",
                theme.medium(9.0),
                if resp.hovered() { theme.error } else { theme.text_muted },
            );
            if resp.clicked() {
                job.state = JobState::Cancelled;
                job.cancel.store(true, Ordering::SeqCst);
                if let Ok(mut slot) = job.child.lock() {
                    if let Some(mut child) = slot.take() {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                }
                return;
            }
        }

        let has_footer = job.state != JobState::Running;
        let log_rect = Rect::from_min_max(
            Pos2::new(card.left() + 10.0, card.top() + 32.0),
            Pos2::new(
                card.right() - 10.0,
                card.bottom() - if has_footer { 26.0 } else { 8.0 },
            ),
        );
        painter.rect_filled(log_rect, 6.0, ca(Color32::BLACK, 70));
        let clip_before = ui.clip_rect();
        ui.set_clip_rect(log_rect.intersect(clip_before));

        if job.lines.is_empty() {
            painter.text(
                Pos2::new(log_rect.left() + 8.0, log_rect.top() + 7.0),
                Align2::LEFT_TOP,
                match job.state {
                    JobState::Running => "starting…",
                    JobState::Ok => "done · restart ARther to pick up PATH changes",
                    _ => "no output",
                },
                theme.mono(9.0),
                theme.text_faint,
            );
        } else {
            let max_lines = ((log_rect.height() / 12.0).floor() as usize).max(1);
            let start = job.lines.len().saturating_sub(max_lines);
            for (row, line) in job.lines.iter().skip(start).enumerate() {
                let y = log_rect.top() + 5.0 + row as f32 * 12.0;
                painter.text(
                    Pos2::new(log_rect.left() + 8.0, y),
                    Align2::LEFT_TOP,
                    line,
                    theme.mono(9.0),
                    theme.text_dim,
                );
            }
        }
        ui.set_clip_rect(clip_before);

        if has_footer {
            let footer_top = card.bottom() - 24.0;
            painter.line_segment(
                [
                    Pos2::new(card.left() + 10.0, footer_top),
                    Pos2::new(card.right() - 10.0, footer_top),
                ],
                Stroke::new(1.0, theme.hairline),
            );
            let hint = if job.state == JobState::Ok {
                "Restart ARther to refresh PATH"
            } else if job.state == JobState::Failed {
                "Try a different method:"
            } else {
                "Nothing was changed."
            };
            painter.text(
                Pos2::new(card.left() + 10.0, footer_top + 12.0),
                Align2::LEFT_TOP,
                hint,
                theme.ui(8.5),
                theme.text_faint,
            );
            if job.state == JobState::Failed || job.state == JobState::Cancelled {
                let btn = Rect::from_center_size(
                    Pos2::new(card.right() - 44.0, footer_top + 10.0),
                    Vec2::new(66.0, 18.0),
                );
                let resp = ui.interact(btn, Id::new("arther-toolchain-page"), Sense::click());
                let hover = resp.hovered();
                painter.rect_filled(
                    btn,
                    5.0,
                    ca(theme.accent, if hover { 52 } else { 28 }),
                );
                painter.rect_stroke(
                    btn,
                    5.0,
                    Stroke::new(1.0, ca(theme.accent, if hover { 150 } else { 80 })),
                    StrokeKind::Inside,
                );
                painter.text(
                    btn.center(),
                    Align2::CENTER_CENTER,
                    "Open page",
                    theme.medium(8.5),
                    if hover { theme.text } else { theme.accent },
                );
                if resp.clicked() {
                    if let Some(tool) = CATALOG.get(job.tool) {
                        open_url(tool.url);
                    }
                }
            }
        }
    }
}

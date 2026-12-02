use super::*;


pub(crate) fn unique_destination(candidate: &Path) -> PathBuf {
    if !candidate.exists() { return candidate.to_path_buf(); }
    let parent = candidate.parent().unwrap_or_else(|| Path::new("."));
    let stem = candidate.file_stem().and_then(|s| s.to_str()).unwrap_or("item");
    let ext = candidate.extension().and_then(|s| s.to_str());
    for index in 1..10_000 {
        let name = match ext {
            Some(ext) => format!("{stem} copy {index}.{ext}"),
            None => format!("{stem} copy {index}"),
        };
        let path = parent.join(name);
        if !path.exists() { return path; }
    }
    parent.join(format!("{stem} copy"))
}

pub(crate) fn copy_path_recursive(source: &Path, destination: &Path) -> std::io::Result<()> {
    let metadata = std::fs::symlink_metadata(source)?;
    if metadata.is_dir() {
        std::fs::create_dir(destination)?;
        for entry in std::fs::read_dir(source)? {
            let entry = entry?;
            copy_path_recursive(&entry.path(), &destination.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(source, destination).map(|_| ())
    }
}

pub(crate) fn draw_right_chip(
    painter: &egui::Painter,
    theme: &Theme,
    right_x: f32,
    cy: f32,
    text: &str,
    dot: Option<Color32>,
) -> f32 {
    let font = theme.ui(10.0);
    let size = painter
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size();
    let pad = 10.0;
    let dot_w = if dot.is_some() { 12.0 } else { 0.0 };
    let width = size.x + pad * 2.0 + dot_w;
    let rect = Rect::from_min_size(
        Pos2::new(right_x - width, cy - 9.0),
        Vec2::new(width, 18.0),
    );
    painter.rect_filled(rect, 9.0, ca(Color32::WHITE, 8));
    painter.rect_stroke(
        rect,
        9.0,
        Stroke::new(1.0, theme.hairline),
        egui::StrokeKind::Inside,
    );
    let mut tx = rect.left() + pad;
    if let Some(color) = dot {
        painter.circle_filled(Pos2::new(tx + 3.0, cy), 2.5, color);
        tx += dot_w;
    }
    painter.text(
        Pos2::new(tx, cy + 0.5),
        Align2::LEFT_CENTER,
        text,
        font,
        theme.text_muted,
    );
    rect.left() - 14.0
}

pub(crate) fn section_header(
    painter: &egui::Painter,
    theme: &Theme,
    left: f32,
    right: f32,
    y: f32,
    label: &str,
) -> f32 {
    painter.text(
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        label,
        theme.semibold(9.0),
        theme.text_faint,
    );
    fx::hgrad(
        painter,
        Rect::from_min_size(
            Pos2::new(left + 72.0, y),
            Vec2::new(right - (left + 72.0), 1.0),
        ),
        ca(Color32::WHITE, 22),
        Color32::TRANSPARENT,
    );
    y
}

pub(crate) fn setting_toggle(
    ui: &mut Ui,
    painter: &egui::Painter,
    theme: &Theme,
    sheet: Rect,
    y: f32,
    label: &str,
    hint: &str,
    value: &mut bool,
) -> f32 {
    let x = sheet.left() + 26.0;
    let right = sheet.right() - 26.0;
    painter.text(
        Pos2::new(x, y),
        Align2::LEFT_TOP,
        label,
        theme.medium(12.0),
        theme.text,
    );
    painter.text(
        Pos2::new(x, y + 15.0),
        Align2::LEFT_TOP,
        hint,
        theme.ui(9.5),
        theme.text_muted,
    );
    let track = Rect::from_min_size(Pos2::new(right - 36.0, y + 2.0), Vec2::new(36.0, 20.0));
    let response = ui.interact(track, Id::new(("setting-toggle", label)), Sense::click());
    if pressed_at(ui.ctx(), track, sheet) {
        *value = !*value;
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("switch"), *value, 0.22);
    widgets::switch_at(painter, track, *value, &theme, t);
    y + 42.0
}

pub(crate) fn ctx_of(ui: &Ui) -> &Context {
    ui.ctx()
}

pub(crate) fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    theme::mix(a, b, t)
}

pub(crate) fn active_language_label(app: &App) -> String {
    app.active_doc()
        .map(|doc| doc.lang.label().to_owned())
        .unwrap_or_else(|| "—".to_owned())
}

pub(crate) fn cursor_label(app: &App) -> String {
    app.active_doc()
        .map(|doc| format!("Ln {}, Col {}", doc.cursor.line + 1, doc.cursor.col + 1))
        .unwrap_or_else(|| "—".to_owned())
}

pub(crate) fn draw_avatar(painter: &Painter, rect: Rect, theme: &Theme, time: f64) {
    let center = rect.center();
    let r = rect.width() * 0.5;

    fx::radial(
        painter,
        center,
        r * 2.1,
        ca(theme.accent, 30),
        Color32::TRANSPARENT,
    );
    painter.circle_filled(center, r, theme::c(0x0D1420));
    painter.circle_stroke(center, r, Stroke::new(1.3, ca(theme.accent, 150)));
    painter.circle_stroke(center, r - 3.4, Stroke::new(0.8, ca(Color32::WHITE, 26)));
    painter.circle_filled(
        center - Vec2::new(r * 0.34, r * 0.4),
        r * 0.42,
        ca(theme.accent, 40),
    );
    painter.circle_filled(
        center + Vec2::new(r * 0.4, r * 0.42),
        r * 0.5,
        ca(theme.iris, 34),
    );
    painter.text(
        center,
        Align2::CENTER_CENTER,
        "A",
        theme.display(13.5),
        ca(Color32::WHITE, 235),
    );

    let angle = time as f32 * 0.8;
    let orbit_pos = center + Vec2::new(angle.cos() * (r + 3.2), angle.sin() * (r + 3.2));
    painter.circle_filled(orbit_pos, 1.6, theme.accent);
}

pub(crate) fn clone_repo(url: &str, parent: &std::path::Path) -> Result<PathBuf, String> {
    let name = url
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .rsplit(['/', ':'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("repository")
        .to_owned();

    let mut dest = parent.join(&name);
    let mut suffix = 1;
    while dest.exists() {
        suffix += 1;
        dest = parent.join(format!("{name}-{suffix}"));
    }

    let output = std::process::Command::new("git")
        .args(["clone", "--depth", "1", url, &dest.to_string_lossy()])
        .output()
        .map_err(|e| format!("Couldn't run git ({e}). Is Git installed and on PATH?"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            "git clone failed.".into()
        } else {
            stderr
        });
    }
    Ok(dest)
}

pub fn pressed_at(ctx: &Context, rect: Rect, clip: Rect) -> bool {
    ctx.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| rect.contains(p) && clip.contains(p))
    })
}

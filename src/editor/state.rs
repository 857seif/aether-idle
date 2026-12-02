use super::*;

pub struct EditorRuntime {
    pub(crate) caret_x: Spring,
    pub(crate) caret_y: Spring,
    pub(crate) blink: f32,
    pub(crate) last_activity: f64,
    pub(crate) type_burst_at: f64,
    pub(crate) vbar: Spring,
    pub(crate) hbar: Spring,
    pub(crate) gutter_anchor: Option<Cursor>,
    pub(crate) dragging: bool,
    pub(crate) last_drag: Pos2,
    pub(crate) mm_dragging: bool,
    pub(crate) mm_last: Pos2,
    pub(crate) click_count: u32,
    pub(crate) click_time: f64,
    pub(crate) mm_mesh: Mesh,
    pub(crate) mm_key: (u64, u32, u32),

    pub(crate) hidden: Vec<(usize, usize)>,
}

impl Default for EditorRuntime {
    fn default() -> Self {
        Self {
            caret_x: Spring::new(0.0, 26.0),
            caret_y: Spring::new(0.0, 26.0),
            blink: 1.0,
            last_activity: -10.0,
            type_burst_at: -10.0,
            vbar: Spring::new(0.0, 12.0),
            hbar: Spring::new(0.0, 12.0),
            gutter_anchor: None,
            dragging: false,
            last_drag: Pos2::ZERO,
            mm_dragging: false,
            mm_last: Pos2::ZERO,
            click_count: 0,
            click_time: -10.0,
            mm_mesh: Mesh::default(),
            mm_key: (0, 0, 0),
            hidden: Vec::new(),
        }
    }
}

pub struct EditorCache {
    pub(crate) galleys: HashMap<u64, Arc<Galley>>,

    pub(crate) gutter_galleys: HashMap<(usize, u8), Arc<Galley>>,
    pub(crate) runtimes: HashMap<u64, EditorRuntime>,
    pub(crate) char_w: f32,
    pub(crate) glyph_h: f32,
    pub(crate) epoch: u64,

    pub(crate) focus_doc: Option<u64>,

    pub(crate) bidi: VisualCache,
}

impl EditorCache {
    pub fn new() -> Self {
        Self {
            galleys: HashMap::new(),
            gutter_galleys: HashMap::new(),
            runtimes: HashMap::new(),
            char_w: 0.0,
            glyph_h: 18.0,
            epoch: 0,
            focus_doc: None,
            bidi: VisualCache::default(),
        }
    }

    pub fn reset(&mut self) {
        self.galleys.clear();
        self.gutter_galleys.clear();
        self.bidi.clear();
        self.char_w = 8.0;
        self.glyph_h = 18.0;
    }
}

mod state;
mod layout;
mod draw;
mod input;
mod paint;

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use egui::{
    Align, Align2, Color32, CursorIcon, Event, Id, Key, Mesh, Painter, Pos2, Rect,
    Sense, Stroke, Ui, Vec2,
};
use egui::text::{Galley, LayoutJob, TextFormat, TextWrapping};

use crate::arabic::VisualCache;
use crate::doc::{Cursor, Document};
use crate::fx::{self, approach, Spring};
use crate::highlight::Kind;
use crate::theme::{self, ca, mix, white, Theme};

pub const GUTTER_W: f32 = 62.0;
pub const MINIMAP_W: f32 = 84.0;
pub const SCROLLBAR_W: f32 = 9.0;

#[allow(unused_imports)]
pub(crate) use state::*;
#[allow(unused_imports)]
pub(crate) use layout::*;
#[allow(unused_imports)]
pub(crate) use draw::*;
#[allow(unused_imports)]
pub(crate) use input::*;
#[allow(unused_imports)]
pub(crate) use paint::*;

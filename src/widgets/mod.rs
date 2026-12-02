#![allow(dead_code)]
mod icons;
mod brand;
mod controls;
mod glyphs;


use egui::{
    Align2, Area, Color32, Context, FontId, Id, Margin, Order, Painter, Pos2, Rect, Response,
    Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};

use crate::fx;
use crate::highlight::Language;
use crate::theme::{self, ca, mix, white, Accent, Theme};

#[allow(unused_imports)]
pub(crate) use icons::*;
#[allow(unused_imports)]
pub(crate) use brand::*;
#[allow(unused_imports)]
pub(crate) use controls::*;
#[allow(unused_imports)]
pub(crate) use glyphs::*;

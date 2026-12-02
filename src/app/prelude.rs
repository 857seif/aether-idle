#![allow(unused_imports)]

pub(crate) use std::collections::HashMap;
pub(crate) use std::path::{Path, PathBuf};
pub(crate) use std::sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc};

pub(crate) use egui::{
    Align2, CentralPanel, Color32, Context, Frame, Id, Key, LayerId, Painter, Pos2, Rect,
    Sense, Stroke, TopBottomPanel, Ui, Vec2,
};

#[cfg(windows)]
pub(crate) use rodio::Source;

pub(crate) use crate::ai::AiPanel;
pub(crate) use crate::config::Settings;
pub(crate) use crate::chrome::{draw_chip, outline_symbol, shorten_left};
pub(crate) use crate::doc::Document;
pub(crate) use crate::editor::{self, EditorCache};
pub(crate) use crate::explorer::{FileAction, FileTree};
pub(crate) use crate::fx::{self, Spring};
pub(crate) use crate::highlight::Language;
pub(crate) use crate::insights::ProjectInsights;
pub(crate) use crate::palette::{Action, Palette, PaletteEntry, PaletteMode};
pub(crate) use crate::platform;
pub(crate) use crate::search::SearchPanel;
pub(crate) use crate::scm::ScmPanel;
pub(crate) use crate::terminal::Terminal;
pub(crate) use crate::theme::{self, ca, Accent, Theme};
pub(crate) use crate::toolchains::ToolchainsPanel;
pub(crate) use crate::widgets::{self, Icon};

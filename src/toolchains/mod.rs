mod catalog;
mod model;
mod panel;
mod install;

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::scroll_area::ScrollBarVisibility;
use egui::{Align2, Color32, Id, Pos2, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::theme::{self, ca, Theme};
use crate::widgets::{self, Icon};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const ROW_H: f32 = 54.0;
const JOB_H: f32 = 152.0;

#[allow(unused_imports)]
pub(crate) use catalog::*;
#[allow(unused_imports)]
pub(crate) use model::*;
#[allow(unused_imports)]
pub(crate) use panel::*;
#[allow(unused_imports)]
pub(crate) use install::*;

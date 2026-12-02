mod shell;
mod ansi;
mod model;
mod panel;

use std::io::{BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

use egui::{Align2, Color32, Event, Id, Key, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use egui::text::{Galley, LayoutJob, TextFormat, TextWrapping};

use crate::arabic;
use crate::fx;
use crate::theme::{self, ca, mix, white, Theme};

#[allow(unused_imports)]
pub(crate) use shell::*;
#[allow(unused_imports)]
pub(crate) use ansi::*;
#[allow(unused_imports)]
pub(crate) use model::*;
#[allow(unused_imports)]
pub(crate) use panel::*;

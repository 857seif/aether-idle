use super::*;

impl App {
    pub(crate) fn play_music_file(&mut self, path: PathBuf) {
        self.stop_background_music();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = stop.clone();
        let (tx, rx) = mpsc::channel();
        let display_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("track").to_owned();
        let spawn = std::thread::Builder::new()
            .name("arther-mod-audio".into())
            .spawn(move || {
                #[cfg(windows)]
                let result = (|| -> Result<(), String> {
                    let file = std::fs::File::open(&path)
                        .map_err(|e| format!("Cannot open audio file: {e}"))?;
                    let source = rodio::Decoder::new(std::io::BufReader::new(file))
                        .map_err(|e| format!("Unsupported or damaged audio file: {e}"))?;

                    let (stream, stream_handle) = rodio::OutputStream::try_default()
                        .map_err(|e| format!("No audio output device: {e}"))?;
                    let sink = rodio::Sink::try_new(&stream_handle)
                        .map_err(|e| format!("Could not create audio sink: {e}"))?;
                    sink.append(source.repeat_infinite());
                    let _ = tx.send(Ok(()));
                    while !thread_stop.load(Ordering::Relaxed) {
                        std::thread::sleep(std::time::Duration::from_millis(40));
                    }
                    sink.stop();
                    drop(stream);
                    Ok(())
                })();
                #[cfg(not(windows))]
                let result: Result<(), String> = {
                    let _ = (&path, &tx, &thread_stop);
                    Err("Audio playback is not available on this platform".to_string())
                };
                if let Err(error) = result {
                    let _ = tx.send(Err(error));
                }
            });
        match spawn {
            Ok(_) => {
                self.music_stop = Some(stop);
                self.music_status_rx = Some(rx);
                self.toast(format!("Starting: {display_name}"), Icon::Sparkle);
            }
            Err(error) => self.toast(format!("Could not start audio thread: {error}"), Icon::Warning),
        }
    }

    pub(crate) fn pick_and_play_music(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Choose a song for Mod Mode")
            .add_filter("Audio files", &["mp3", "wav", "flac", "ogg", "m4a", "aac"])
            .pick_file()
        {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("track")
                .to_owned();
            self.play_music_file(path);
            self.toast(format!("Selected: {name} — starting audio…"), Icon::Sparkle);
        }
    }

    pub(crate) fn stop_background_music(&mut self) {
        if let Some(stop) = self.music_stop.take() {
            stop.store(true, Ordering::Relaxed);
            self.toast("Music stopped", Icon::Sparkle);
        }
        self.music_status_rx = None;
    }

    pub(crate) fn poll_music_status(&mut self) {
        let Some(rx) = self.music_status_rx.as_ref() else { return; };
        match rx.try_recv() {
            Ok(Ok(())) => {
                self.music_status_rx = None;
                self.toast("Mod Mode music is playing", Icon::Sparkle);
            }
            Ok(Err(error)) => {
                self.music_status_rx = None;
                self.music_stop = None;
                self.toast(error, Icon::Warning);
            }
            Err(mpsc::TryRecvError::Disconnected) => self.music_status_rx = None,
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    pub(crate) fn choose_code_replay(&mut self) {
        let Some(source) = rfd::FileDialog::new()
            .set_title("Choose a TXT file containing code")
            .add_filter("Text files", &["txt"])
            .pick_file() else { return; };
        let source_text = match std::fs::read_to_string(&source) {
            Ok(text) => text,
            Err(e) => { self.toast(format!("Cannot read source TXT: {e}"), Icon::Error); return; }
        };
        let mut picker = rfd::FileDialog::new().set_title("Choose the project file to type into");
        if let Some(root) = self.tree.root.as_ref() { picker = picker.set_directory(root); }
        let Some(target) = picker.pick_file() else { return; };
        let confirmed = rfd::MessageDialog::new()
            .set_title("Replace target file contents?")
            .set_description("The selected project file will be replaced by the TXT contents, typed visibly character by character. Continue?")
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        if confirmed != rfd::MessageDialogResult::Yes { return; }
        let Some(root) = self.tree.root.as_ref() else {
            self.toast("Open a project folder before starting code replay", Icon::Warning);
            return;
        };
        let (Ok(root_abs), Ok(target_abs)) = (root.canonicalize(), target.canonicalize()) else {
            self.toast("Could not resolve the selected project file", Icon::Error); return;
        };
        if !target_abs.starts_with(&root_abs) || !target_abs.is_file() {
            self.toast("Choose a file inside the currently open project", Icon::Warning); return;
        }
        let index = self.open_file(&target_abs, None, true);
        if index == usize::MAX { return; }
        let doc = &mut self.docs[index];
        doc.lines = vec![String::new()];
        doc.cursor = crate::doc::Cursor::default();
        doc.anchor = None;
        doc.relex();
        let previous_mod_mode = self.mod_mode;
        self.mod_mode = true;
        self.code_replay = Some(CodeReplay {
            chars: source_text.chars().collect(),
            index: 0,
            doc_id: doc.id,
            next_at: self.time,
            previous_mod_mode,
        });
        self.toast("Code replay started — animated typing is live", Icon::Sparkle);
    }

    pub(crate) fn tick_code_replay(&mut self, ctx: &Context) {
        let Some(mut job) = self.code_replay.take() else { return; };
        if self.time < job.next_at {
            self.code_replay = Some(job);
            return;
        }
        let Some(ch) = job.chars.get(job.index).copied() else {
            if let Some(doc) = self.docs.iter_mut().find(|d| d.id == job.doc_id) {
                if let Err(e) = doc.save() {
                    self.toast(format!("Replay finished, but save failed: {e}"), Icon::Error);
                } else {
                    self.toast("Code replay finished and saved", Icon::Check);
                }
            }
            self.mod_mode = job.previous_mod_mode;
            return;
        };
        let now = self.time;
        if let Some(doc) = self.docs.iter_mut().find(|d| d.id == job.doc_id) {
            doc.insert_text(&ch.to_string(), now);
            self.editor_cache.runtimes.entry(job.doc_id).or_default().type_burst_at = now;
            job.index += 1;

            let delay = if ch == '\n' { 0.28 } else if matches!(ch, ';' | '{' | '}' | ')' | ',') { 0.16 } else { 0.075 };
            job.next_at = now + delay;
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(delay));
            self.code_replay = Some(job);
        } else {
            self.mod_mode = job.previous_mod_mode;
            self.toast("Code replay stopped because the target tab was closed", Icon::Warning);
        }
    }
}

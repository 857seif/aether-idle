use super::*;

#[derive(Clone, Default)]
pub(crate) struct Status {
    pub(crate) version: Option<String>,
    #[allow(dead_code)]
    pub(crate) path: Option<String>,
}

pub(crate) enum ScanMsg {
    Item(usize, Option<Status>),
    Winget(Option<String>),
    Choco(Option<String>),
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Filter {
    All,
    Ready,
    Missing,
    Project,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum Method {

    Auto,
    Winget,
    Chocolatey,

    Cmd,
    Page,
}

#[allow(dead_code)]
pub(crate) enum JobMsg {
    Line(String),
    Done(bool, i32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum JobState {
    Running,
    Ok,
    Failed,
    Cancelled,
}

pub(crate) struct Job {
    pub(crate) tool: usize,
    pub(crate) title: String,
    pub(crate) method: Method,
    pub(crate) lines: VecDeque<String>,
    pub(crate) rx: Receiver<JobMsg>,
    pub(crate) state: JobState,
    pub(crate) exit: i32,
    pub(crate) started: Instant,
    pub(crate) child: Arc<Mutex<Option<Child>>>,

    pub(crate) cancel: Arc<AtomicBool>,
}

impl Job {
    pub(crate) fn push(&mut self, line: String) {
        if self.lines.len() >= 300 {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        if let Ok(mut slot) = self.child.lock() {
            if let Some(mut child) = slot.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

pub struct ToolchainsPanel {
    pub(crate) filter: Filter,
    pub(crate) root: Option<PathBuf>,

    pub(crate) project_needs: Vec<usize>,
    pub(crate) install_queue: VecDeque<usize>,
    pub(crate) status: Vec<Status>,
    pub(crate) scanning: bool,
    pub(crate) scanned: bool,
    pub(crate) scan_rx: Option<Receiver<ScanMsg>>,
    pub(crate) winget: Option<String>,
    pub(crate) choco: Option<String>,
    pub(crate) method: Method,
    pub(crate) job: Option<Job>,

    pub(crate) notice: Option<(String, Instant)>,
    pub(crate) job_rescanned: bool,
}

impl Default for ToolchainsPanel {
    fn default() -> Self {
        Self {
            filter: Filter::All,
            root: None,
            project_needs: Vec::new(),
            install_queue: VecDeque::new(),
            status: vec![Status::default(); CATALOG.len()],
            scanning: false,
            scanned: false,
            scan_rx: None,
            winget: None,
            choco: None,
            method: Method::Auto,
            job: None,
            notice: None,
            job_rescanned: false,
        }
    }
}

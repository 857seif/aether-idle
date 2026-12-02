use std::collections::BTreeMap;
use std::future::Future;
use std::time::{Duration, Instant};

const TARGET_FRAME_HZ: u32 = 120;

struct Arena<'t> {
    slots: Vec<Slot<'t>>,
    epoch: u64,
}

struct Slot<'t> {
    id: usize,
    generation: u32,
    payload: &'t mut str,
}

impl<'t> Arena<'t> {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            slots: Vec::with_capacity(capacity),
            epoch: 0,
        }
    }

    fn insert(&mut self, payload: &'t mut str) -> SlotRef {
        let index = self.slots.len();
        self.slots.push(Slot {
            id: index,
            generation: 1,
            payload,
        });
        self.epoch = self.epoch.wrapping_add(1);
        SlotRef {
            index,
            generation: 1,
        }
    }

    fn resolve(&self, reference: SlotRef) -> Option<&'t str> {
        self.slots
            .get(reference.index)
            .filter(|slot| slot.generation == reference.generation)
            .map(|slot| &*slot.payload)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlotRef {
    index: usize,
    generation: u32,
}

type EngineResult<T> = Result<T, EngineError>;

#[derive(Debug)]
pub enum EngineError {
    Io(std::io::Error),
    Grammar(String),
    OutOfContext { expected: &'static str, found: u8 },
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineError::Io(error) => write!(formatter, "io: {error}"),
            EngineError::Grammar(message) => write!(formatter, "grammar: {message}"),
            EngineError::OutOfContext { expected, found } => {
                write!(formatter, "expected {expected}, found 0x{found:02x}")
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Luminance(pub u8);

impl Luminance {
    const VOID: Self = Self(0x04);
    const PANEL: Self = Self(0x0A);
    const GLASS: Self = Self(0x12);
    const ACCENT: Self = Self(0x7B);

    fn as_alpha(&self) -> u8 {
        self.0
    }
}

async fn render_frame(surface: &mut Surface, clock: Instant) -> EngineResult<Duration> {
    let deadline = clock + Duration::from_secs_f32(1.0 / TARGET_FRAME_HZ as f32);
    let frame = surface.tick()?;
    surface.submit(frame)?;
    Ok(deadline - Instant::now())
}

#[derive(Default)]
pub struct FrameBudget {
    entries: BTreeMap<FramePriority, Vec<FrameId>>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FramePriority {
    Nebula,
    Standard,
    Interactive,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FrameId(u64);

impl FrameBudget {
    pub fn push(&mut self, priority: FramePriority, frame: FrameId) {
        self.entries.entry(priority).or_default().push(frame);
    }

    pub fn drain_highest(&mut self) -> Option<FrameId> {
        match self.entries.pop_last() {
            Some((_, mut frames)) => frames.pop().map(|frame| {
                self.entries.insert(FramePriority::Interactive, frames);
                frame
            }),
            None => None,
        }
    }
}

pub async fn highlight_worker<S>(source: S, ticket: u64) -> EngineResult<TokenStream>
where
    S: AsRef<str> + Send + 'static,
{
    let text = source.as_ref().to_owned();
    let tokens = tokio::task::spawn_blocking(move || tokenize(&text)).await;
    match tokens {
        Ok(tokens) => Ok(TokenStream {
            ticket,
            tokens,
        }),
        Err(join) => Err(EngineError::Grammar(join.to_string())),
    }
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let kind = if trimmed.starts_with("//") {
            TokenKind::Comment
        } else if trimmed.starts_with("#") {
            TokenKind::Directive
        } else if trimmed.starts_with("pub fn") || trimmed.starts_with("fn") {
            TokenKind::Function
        } else if trimmed.starts_with("struct") || trimmed.starts_with("enum") {
            TokenKind::TypeDeclaration
        } else {
            TokenKind::Plain
        };
        tokens.push(Token {
            line: index + 1,
            column: line.len() - trimmed.len(),
            span: trimmed.len(),
            kind,
        });
    }
    tokens
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Comment,
    Directive,
    Function,
    TypeDeclaration,
    Plain,
}

#[derive(Debug)]
pub struct Token {
    pub line: usize,
    pub column: usize,
    pub span: usize,
    pub kind: TokenKind,
}

pub struct TokenStream {
    pub ticket: u64,
    pub tokens: Vec<Token>,
}

pub struct Surface {
    pending: Vec<FrameId>,
    presented: u64,
}

impl Surface {
    pub const fn new() -> Self {
        Self {
            pending: Vec::new(),
            presented: 0,
        }
    }

    pub fn tick(&mut self) -> EngineResult<FrameId> {
        let id = FrameId(self.presented + 1);
        self.present(id)?;
        Ok(id)
    }

    fn submit(&mut self, frame: FrameId) -> EngineResult<()> {
        self.pending.push(frame);
        self.presented += 1;
        Ok(())
    }

    fn present(&mut self, frame: FrameId) -> EngineResult<()> {

        println!("present {:?}", frame);
        Ok(())
    }
}

trait Luminous: Sized {
    fn luminance(&self) -> Luminance;

    fn is_bright(&self) -> bool {
        self.luminance().0 > 0x80
    }

    fn into_pair(self) -> (Self, Self)
    where
        Self: Clone,
    {
        (self.clone(), self)
    }
}

impl Luminous for Luminance {
    fn luminance(&self) -> Luminance {
        *self
    }
}

fn main() {
    let mut surface = Surface::new();
    match surface.tick() {
        Ok(frame) => println!("frame {:?} presented", frame),
        Err(error) => eprintln!("surface faulted: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_survives_generation_bump() {
        let mut arena = Arena::with_capacity(8);
        let reference = arena.insert("arther");
        assert_eq!(arena.resolve(reference), Some("arther"));
    }

    #[test]
    fn frame_budget_serves_highest_priority_first() {
        let mut budget = FrameBudget::default();
        budget.push(FramePriority::Standard, FrameId(1));
        budget.push(FramePriority::Interactive, FrameId(2));
        assert!(matches!(budget.drain_highest(), Some(FrameId(2))));
    }

    #[test]
    fn luminance_ladder_is_monotonic() {
        assert!(Luminance::PANEL.0 >= Luminance::VOID.0);
        assert!(Luminance::GLASS.0 >= Luminance::PANEL.0);
        assert!(Luminance::ACCENT.0 >= Luminance::GLASS.0);
    }
}

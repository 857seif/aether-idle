use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Keyword,
    Control,
    Type,
    Function,
    Macro,
    String,
    Number,
    Comment,
    Doc,
    Constant,
    Punct,
    Operator,
    Variable,
    Property,
    Tag,
    Heading,
    Link,
    Plain,
}

#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub(crate) start: u32,
    pub(crate) end: u32,
    pub(crate) kind: Kind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    Rust,
    TypeScript,
    JavaScript,
    Python,
    Json,
    Toml,
    Yaml,
    Markdown,
    Html,
    Css,
    Shell,
    Go,
    C,
    Cpp,
    Java,
    CSharp,
    Lua,
    Sql,
    Plain,
}

impl Language {
    pub fn from_path(path: &Path) -> Self {
        match path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "rs" => Self::Rust,
            "ts" | "tsx" | "mts" | "cts" => Self::TypeScript,
            "js" | "jsx" | "mjs" | "cjs" => Self::JavaScript,
            "py" | "pyi" | "pyw" => Self::Python,
            "json" | "jsonc" => Self::Json,
            "toml" => Self::Toml,
            "yaml" | "yml" => Self::Yaml,
            "md" | "markdown" | "mdx" => Self::Markdown,
            "html" | "htm" | "svg" | "xml" | "vue" | "svelte" => Self::Html,
            "css" | "scss" | "sass" | "less" => Self::Css,
            "sh" | "bash" | "zsh" | "fish" | "ps1" | "psm1" => Self::Shell,
            "go" => Self::Go,
            "c" | "h" => Self::C,
            "cc" | "cpp" | "cxx" | "hpp" | "hh" => Self::Cpp,
            "java" | "kt" | "kts" => Self::Java,
            "cs" => Self::CSharp,
            "lua" => Self::Lua,
            "sql" => Self::Sql,
            _ => Self::Plain,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::TypeScript => "TypeScript",
            Self::JavaScript => "JavaScript",
            Self::Python => "Python",
            Self::Json => "JSON",
            Self::Toml => "TOML",
            Self::Yaml => "YAML",
            Self::Markdown => "Markdown",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Shell => "Shell",
            Self::Go => "Go",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::Java => "Java",
            Self::CSharp => "C#",
            Self::Lua => "Lua",
            Self::Sql => "SQL",
            Self::Plain => "Plain Text",
        }
    }

    pub const fn monogram(self) -> &'static str {
        match self {
            Self::Rust => "R",
            Self::TypeScript => "TS",
            Self::JavaScript => "JS",
            Self::Python => "PY",
            Self::Json => "{ }",
            Self::Toml => "T",
            Self::Yaml => "Y",
            Self::Markdown => "M",
            Self::Html => "<>",
            Self::Css => "#",
            Self::Shell => ">_",
            Self::Go => "GO",
            Self::C => "C",
            Self::Cpp => "C+",
            Self::Java => "J",
            Self::CSharp => "C#",
            Self::Lua => "L",
            Self::Sql => "DB",
            Self::Plain => "·",
        }
    }

    pub const fn icon_tint(self) -> u32 {
        match self {
            Self::Rust => 0xE0A075,
            Self::TypeScript => 0x74B8F0,
            Self::JavaScript => 0xE8D27A,
            Self::Python => 0x7FB8E8,
            Self::Json => 0xE3C98B,
            Self::Toml => 0x9FBFD8,
            Self::Yaml => 0xDDA0B8,
            Self::Markdown => 0xA8B4C8,
            Self::Html => 0xE89A80,
            Self::Css => 0x9FB4F0,
            Self::Shell => 0x9BD9B0,
            Self::Go => 0x8AD9E0,
            Self::C => 0x9FB4D8,
            Self::Cpp => 0x9FB4F0,
            Self::Java => 0xE9A88C,
            Self::CSharp => 0xB6A6E8,
            Self::Lua => 0x8FB0E8,
            Self::Sql => 0xD8B88C,
            Self::Plain => 0x8A94A6,
        }
    }

    pub const fn comment_prefix(self) -> &'static str {
        match self {
            Self::Python | Self::Toml | Self::Yaml | Self::Shell => "# ",
            Self::Lua | Self::Sql => "-- ",
            Self::Html => "<!-- ",
            _ => "// ",
        }
    }

    pub(crate) fn block_comments(self) -> bool {
        !matches!(
            self,
            Self::Python
                | Self::Toml
                | Self::Yaml
                | Self::Markdown
                | Self::Shell
                | Self::Lua
                | Self::Sql
                | Self::Plain
        )
    }

    pub(crate) fn use_hash_comments(self) -> bool {
        matches!(
            self,
            Self::Python | Self::Toml | Self::Yaml | Self::Shell
        )
    }
}

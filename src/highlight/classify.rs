use super::*;

pub(crate) fn is_markdown_keyword(word: &str) -> bool {
    matches!(
        word.to_ascii_lowercase().as_str(),
        "arther" | "rust" | "wgpu" | "gpu" | "true" | "false" | "null" | "todo" | "note"
    )
}

pub(crate) fn classify_ident(lang: Language, word: &str, next: Option<char>) -> Kind {
    use Kind::*;
    let lower = word.to_ascii_lowercase();

    if matches!(
        word,
        "true" | "false" | "True" | "False" | "null" | "None" | "nil" | "undefined"
    ) {
        return Constant;
    }
    if word.len() > 1
        && word
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
    {
        return Constant;
    }

    match lang {
        Language::Rust => match word {
            "if" | "else" | "match" | "for" | "while" | "loop" | "return" | "break"
            | "continue" | "await" | "yield" => Control,
            "as" | "const" | "crate" | "dyn" | "enum" | "extern" | "fn" | "impl" | "in"
            | "let" | "mod" | "move" | "mut" | "pub" | "ref" | "self" | "Self" | "static"
            | "struct" | "super" | "trait" | "type" | "unsafe" | "use" | "where" | "async" => {
                Keyword
            }
            "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32"
            | "u64" | "u128" | "usize" | "f32" | "f64" | "bool" | "char" | "str" | "String"
            | "Vec" | "Option" | "Result" | "Box" | "Arc" | "Rc" | "HashMap" | "HashSet"
            | "Some" | "Ok" | "Err" | "Cow" | "PathBuf" | "Path" | "Duration" | "Instant"
            | "Ordering" => Type,
            _ => {
                if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                    Type
                } else {
                    Variable
                }
            }
        },
        Language::TypeScript | Language::JavaScript => match lower.as_str() {
            "if" | "else" | "for" | "while" | "do" | "switch" | "case" | "return" | "break"
            | "continue" | "throw" | "try" | "catch" | "finally" | "await" | "yield" => Control,
            "const" | "let" | "var" | "function" | "class" | "extends" | "super" | "this"
            | "import" | "from" | "export" | "default" | "new" | "typeof" | "instanceof"
            | "in" | "of" | "delete" | "void" | "async" | "interface" | "type" | "enum"
            | "implements" | "public" | "private" | "protected" | "readonly" | "static"
            | "abstract" | "declare" | "namespace" | "module" | "as" | "satisfies" => Keyword,
            "number" | "string" | "boolean" | "any" | "unknown" | "never" | "object"
            | "bigint" | "symbol" | "Array" | "Promise" | "Map" | "Set" | "Record" | "Partial" => {
                Type
            }
            _ => {
                if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                    Type
                } else if next == Some(':') {
                    Property
                } else {
                    Variable
                }
            }
        },
        Language::Python => match word {
            "if" | "elif" | "else" | "for" | "while" | "return" | "break" | "continue"
            | "try" | "except" | "finally" | "raise" | "yield" | "await" | "match" | "case" => {
                Control
            }
            "def" | "class" | "import" | "from" | "as" | "with" | "lambda" | "global"
            | "nonlocal" | "pass" | "del" | "assert" | "async" | "in" | "is" | "not" | "and"
            | "or" | "self" | "cls" => Keyword,
            "int" | "float" | "str" | "bool" | "list" | "dict" | "set" | "tuple" | "bytes"
            | "object" | "Any" | "Optional" | "List" | "Dict" | "Tuple" => Type,
            _ => {
                if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                    Type
                } else {
                    Variable
                }
            }
        },
        Language::Go => match word {
            "if" | "else" | "for" | "range" | "switch" | "case" | "default" | "return"
            | "break" | "continue" | "fallthrough" | "goto" | "select" | "go" | "defer" => {
                Control
            }
            "package" | "import" | "func" | "var" | "const" | "type" | "struct" | "interface"
            | "map" | "chan" | "make" | "new" => Keyword,
            "int" | "int32" | "int64" | "uint" | "float64" | "string" | "bool" | "byte" | "rune"
            | "error" | "any" => Type,
            _ => {
                if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                    Type
                } else {
                    Variable
                }
            }
        },
        Language::C | Language::Cpp | Language::Java | Language::CSharp => match word {
            "if" | "else" | "for" | "while" | "do" | "switch" | "case" | "return" | "break"
            | "continue" | "throw" | "try" | "catch" | "finally" | "new" | "delete" | "await" => {
                Control
            }
            "void" | "int" | "char" | "float" | "double" | "long" | "short" | "unsigned"
            | "signed" | "const" | "static" | "struct" | "class" | "enum" | "union" | "typedef"
            | "namespace" | "using" | "template" | "typename" | "public" | "private"
            | "protected" | "virtual" | "override" | "final" | "abstract" | "interface"
            | "implements" | "extends" | "package" | "import" | "extern" | "auto" | "var"
            | "let" | "function" | "async" | "readonly" | "string" | "bool" | "boolean" => {
                Keyword
            }
            "String" | "Object" | "List" | "Map" | "Vec" | "size_t" | "uint32_t" | "int32_t"
            | "byte" | "Task" => Type,
            _ => {
                if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                    Type
                } else {
                    Variable
                }
            }
        },
        Language::Shell => match word {
            "if" | "then" | "else" | "elif" | "fi" | "for" | "while" | "do" | "done" | "case"
            | "esac" | "return" | "break" | "continue" => Control,
            "function" | "in" | "select" | "until" | "local" | "export" | "unset" | "alias"
            | "source" | "set" | "trap" | "eval" => Keyword,
            _ => {
                if word.starts_with('$') {
                    Property
                } else {
                    Variable
                }
            }
        },
        Language::Lua => match word {
            "if" | "then" | "else" | "elseif" | "for" | "while" | "repeat" | "until" | "do"
            | "return" | "break" | "goto" => Control,
            "local" | "function" | "end" | "in" | "and" | "or" | "not" | "nil" => Keyword,
            _ => Variable,
        },
        Language::Sql => match lower.as_str() {
            "select" | "from" | "where" | "insert" | "update" | "delete" | "join" | "left"
            | "right" | "inner" | "outer" | "on" | "group" | "by" | "order" | "having"
            | "limit" | "offset" | "union" | "as" | "into" | "values" | "set" | "and" | "or"
            | "not" | "null" => Keyword,
            "create" | "table" | "index" | "drop" | "alter" | "primary" | "key" | "foreign"
            | "references" => Type,
            _ => Variable,
        },
        _ => {
            if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                Type
            } else {
                Variable
            }
        }
    }
}

pub(crate) fn is_keyword(lang: Language, word: &str) -> bool {
    matches!(
        classify_ident(lang, word, None),
        Kind::Keyword | Kind::Control | Kind::Type | Kind::Constant
    )
}

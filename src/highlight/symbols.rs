use super::*;

pub fn find_symbol(line: &str, lang: Language) -> Option<(String, Kind, usize)> {
    let trimmed = line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#') {
        return None;
    }
    let prefix_col = line.len() - trimmed.len();
    let prefixes: &[&str] = match lang {
        Language::Rust => &["pub fn ", "pub async fn ", "async fn ", "fn ", "pub struct ", "struct ", "pub enum ", "enum ", "pub trait ", "trait ", "impl ", "pub type ", "type "],
        Language::Python => &["def ", "async def ", "class "],
        Language::TypeScript | Language::JavaScript => &["export function ", "export async function ", "async function ", "function ", "export class ", "class ", "export const ", "const ", "interface ", "export interface ", "export type ", "type "],
        Language::Go => &["func ", "type "],
        _ => &["fn ", "func ", "function ", "class ", "struct ", "def "],
    };
    for prefix in prefixes {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '!')
                .collect();
            if name.is_empty() {
                continue;
            }
            let kind = if prefix.contains("struct") || prefix.contains("enum") || prefix.contains("trait") || prefix.contains("class") || prefix.contains("type") || prefix.contains("interface") {
                Kind::Type
            } else {
                Kind::Function
            };
            let col = prefix_col + prefix.len();
            return Some((name, kind, col));
        }
    }

    if matches!(lang, Language::C | Language::Cpp | Language::Java | Language::CSharp) {
        if let Some(paren) = trimmed.find('(') {
            let name: String = trimmed[..paren]
                .chars()
                .rev()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            if !name.is_empty() && !trimmed.starts_with(' ') {
                let col = prefix_col + paren - name.len();
                return Some((name, Kind::Function, col));
            }
        }
    }
    None
}

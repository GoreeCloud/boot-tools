use std::{collections::HashSet, process::ExitCode};
const DATA: &str = include_str!("../catalog.tsv");
#[derive(Debug, PartialEq, Eq)]
struct Tool<'a> { id: &'a str, name: &'a str, tagline: &'a str, purpose: &'a str, comparator: &'a str }
fn parse(data: &str) -> Result<Vec<Tool<'_>>, &'static str> {
    let mut ids = HashSet::new(); let mut names = HashSet::new(); let mut out = Vec::new();
    for line in data.lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f.len() != 5 || f.iter().any(|s| s.trim().is_empty() || s.trim() != *s || s.chars().any(char::is_control)) { return Err("invalid fields"); }
        let id = f[0]; let name = f[1];
        if id.split('-').any(|part| part.is_empty() || !part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())) { return Err("invalid id"); }
        let suffix = name.strip_prefix("BootTool ").ok_or("invalid name prefix")?;
        if suffix.is_empty() || suffix.to_ascii_lowercase().replace(' ', "-") != id { return Err("name and id mismatch"); }
        if !ids.insert(id) || !names.insert(name) { return Err("duplicate entry"); }
        out.push(Tool { id, name, tagline:f[2], purpose:f[3], comparator:f[4] });
    }
    if out.is_empty() { return Err("empty catalog"); } Ok(out)
}
fn main() -> ExitCode {
    let tools = match parse(DATA) { Ok(t) => t, Err(e) => { eprintln!("{e}"); return ExitCode::FAILURE; } };
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd] if cmd == "list" => { for t in tools { println!("{}\t{}\tplanned", t.id, t.name); } ExitCode::SUCCESS },
        [cmd,id] if cmd == "show" => match tools.iter().find(|t| t.id == id) { Some(t) => { println!("{}\n{}\n{}\nComparator: {}\nStatus: planned",t.name,t.tagline,t.purpose,t.comparator); ExitCode::SUCCESS }, None => { eprintln!("unknown tool"); ExitCode::from(2) } },
        _ => { eprintln!("Usage: boot-tools-catalog list | show <id>"); ExitCode::from(2) }
    }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn complete_catalog() { let t = parse(DATA).unwrap(); assert_eq!(t.len(),20); assert!(t.iter().all(|x| x.name.starts_with("BootTool "))); assert!(t.iter().any(|x| x.id=="rescue")); }
    #[test] fn wrong_prefix() { assert!(parse("rescue\tGoreeCloud Rescue\tTag\tPurpose\tOther").is_err()); }
    #[test] fn mismatched_name() { assert!(parse("rescue\tBootTool Wipe\tTag\tPurpose\tOther").is_err()); }
    #[test] fn unsafe_slug() { assert!(parse("../rescue\tBootTool Rescue\tTag\tPurpose\tOther").is_err()); }
    #[test] fn duplicates() { let x="rescue\tBootTool Rescue\tTag\tPurpose\tOther"; assert!(parse(&format!("{x}\n{x}")).is_err()); }
    #[test] fn malformed() { assert!(parse("").is_err()); assert!(parse("rescue\tBootTool Rescue").is_err()); assert!(parse("rescue\tBootTool Rescue\t\tPurpose\tOther").is_err()); }
}

//! SigmaOS-folder-color-switcher — folder color CLI.
//!
//! Commands (state at --file PATH or $XDG_DATA_HOME/sigmaos/folder-colors.tsv):
//!   set <path> <color|#hex>   get <path>   remove <path>
//!   list [--by-color]         colors        clear

use sigmaos_folder_color_switcher::{FolderColorStore, MochaColor};
use std::path::PathBuf;
use std::process::ExitCode;

fn state_path() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
        })
        .join("sigmaos/folder-colors.tsv")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut path = state_path();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--file" && i + 1 < args.len() {
            path = PathBuf::from(&args[i + 1]);
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    if rest.is_empty() {
        eprintln!(
            "usage: folder-color-switcher [--file PATH] set|get|remove|list|colors|clear ..."
        );
        return ExitCode::from(2);
    }
    // The store lacks iteration; keep our own assignments map in the CLI and
    // mirror into FolderColorStore for its real logic (validation, counts).
    let mut assigns: Vec<(String, String)> = Vec::new();
    if let Ok(text) = std::fs::read_to_string(&path) {
        for line in text.lines() {
            let mut it = line.splitn(2, '\t');
            if let (Some(c), Some(p)) = (it.next(), it.next()) {
                assigns.push((c.to_string(), p.to_string()));
            }
        }
    }
    let persist = |assigns: &Vec<(String, String)>| -> Result<(), String> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let body: String = assigns.iter().map(|(c, p)| format!("{c}\t{p}\n")).collect();
        std::fs::write(&path, body).map_err(|e| e.to_string())
    };
    let rebuild = |assigns: &Vec<(String, String)>| -> FolderColorStore {
        let mut s = FolderColorStore::new();
        for (c, p) in assigns {
            if let Ok(col) = MochaColor::from_any(c) {
                let _ = s.set_color(p.as_str(), col);
            }
        }
        s
    };
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let cmd = rest[0].as_str();
    let code = match cmd {
        "set" => {
            let (Some(p), Some(c)) = (rest.get(1), rest.get(2)) else {
                return ExitCode::from(2);
            };
            let col = match MochaColor::from_any(c) {
                Ok(v) => v,
                Err(e) => return fail(e.to_string()),
            };
            // exercise the real store validation
            let mut s = rebuild(&assigns);
            if let Err(e) = s.set_color(p.as_str(), col) {
                return fail(e.to_string());
            }
            assigns.retain(|(_, op)| op != p);
            assigns.push((col.name().to_string(), p.clone()));
            match persist(&assigns) {
                Ok(()) => {
                    println!("{p} -> {} ({})", col.name(), col.hex());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "get" => {
            let Some(p) = rest.get(1) else {
                return ExitCode::from(2);
            };
            let s = rebuild(&assigns);
            match s.get_color(p.as_str()) {
                Some(c) => {
                    println!("{} {}", c.name(), c.hex());
                    ExitCode::SUCCESS
                }
                None => fail(format!("no color for {p}")),
            }
        }
        "remove" => {
            let Some(p) = rest.get(1) else {
                return ExitCode::from(2);
            };
            let mut s = rebuild(&assigns);
            match s.remove_color(p.as_str()) {
                Ok(c) => {
                    assigns.retain(|(_, op)| op != p);
                    match persist(&assigns) {
                        Ok(()) => {
                            println!("removed {p} ({})", c.name());
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    }
                }
                Err(e) => fail(e.to_string()),
            }
        }
        "list" => {
            let s = rebuild(&assigns);
            for (c, p) in &assigns {
                println!("{}\t{}", p, c);
            }
            let _ = s;
            ExitCode::SUCCESS
        }
        "colors" => {
            for c in [
                MochaColor::Rosewater,
                MochaColor::Flamingo,
                MochaColor::Pink,
                MochaColor::Mauve,
                MochaColor::Red,
                MochaColor::Peach,
                MochaColor::Yellow,
                MochaColor::Green,
                MochaColor::Teal,
                MochaColor::Sky,
                MochaColor::Sapphire,
                MochaColor::Blue,
                MochaColor::Lavender,
            ] {
                println!("{:<10} {}", c.name(), c.hex());
            }
            ExitCode::SUCCESS
        }
        "clear" => match persist(&Vec::new()) {
            Ok(()) => {
                println!("cleared");
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    };
    code
}

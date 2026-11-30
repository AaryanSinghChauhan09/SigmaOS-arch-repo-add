// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Arch Repo Add CLI

use arch_repo_add::{RepoAdd, Repository, SigLevel};
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    RepoAdd::state_path()
}

fn load() -> RepoAdd {
    let path = state_path();
    if path.exists() {
        if let Ok(m) = RepoAdd::load_from(&path) {
            return m;
        }
    }
    RepoAdd::new()
}

fn save(m: &RepoAdd) -> Result<(), String> {
    m.save_to(&state_path())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-arch-repo-add <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <id> <name> <server>...   Add repository");
    eprintln!("  remove <id>                  Remove repository");
    eprintln!("  list                         List repositories");
    eprintln!("  render                       Render pacman.conf snippet");
    eprintln!("  path                         Show state file path");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut mgr = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 4 {
                    return Err("usage: sigmaos-arch-repo-add add <id> <name> <server>...".into());
                }
                let repo = Repository {
                    id: args[1].clone(),
                    name: args[2].clone(),
                    servers: args[3..].to_vec(),
                    sig_level: SigLevel::Required,
                    enabled: true,
                };
                mgr.add_repository(repo).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added repository '{}'", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-arch-repo-add remove <id>".into());
                }
                mgr.remove_repository(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed repository '{}'", args[1]);
            }
            "list" => {
                for r in mgr.list_repositories() {
                    println!(
                        "{} — {} — {:?} — {} servers",
                        r.id,
                        r.name,
                        r.sig_level,
                        r.servers.len()
                    );
                }
                println!("count: {}", mgr.repository_count());
            }
            "render" => {
                print!("{}", mgr.render_pacman_conf());
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-arch-repo-add: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}

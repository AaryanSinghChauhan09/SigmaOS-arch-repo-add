// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-repo-conf: Add SigmaOS repositories to pacman.conf
//!
//! Repository management for SigmaOS package sources.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SigLevel {
    Never,
    Optional,
    Required,
    Package,
    Database,
    DatabaseOptional,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Repository {
    pub id: String,
    pub name: String,
    pub servers: Vec<String>,
    pub sig_level: SigLevel,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepoAddError {
    EmptyRepoName,
    EmptyServer,
    DuplicateRepo(String),
    RepoNotFound(String),
}

impl fmt::Display for RepoAddError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRepoName => write!(f, "repository name must not be empty"),
            Self::EmptyServer => write!(f, "server URL must not be empty"),
            Self::DuplicateRepo(id) => write!(f, "duplicate repository {id}"),
            Self::RepoNotFound(id) => write!(f, "repository not found {id}"),
        }
    }
}

impl std::error::Error for RepoAddError {}

pub struct RepoAdd {
    repositories: BTreeMap<String, Repository>,
}

impl RepoAdd {
    pub fn new() -> Self {
        Self {
            repositories: BTreeMap::new(),
        }
    }

    pub fn add_repository(&mut self, repo: Repository) -> Result<(), RepoAddError> {
        if repo.name.trim().is_empty() {
            return Err(RepoAddError::EmptyRepoName);
        }
        if repo.servers.is_empty() || repo.servers.iter().any(|s| s.trim().is_empty()) {
            return Err(RepoAddError::EmptyServer);
        }
        let id = repo.id.clone();
        if self.repositories.contains_key(&id) {
            return Err(RepoAddError::DuplicateRepo(id.clone()));
        }
        self.repositories.insert(id, repo);
        Ok(())
    }

    pub fn remove_repository(&mut self, id: &str) -> Result<(), RepoAddError> {
        if !self.repositories.contains_key(id) {
            return Err(RepoAddError::RepoNotFound(id.into()));
        }
        self.repositories.remove(id);
        Ok(())
    }

    pub fn get_repository(&self, id: &str) -> Option<&Repository> {
        self.repositories.get(id)
    }

    pub fn list_repositories(&self) -> impl Iterator<Item = &Repository> {
        self.repositories.values()
    }

    pub fn repository_count(&self) -> usize {
        self.repositories.len()
    }

    pub fn render_pacman_conf(&self) -> String {
        let mut out = String::new();
        for repo in self.repositories.values() {
            if !repo.enabled {
                out.push_str("# ");
            }
            out.push_str(&format!("[{}]\n", repo.name));
            out.push_str(&format!("SigLevel = {:?}\n", repo.sig_level));
            for server in &repo.servers {
                out.push_str(&format!("Server = {}\n", server));
            }
            out.push('\n');
        }
        out
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_REPO_CONF_FILE") {
            return PathBuf::from(p);
        }
        // Legacy override name, kept for compatibility.
        if let Ok(p) = std::env::var("SIGMAOS_ARCH_REPO_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/repo-conf.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        let j = serde_json::to_string_pretty(&self.repositories).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // repository config must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let repos: BTreeMap<String, Repository> =
            serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self {
            repositories: repos,
        })
    }
}

impl Default for RepoAdd {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let m = RepoAdd::new();
        assert_eq!(m.repository_count(), 0);
    }

    #[test]
    fn test_add_repository() {
        let mut m = RepoAdd::new();
        let repo = Repository {
            id: "core".into(),
            name: "core".into(),
            servers: vec!["https://mirror.sigmaos.org/$repo/os/$sigmaos".into()],
            sig_level: SigLevel::Required,
            enabled: true,
        };
        m.add_repository(repo).unwrap();
        assert_eq!(m.repository_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = RepoAdd::new();
        let repo = Repository {
            id: "r1".into(),
            name: "".into(),
            servers: vec!["https://mirror.sigmaos.org/$repo/os/$sigmaos".into()],
            sig_level: SigLevel::Required,
            enabled: true,
        };
        assert!(m.add_repository(repo).is_err());
    }

    #[test]
    fn test_render_pacman_conf() {
        let mut m = RepoAdd::new();
        let repo = Repository {
            id: "core".into(),
            name: "core".into(),
            servers: vec!["https://mirror.sigmaos.org/$repo/os/$sigmaos".into()],
            sig_level: SigLevel::Required,
            enabled: true,
        };
        m.add_repository(repo).unwrap();
        let conf = m.render_pacman_conf();
        assert!(conf.contains("[core]"));
        assert!(conf.contains("Server = https://mirror.sigmaos.org/$repo/os/$sigmaos"));
    }

    #[test]
    fn test_persistence() {
        let mut m = RepoAdd::new();
        let repo = Repository {
            id: "core".into(),
            name: "core".into(),
            servers: vec!["https://mirror.sigmaos.org/$repo/os/$sigmaos".into()],
            sig_level: SigLevel::Required,
            enabled: true,
        };
        m.add_repository(repo).unwrap();
        let path = PathBuf::from("/tmp/test-sigmaos-repo.json");
        m.save_to(&path).unwrap();
        let m2 = RepoAdd::load_from(&path).unwrap();
        assert_eq!(m2.repository_count(), 1);
        std::fs::remove_file(path).ok();
    }
}

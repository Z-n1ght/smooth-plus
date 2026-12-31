//! On-demand, cancellable filename search. No external service, index or file-content reads.
use smooth_core::search::fold;
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, UNIX_EPOCH};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hit {
    pub name: String,
    pub path: String,
    pub folder: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Entry {
    name: String,
    folder: bool,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Directory {
    modified: u128,
    entries: Vec<Entry>,
}
#[derive(serde::Serialize, serde::Deserialize)]
struct StoredIndex {
    version: u32,
    indexed: bool,
    directories: Vec<(PathBuf, Directory)>,
}
#[derive(Default)]
struct Index {
    directories: std::collections::HashMap<PathBuf, Directory>,
    indexed: bool,
}
struct ScanProgress<'a> {
    last: Instant,
    emit: &'a mut dyn FnMut(u64, u64),
}
impl ScanProgress<'_> {
    fn report(&mut self, visited: u64, skipped: u64) {
        if visited.is_multiple_of(128) && self.last.elapsed() >= Duration::from_millis(250) {
            (self.emit)(visited, skipped);
            self.last = Instant::now();
        }
    }
}

static INDEX: OnceLock<Mutex<Index>> = OnceLock::new();

#[derive(Clone, Debug, Default)]
pub struct Update {
    pub hits: Vec<Hit>,
    pub visited: u64,
    pub skipped: u64,
    pub finished: bool,
    pub limited: bool,
    pub indexed: bool,
    /// Results are already available from the saved index while freshness checks run.
    pub refreshing: bool,
}

/// Search personal folders first, then other local/removable drives, and the system drive last.
/// Network shares are not crawled automatically: one unavailable server must not hold up local files.
pub fn roots() -> Vec<PathBuf> {
    let mut roots = vec![];
    if let Some(home) = std::env::var_os("USERPROFILE").filter(|p| !p.is_empty()) {
        roots.push(PathBuf::from(home));
    }
    let system = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()).to_lowercase();
    let mut drives: Vec<_> = crate::stats::local().into_iter().map(|letter| format!("{letter}:\\")).collect();
    drives.sort_by_key(|p| p.to_lowercase().starts_with(&system));
    roots.extend(drives.into_iter().map(PathBuf::from));
    roots
}

fn folded(s: &str) -> String {
    s.chars().map(fold).collect()
}

fn timestamp(path: &Path) -> std::io::Result<u128> {
    Ok(std::fs::metadata(path)?.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos())
}

impl Index {
    fn load() -> Self {
        let path = crate::util::data_dir().join("file-index.json");
        let Ok(bytes) = std::fs::read(path) else { return Self::default() };
        let Ok(saved) = serde_json::from_slice::<StoredIndex>(&bytes) else { return Self::default() };
        if saved.version != 1 {
            return Self::default();
        }
        Self { directories: saved.directories.into_iter().collect(), indexed: saved.indexed }
    }

    fn save(&self) {
        let path = crate::util::data_dir().join("file-index.json");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let saved = StoredIndex { version: 1, indexed: self.indexed, directories: self.directories.iter().map(|(p, d)| (p.clone(), d.clone())).collect() };
        if let Ok(bytes) = serde_json::to_vec(&saved) {
            let _ = smooth_core::store::write_atomic(&path, &bytes);
        }
    }

    fn remove_tree(&mut self, path: &Path) {
        if let Some(dir) = self.directories.remove(path) {
            for child in dir.entries.into_iter().filter(|e| e.folder) {
                self.remove_tree(&path.join(child.name));
            }
        }
    }

    fn refresh_dir(&mut self, path: &Path, current: &impl Fn() -> bool, visited: &mut u64, skipped: &mut u64, changed: &mut bool, progress: &mut ScanProgress<'_>) {
        if !current() {
            return;
        }
        let modified = match timestamp(path) {
            Ok(t) => t,
            Err(_) => {
                *skipped += 1;
                return;
            }
        };
        let same = self.directories.get(path).is_some_and(|d| d.modified == modified);
        if !same {
            let old: HashSet<_> = self.directories.get(path).into_iter().flat_map(|d| d.entries.iter()).filter(|e| e.folder).map(|e| path.join(&e.name)).collect();
            let mut entries = Vec::new();
            match std::fs::read_dir(path) {
                Ok(items) => {
                    for item in items {
                        if !current() {
                            return;
                        }
                        let Ok(item) = item else {
                            *skipped += 1;
                            continue;
                        };
                        *visited += 1;
                        let name = item.file_name().to_string_lossy().into_owned();
                        match item.file_type() {
                            Ok(kind) if !kind.is_symlink() => entries.push(Entry { name, folder: kind.is_dir() }),
                            Ok(_) => *skipped += 1,
                            Err(_) => *skipped += 1,
                        }
                        progress.report(*visited, *skipped);
                    }
                }
                Err(_) => {
                    *skipped += 1;
                    return;
                }
            }
            let new: HashSet<_> = entries.iter().filter(|e| e.folder).map(|e| path.join(&e.name)).collect();
            for removed in old.difference(&new) {
                self.remove_tree(removed);
            }
            self.directories.insert(path.to_path_buf(), Directory { modified, entries });
            *changed = true;
        }
        let children: Vec<_> = self.directories.get(path).into_iter().flat_map(|d| d.entries.iter()).filter(|e| e.folder).map(|e| path.join(&e.name)).collect();
        for child in children {
            self.refresh_dir(&child, current, visited, skipped, changed, progress);
            if !current() {
                return;
            }
        }
    }

    fn hits(&self, query: &str, roots: &[PathBuf], max: usize) -> (Vec<Hit>, bool) {
        let words: Vec<_> = query.split_whitespace().map(folded).collect();
        let match_path = query.contains(['\\', '/']);
        let mut found = HashSet::new();
        let mut hits = Vec::new();
        let mut limited = false;
        let mut dirs: Vec<_> = self.directories.iter().collect();
        dirs.sort_by_key(|(p, _)| p.to_string_lossy().to_lowercase());
        'dirs: for (parent, dir) in dirs {
            if !roots.iter().any(|root| parent.starts_with(root)) {
                continue;
            }
            for entry in &dir.entries {
                let path = parent.join(&entry.name);
                let display = path.to_string_lossy().into_owned();
                let text = folded(if match_path { &display } else { &entry.name });
                if !words.iter().all(|word| text.contains(word)) || !found.insert(display.to_lowercase()) {
                    continue;
                }
                if hits.len() == max {
                    limited = true;
                    break 'dirs;
                }
                hits.push(Hit { name: entry.name.clone(), path: display, folder: entry.folder });
            }
        }
        (hits, limited)
    }
}

/// Search a persistent filename index immediately, then refresh only directories whose
/// last-write timestamps changed. The first run builds the index; later runs reuse it.
pub fn search_indexed(query: &str, roots: &[PathBuf], max: usize, current: impl Fn() -> bool, mut emit: impl FnMut(Update)) {
    if query.trim().is_empty() || max == 0 || !current() {
        return;
    }
    let index = INDEX.get_or_init(|| Mutex::new(Index::load()));
    let Ok(mut index) = index.lock() else { return };
    if !index.indexed {
        emit(Update { finished: true, ..Default::default() });
        return;
    }
    refresh_index(&mut index, query, roots, max, &current, false, &mut emit);
}

/// Whether a complete local index has already been saved.
pub fn index_ready() -> bool {
    INDEX.get_or_init(|| Mutex::new(Index::load())).lock().map(|index| index.indexed).unwrap_or(false)
}

/// Build the local index after the user explicitly asks. Once saved, normal searches
/// reuse it and refresh changed directories without asking again.
pub fn build_index(query: &str, roots: &[PathBuf], max: usize, current: impl Fn() -> bool, mut emit: impl FnMut(Update)) {
    if max == 0 || !current() {
        return;
    }
    let index = INDEX.get_or_init(|| Mutex::new(Index::load()));
    let Ok(mut index) = index.lock() else { return };
    refresh_index(&mut index, query, roots, max, &current, true, &mut emit);
}

fn refresh_index(index: &mut Index, query: &str, roots: &[PathBuf], max: usize, current: &impl Fn() -> bool, initial: bool, emit: &mut impl FnMut(Update)) {
    let (hits, limited) = index.hits(query, roots, max);
    emit(Update { hits, limited, indexed: index.indexed, finished: !initial, refreshing: !initial, ..Default::default() });
    let (mut visited, mut skipped, mut changed) = (0, 0, false);
    let indexed = index.indexed;
    let mut report_progress = |visited, skipped| {
        emit(Update { visited, skipped, finished: !initial, refreshing: !initial, indexed, ..Default::default() });
    };
    let mut progress = ScanProgress { last: Instant::now(), emit: &mut report_progress };
    for root in roots {
        if !current() {
            return;
        }
        index.refresh_dir(root, current, &mut visited, &mut skipped, &mut changed, &mut progress);
    }
    if current() {
        if initial {
            index.indexed = true;
            changed = true;
        }
        if changed {
            index.save();
        }
        let (hits, limited) = index.hits(query, roots, max);
        emit(Update { hits, visited, skipped, finished: true, limited, indexed: index.indexed, refreshing: false });
    }
}

/// Emit cumulative snapshots while scanning. Cancellation is checked between every entry and
/// directory. Access-denied/offline entries are skipped, never opened with elevated privileges.
/// Directory links are not followed, so junctions cannot form cycles or escape the selected roots.
pub fn scan(query: &str, roots: &[PathBuf], max: usize, current: impl Fn() -> bool, mut emit: impl FnMut(Update)) {
    let words: Vec<String> = query.split_whitespace().map(folded).collect();
    if words.is_empty() || max == 0 || !current() {
        return;
    }
    let match_path = query.contains(['\\', '/']);
    let mut update = Update::default();
    let mut sent = Instant::now();
    let mut found = HashSet::new();
    let mut completed: Vec<PathBuf> = vec![];
    emit(update.clone());
    for root in roots {
        if !current() {
            return;
        }
        if completed.iter().any(|p| root.starts_with(p)) {
            continue;
        }
        let mut queue = VecDeque::from([root.clone()]);
        while let Some(dir) = queue.pop_front() {
            if !current() {
                return;
            }
            if completed.iter().any(|p| dir.starts_with(p)) {
                continue;
            }
            let entries = match std::fs::read_dir(&dir) {
                Ok(entries) => entries,
                Err(_) => {
                    update.skipped += 1;
                    continue;
                }
            };
            for entry in entries {
                if !current() {
                    return;
                }
                let Ok(entry) = entry else {
                    update.skipped += 1;
                    continue;
                };
                update.visited += 1;
                let Ok(kind) = entry.file_type() else {
                    update.skipped += 1;
                    continue;
                };
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                let text = folded(if match_path { path.to_str().unwrap_or(&name) } else { &name });
                if words.iter().all(|word| text.contains(word)) {
                    let display = path.to_string_lossy().into_owned();
                    if found.insert(display.to_lowercase()) {
                        update.hits.push(Hit { name, path: display, folder: kind.is_dir() });
                        if update.hits.len() >= max {
                            update.limited = true;
                            update.finished = true;
                            if current() {
                                emit(update);
                            }
                            return;
                        }
                    }
                }
                if kind.is_dir() && !kind.is_symlink() {
                    queue.push_back(path);
                } else if kind.is_symlink() {
                    update.skipped += 1;
                }
                if sent.elapsed() >= Duration::from_millis(250) {
                    emit(update.clone());
                    sent = Instant::now();
                }
            }
        }
        completed.push(root.clone());
    }
    if current() {
        update.finished = true;
        emit(update);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Tree(PathBuf);
    impl Tree {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("smooth-file-search-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            std::fs::create_dir_all(&root).unwrap();
            Self(root)
        }
        fn file(&self, name: &str) {
            let path = self.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"contents are never searched").unwrap();
        }
    }
    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn run(query: &str, roots: &[PathBuf], max: usize) -> Update {
        let mut last = Update::default();
        scan(query, roots, max, || true, |u| last = u);
        last
    }
    #[test]
    fn finds_unindexed_nested_files_and_folders_without_reading_contents() {
        let tree = Tree::new();
        tree.file("nested/deep/Hóa đơn tháng 12.pdf");
        tree.file("nested/unrelated.txt");
        let u = run("hoa don 12", std::slice::from_ref(&tree.0), 50);
        assert!(u.finished);
        assert_eq!(u.hits.len(), 1);
        assert!(u.hits[0].name.ends_with(".pdf"));
        assert!(run("contents are never searched", std::slice::from_ref(&tree.0), 50).hits.is_empty());
        let dirs = run("nested", std::slice::from_ref(&tree.0), 50);
        assert_eq!(dirs.hits.len(), 1);
        assert!(dirs.hits[0].folder);
    }
    #[test]
    fn overlapping_roots_do_not_duplicate_results() {
        let tree = Tree::new();
        tree.file("nested/report.txt");
        let u = run("report", &[tree.0.join("nested"), tree.0.clone(), tree.0.clone()], 50);
        assert_eq!(u.hits.len(), 1);
    }
    #[test]
    fn cancellation_stops_without_a_finished_or_stale_snapshot() {
        let tree = Tree::new();
        tree.file("report.txt");
        let calls = std::cell::Cell::new(0);
        let mut snapshots = vec![];
        scan(
            "report",
            std::slice::from_ref(&tree.0),
            50,
            || {
                calls.set(calls.get() + 1);
                calls.get() < 3
            },
            |u| snapshots.push(u),
        );
        assert!(snapshots.iter().all(|u| !u.finished));
        assert!(snapshots.iter().all(|u| u.hits.is_empty()));
    }
    #[test]
    fn result_limit_and_unreadable_roots_are_reported() {
        let tree = Tree::new();
        tree.file("report-a.txt");
        tree.file("report-b.txt");
        let u = run("report", std::slice::from_ref(&tree.0), 1);
        assert!(u.finished && u.limited);
        assert_eq!(u.hits.len(), 1);
        let u = run("report", &[tree.0.join("missing"), tree.0.clone()], 50);
        assert_eq!(u.skipped, 1);
        assert_eq!(u.hits.len(), 2);
    }

    #[test]
    fn indexed_refresh_reuses_unchanged_directories_and_adds_new_names() {
        let tree = Tree::new();
        tree.file("nested/first.txt");
        let mut index = Index::default();
        let mut visited = 0;
        let (mut skipped, mut changed) = (0, false);
        index.refresh_dir(&tree.0, &|| true, &mut visited, &mut skipped, &mut changed, &mut ScanProgress { last: Instant::now(), emit: &mut |_, _| {} });
        assert!(changed && visited >= 2);

        visited = 0;
        changed = false;
        index.refresh_dir(&tree.0, &|| true, &mut visited, &mut skipped, &mut changed, &mut ScanProgress { last: Instant::now(), emit: &mut |_, _| {} });
        assert!(!changed && visited == 0);

        // Some Windows filesystems/runners expose directory mtimes at whole-second
        // resolution; make sure the new write crosses that boundary.
        std::thread::sleep(Duration::from_millis(1_100));
        tree.file("nested/second.txt");
        visited = 0;
        changed = false;
        index.refresh_dir(&tree.0, &|| true, &mut visited, &mut skipped, &mut changed, &mut ScanProgress { last: Instant::now(), emit: &mut |_, _| {} });
        assert!(changed && visited > 0);
        let (hits, _) = index.hits("second", std::slice::from_ref(&tree.0), 50);
        assert_eq!(hits.len(), 1);
        assert!(hits[0].path.ends_with("second.txt"));
    }

    #[test]
    fn indexed_refresh_removes_renamed_subtrees() {
        let tree = Tree::new();
        tree.file("old/report.txt");
        let mut index = Index::default();
        let (mut visited, mut skipped, mut changed) = (0, 0, false);
        index.refresh_dir(&tree.0, &|| true, &mut visited, &mut skipped, &mut changed, &mut ScanProgress { last: Instant::now(), emit: &mut |_, _| {} });
        // Moving a directory also changes its parent's mtime, which may be
        // reported only at whole-second resolution on Windows CI.
        std::thread::sleep(Duration::from_millis(1_100));
        std::fs::rename(tree.0.join("old"), tree.0.join("new")).unwrap();
        index.refresh_dir(&tree.0, &|| true, &mut visited, &mut skipped, &mut changed, &mut ScanProgress { last: Instant::now(), emit: &mut |_, _| {} });
        assert!(index.hits("old", std::slice::from_ref(&tree.0), 50).0.is_empty());
        assert_eq!(index.hits("report", std::slice::from_ref(&tree.0), 50).0.len(), 1);
    }
}

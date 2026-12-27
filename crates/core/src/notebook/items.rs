//! What a notebook keeps beside its sources, each as one file in a folder
//! of its kind: notes, conversations and study sets.

use std::io::Write as _;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use super::{Notebook, not_found, unix_secs, valid_id};
use crate::{Error, Result};

/// A file in one of the notebook's folders, by id, with its last change.
pub struct Item {
    pub id: String,
    /// Unix seconds.
    pub updated: u64,
}

/// Conversation the command line writes to, and the one conversation of
/// notebooks made before they could hold several.
pub const FIRST_CHAT: &str = "log";

/// Splits a note file into its title (the first line's `# ` heading) and body.
fn split_note(raw: &str) -> (String, String) {
    match raw.strip_prefix("# ") {
        Some(rest) => {
            let (title, body) = rest.split_once('\n').unwrap_or((rest, ""));
            (
                title.trim().to_string(),
                body.trim_start_matches(['\n', '\r']).to_string(),
            )
        }
        None => (String::new(), raw.to_string()),
    }
}

impl Notebook {
    /// The file of an item in one of the notebook's folders.
    pub fn item_path(&self, folder: &str, id: &str, ext: &str) -> Result<PathBuf> {
        if !valid_id(id) {
            return Err(not_found(format!("Nothing in {folder} is called “{id}”.")));
        }
        Ok(self.dir.join(folder).join(format!("{id}.{ext}")))
    }

    /// Items in a folder with the given extension, most recently changed first.
    pub fn items(&self, folder: &str, ext: &str) -> Result<Vec<Item>> {
        let entries = match std::fs::read_dir(self.dir.join(folder)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        let mut items = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(id) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|id| valid_id(id))
            else {
                continue;
            };
            if path.extension().and_then(|e| e.to_str()) != Some(ext) {
                continue;
            }
            let updated = entry
                .metadata()
                .and_then(|m| m.modified())
                .map_or(0, unix_secs);
            items.push(Item {
                id: id.to_string(),
                updated,
            });
        }
        items.sort_by(|a, b| b.updated.cmp(&a.updated).then_with(|| b.id.cmp(&a.id)));
        Ok(items)
    }

    /// An unused id for a new item: the time in milliseconds, so ids sort by age.
    pub fn new_item_id(&self, folder: &str, ext: &str) -> String {
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        (ms..)
            .map(|n| n.to_string())
            .find(|id| !self.dir.join(folder).join(format!("{id}.{ext}")).exists())
            .expect("an unused id exists")
    }

    pub fn delete_item(&self, folder: &str, id: &str, ext: &str) -> Result<()> {
        std::fs::remove_file(self.item_path(folder, id, ext)?).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => {
                not_found(format!("Nothing in {folder} is called “{id}”."))
            }
            _ => e.into(),
        })
    }

    /// Moves one of the notebook's files into the trash, so it can be restored.
    pub fn trash_item(&self, folder: &str, id: &str, ext: &str) -> Result<()> {
        let from = self.item_path(folder, id, ext)?;
        if !from.exists() {
            return Err(not_found(format!("Nothing in {folder} is called “{id}”.")));
        }
        let to = self.trash_path(folder, id, ext);
        move_file(&from, &to)
    }

    /// Moves a trashed item back into its folder.
    pub fn restore_item(&self, folder: &str, id: &str, ext: &str) -> Result<()> {
        let to = self.item_path(folder, id, ext)?;
        let from = self.trash_path(folder, id, ext);
        if !from.exists() {
            return Err(not_found(format!(
                "Nothing in the trash is called “{id}”."
            )));
        }
        if to.exists() {
            return Err(Error::Invalid(format!("“{id}” is already in {folder}.")));
        }
        move_file(&from, &to)
    }

    /// True when an item waits in the trash to be restored.
    pub fn trashed(&self, folder: &str, id: &str, ext: &str) -> bool {
        valid_id(id) && self.trash_path(folder, id, ext).exists()
    }

    /// Where a deleted item waits so the delete can be undone.
    fn trash_path(&self, folder: &str, id: &str, ext: &str) -> PathBuf {
        self.dir
            .join(".trash")
            .join(folder)
            .join(format!("{id}.{ext}"))
    }

    pub fn append_chat(&self, chat: &str, record: &impl Serialize) -> Result<()> {
        let line = serde_json::to_string(record).map_err(|e| Error::Invalid(e.to_string()))?;
        let path = self.item_path("chats", chat, "jsonl")?;
        std::fs::create_dir_all(self.dir.join("chats"))?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        writeln!(file, "{line}")?;
        Ok(())
    }

    /// A note's title and Markdown body.
    pub fn read_note(&self, id: &str) -> Result<(String, String)> {
        let raw =
            std::fs::read_to_string(self.item_path("notes", id, "md")?).map_err(|e| {
                match e.kind() {
                    std::io::ErrorKind::NotFound => {
                        not_found(format!("No note “{id}” in this notebook."))
                    }
                    _ => e.into(),
                }
            })?;
        Ok(split_note(&raw))
    }

    pub fn write_note(&self, id: &str, title: &str, body: &str) -> Result<()> {
        let path = self.item_path("notes", id, "md")?;
        std::fs::create_dir_all(self.dir.join("notes"))?;
        let title = title.trim().replace(['\n', '\r'], " ");
        let title = if title.is_empty() {
            "Untitled note"
        } else {
            &title
        };
        let tmp = path.with_extension("md.tmp");
        std::fs::write(&tmp, format!("# {title}\n\n{}\n", body.trim_end()))?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    /// Merges the notes in `from` into the note `into`. Each merged note
    /// becomes a `##` heading over its body, appended after the target's own
    /// text. The merged notes are deleted. Returns an error if `into` is among
    /// `from` or if `from` is empty.
    pub fn merge_notes(&self, into: &str, from: &[String]) -> Result<()> {
        if from.is_empty() {
            return Err(Error::Invalid(
                "Choose another note to merge into this one.".into(),
            ));
        }
        if from.iter().any(|id| id == into) {
            return Err(Error::Invalid("A note can't be merged into itself.".into()));
        }
        let (title, body) = self.read_note(into)?;
        let mut parts = vec![body.trim_end().to_string()];
        for id in from {
            let (merged_title, merged_body) = self.read_note(id)?;
            let heading = if merged_title.is_empty() {
                "Untitled note"
            } else {
                &merged_title
            };
            let section = if merged_body.trim().is_empty() {
                format!("## {heading}")
            } else {
                format!("## {heading}\n\n{}", merged_body.trim_end())
            };
            parts.push(section);
        }
        self.write_note(into, &title, &parts.join("\n\n"))?;
        for id in from {
            self.delete_item("notes", id, "md")?;
        }
        Ok(())
    }
}

/// Moves a file or folder, making the destination's folders first. Falls back to
/// a copy and remove when a rename cannot cross drives or file systems.
pub(super) fn move_file(from: &std::path::Path, to: &std::path::Path) -> Result<()> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(e.into()),
        Err(_) => {
            if from.is_dir() {
                copy_dir(from, to)?;
                std::fs::remove_dir_all(from)?;
            } else {
                std::fs::copy(from, to)?;
                std::fs::remove_file(from)?;
            }
            Ok(())
        }
    }
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_keep_title_and_body_and_ids_stay_in_their_folder() {
        let dir = std::env::temp_dir().join(format!("bowerbird-notes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let nb = Notebook::open_or_create(&dir, "History").unwrap();
        let id = nb.new_item_id("notes", "md");
        let body = "The war ended in 1648 [[A0|signed in 1648]].\n\n# Not a title";
        nb.write_note(&id, "Causes\nof the war", body).unwrap();
        assert_eq!(
            nb.read_note(&id).unwrap(),
            ("Causes of the war".to_string(), format!("{body}\n"))
        );
        let listed: Vec<String> = nb
            .items("notes", "md")
            .unwrap()
            .into_iter()
            .map(|i| i.id)
            .collect();
        assert_eq!(listed, std::slice::from_ref(&id));
        assert!(nb.item_path("notes", "../notebook", "md").is_err());
        assert!(nb.read_note("missing").is_err());
        nb.delete_item("notes", &id, "md").unwrap();
        assert!(nb.items("notes", "md").unwrap().is_empty());
    }

    #[test]
    fn merging_notes_joins_them_under_their_titles_and_removes_them() {
        let dir = std::env::temp_dir().join(format!("bowerbird-merge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let nb = Notebook::open_or_create(&dir, "History").unwrap();
        nb.write_note("a", "Causes", "The war began over religion.")
            .unwrap();
        nb.write_note("b", "Dates", "It ended in 1648 [[A0|1648]].")
            .unwrap();
        std::fs::write(
            nb.item_path("notes", "c", "md").unwrap(),
            "No heading here.\n",
        )
        .unwrap();

        // A bad id changes nothing, not even the notes read before it.
        assert!(
            nb.merge_notes("a", &["b".into(), "missing".into()])
                .is_err()
        );
        assert_eq!(
            nb.read_note("a").unwrap().1,
            "The war began over religion.\n"
        );
        assert!(nb.merge_notes("a", &["a".into()]).is_err());
        assert!(nb.merge_notes("a", &[]).is_err());

        nb.merge_notes("a", &["b".into(), "c".into()]).unwrap();
        assert_eq!(
            nb.read_note("a").unwrap(),
            (
                "Causes".to_string(),
                "The war began over religion.\n\n## Dates\n\nIt ended in 1648 [[A0|1648]].\n\n## Untitled note\n\nNo heading here.\n".to_string()
            )
        );
        let listed: Vec<String> = nb
            .items("notes", "md")
            .unwrap()
            .into_iter()
            .map(|i| i.id)
            .collect();
        assert_eq!(listed, vec!["a".to_string()]);
        assert!(nb.read_note("b").is_err());
    }
}

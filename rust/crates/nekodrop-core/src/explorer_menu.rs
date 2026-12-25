// SPDX-License-Identifier: GPL-2.0-only
//! Device flyout of the Windows 11 Explorer entry (`app/shellext/shell.cpp`).
//!
//! The shell extension runs inside Explorer and has to answer quickly, so it
//! never talks to the client. The client publishes a small text snapshot of the
//! devices it currently knows; the extension reads it when the menu is built.
//! A click starts `nekodrop.exe --send-to <id> --send <files>`.
//!
//! Device names come from the network and the file is only a hint: it carries an
//! opaque id and a sanitized label per device, and the client resolves the id
//! against its own live device list, never against the file.
//!
//! File format (UTF-8, `\n` separated, written atomically):
//!
//! ```text
//! nekodrop-menu 1
//! <unix seconds when written>
//! <label of the "choose device" entry>
//! <id>\t<label>        (one line per device, at most MAX_ENTRIES)
//! ```

use crate::default_target::{DefaultDevices, DefaultTarget};
use crate::device_roster::PeerDevice;
use crate::settings::Settings;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const FILE_NAME: &str = "explorer-menu.txt";
pub const MAX_ENTRIES: usize = 10;
/// The shell extension ignores a snapshot older than this.
pub const MAX_AGE_SECS: u64 = 120;
/// Snapshots from a clock slightly ahead of ours are still accepted.
const MAX_FUTURE_SECS: u64 = 60;
const MAX_FILE_BYTES: usize = 16 * 1024;
const HEADER: &str = "nekodrop-menu 1";
const ID_LEN: usize = 16;
const MAX_NAME_CHARS: usize = 40;
const MAX_LABEL_CHARS: usize = 80;
const REFRESH: Duration = Duration::from_secs(30);
const DEBOUNCE: Duration = Duration::from_secs(1);
const FALLBACK_CHOOSE: &str = "Choose device...";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
    pub id: String,
    pub label: String,
}

/// Characters that are invisible or reorder text: bidi controls, zero-width and
/// other format characters, line and paragraph separators, tag characters.
fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{00AD}' | '\u{061C}' | '\u{180E}'
        | '\u{200B}'..='\u{200F}'
        | '\u{2028}'..='\u{202E}'
        | '\u{2060}'..='\u{206F}'
        | '\u{FEFF}'
        | '\u{FFF9}'..='\u{FFFB}'
        | '\u{E0000}'..='\u{E007F}')
}

/// Makes a network-supplied name safe to show as a menu title: control and
/// bidi characters are removed, whitespace is collapsed, `&` (a menu
/// accelerator) becomes a fullwidth ampersand, and the length is capped.
pub fn sanitize_label(raw: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut pending_space = false;
    for c in raw.chars() {
        if is_invisible(c) {
            continue;
        }
        if c.is_control() || c.is_whitespace() {
            pending_space = !out.is_empty();
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        out.push(if c == '&' { '\u{FF06}' } else { c });
    }
    if out.chars().count() > max_chars {
        let keep = max_chars.saturating_sub(1);
        out = out.chars().take(keep).collect::<String>();
        out.truncate(out.trim_end().len());
        out.push('\u{2026}');
    }
    out
}

pub fn valid_id(id: &str) -> bool {
    id.len() == ID_LEN && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Opaque handle of a device: a truncated SHA-256 over protocol and the same key
/// that pins a default device (the name, or the peer id for LocalSend). Two
/// devices that a default device could not tell apart share an id.
pub fn menu_id(d: &PeerDevice) -> Option<String> {
    let target = DefaultTarget::from_device(d);
    if target.key.is_empty() || !DefaultTarget::is_pinnable(&target.protocol) {
        return None;
    }
    let key = if target.protocol == DefaultTarget::LOCAL_SEND {
        target.key.clone()
    } else {
        target.key.to_ascii_lowercase()
    };
    let mut hash = Sha256::new();
    hash.update(target.protocol.as_bytes());
    hash.update([0u8]);
    hash.update(key.as_bytes());
    Some(hex::encode(&hash.finalize()[..ID_LEN / 2]))
}

/// The menu entries for the devices that can be sent to right now. Devices
/// that share an id are left out: a click on them would be rejected anyway.
pub fn entries_from_peers(peers: &[PeerDevice]) -> Vec<MenuEntry> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut found: Vec<(String, &PeerDevice)> = Vec::new();
    for d in peers.iter().filter(|d| !d.for_ask && !d.unsupported) {
        if let Some(id) = menu_id(d) {
            *seen.entry(id.clone()).or_default() += 1;
            found.push((id, d));
        }
    }
    let mut entries: Vec<MenuEntry> = found
        .into_iter()
        .filter(|(id, _)| seen[id] == 1)
        .filter_map(|(id, d)| {
            let name = sanitize_label(&d.name, MAX_NAME_CHARS);
            if name.is_empty() {
                return None;
            }
            let label = format!("{} \u{b7} {}", name, DefaultTarget::protocol_label(&d.protocol));
            Some(MenuEntry { id, label: sanitize_label(&label, MAX_LABEL_CHARS) })
        })
        .collect();
    entries.sort_by(|a, b| {
        a.label.to_lowercase().cmp(&b.label.to_lowercase()).then_with(|| a.id.cmp(&b.id))
    });
    entries.truncate(MAX_ENTRIES);
    entries
}

pub fn render(entries: &[MenuEntry], choose: &str, now_unix: u64) -> String {
    let mut choose = sanitize_label(choose, MAX_LABEL_CHARS);
    if choose.is_empty() {
        choose = FALLBACK_CHOOSE.to_string();
    }
    let mut text = format!("{HEADER}\n{now_unix}\n{choose}\n");
    for e in entries.iter().take(MAX_ENTRIES) {
        text.push_str(&format!("{}\t{}\n", e.id, e.label));
    }
    text
}

/// Reads a snapshot the way the shell extension does. `None` for anything that
/// is malformed, too old, or has no devices: the entry then stays a plain command.
pub fn parse(raw: &str, now_unix: u64) -> Option<(String, Vec<MenuEntry>)> {
    if raw.len() > MAX_FILE_BYTES {
        return None;
    }
    let mut lines = raw.split('\n');
    if lines.next()? != HEADER {
        return None;
    }
    let stamp = lines.next()?;
    if stamp.is_empty() || stamp.len() > 12 || !stamp.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let stamp: u64 = stamp.parse().ok()?;
    if stamp > now_unix + MAX_FUTURE_SECS || now_unix.saturating_sub(stamp) > MAX_AGE_SECS {
        return None;
    }
    let mut choose = sanitize_label(lines.next()?, MAX_LABEL_CHARS);
    if choose.is_empty() {
        choose = FALLBACK_CHOOSE.to_string();
    }
    let mut entries = Vec::new();
    for line in lines {
        let Some((id, label)) = line.split_once('\t') else {
            continue;
        };
        let label = sanitize_label(label, MAX_LABEL_CHARS);
        if valid_id(id) && !label.is_empty() && entries.len() < MAX_ENTRIES {
            entries.push(MenuEntry { id: id.to_string(), label });
        }
    }
    (!entries.is_empty()).then_some((choose, entries))
}

/// The id after `--send-to`, if there is exactly a well-formed one. Everything
/// else (missing value, another option, a path, a name) is ignored.
pub fn send_to_arg(args: &[String]) -> Option<String> {
    let at = args.iter().position(|a| a == "--send-to")?;
    let id = args.get(at + 1)?;
    valid_id(id).then(|| id.clone())
}

pub fn snapshot_path(data_dir: &Path) -> PathBuf {
    data_dir.join(FILE_NAME)
}

fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("txt.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Keeps the snapshot file in step with the device list: rewritten when the
/// list changes (at most once a second), refreshed while it stays the same, and
/// removed when there is nothing to show and when the client exits.
pub struct Publisher {
    path: Option<PathBuf>,
    last: Option<(Vec<MenuEntry>, String)>,
    written: Option<Instant>,
    present: bool,
}

impl Publisher {
    /// `None` disables publishing (for example a development build). A file left
    /// behind by an earlier run is removed: its devices are no longer known.
    pub fn new(path: Option<PathBuf>) -> Self {
        if let Some(p) = &path {
            let _ = fs::remove_file(p);
        }
        Self { path, last: None, written: None, present: false }
    }

    pub fn publish(&mut self, entries: &[MenuEntry], choose: &str, unix_now: u64, now: Instant) {
        let Some(path) = &self.path else {
            return;
        };
        if entries.is_empty() {
            self.clear();
            return;
        }
        let changed = self.last.as_ref().is_none_or(|(e, c)| e != entries || c != choose);
        let wait = if changed { DEBOUNCE } else { REFRESH };
        if self.written.is_some_and(|t| now.duration_since(t) < wait) {
            return;
        }
        self.written = Some(now);
        if write_atomic(path, &render(entries, choose, unix_now)).is_ok() {
            self.last = Some((entries.to_vec(), choose.to_string()));
            self.present = true;
        }
    }

    pub fn clear(&mut self) {
        self.last = None;
        self.written = None;
        if std::mem::take(&mut self.present) {
            if let Some(p) = &self.path {
                let _ = fs::remove_file(p);
            }
        }
    }
}

impl Drop for Publisher {
    fn drop(&mut self) {
        self.clear();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuPoll {
    Waiting,
    Ready(Box<PeerDevice>),
    /// Several live devices share the id; carries the name for the message.
    Ambiguous(String),
    /// The device's protocol is switched off; carries the reason.
    Blocked(String),
    TimedOut,
}

/// One send started from the flyout: waits for the device with this id like an
/// automatic send to a default device, but touches no stored setting.
#[derive(Debug)]
pub struct MenuSend {
    id: String,
    deadline: Instant,
    ambiguous: Option<String>,
}

impl MenuSend {
    pub const WAIT_WINDOW: Duration = crate::default_target::DefaultAutoDispatch::DEFAULT_WAIT_WINDOW;

    /// `None` when `id` is not a well-formed menu id.
    pub fn start(id: &str, now: Instant) -> Option<Self> {
        valid_id(id).then(|| Self {
            id: id.to_string(),
            deadline: now + Self::WAIT_WINDOW,
            ambiguous: None,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn remaining_seconds(&self, now: Instant) -> u64 {
        if now >= self.deadline {
            return 0;
        }
        self.deadline.duration_since(now).as_secs_f64().ceil() as u64
    }

    /// Looks the id up in the live device list. Once two devices have shared the
    /// id, it stays rejected: losing one of them cannot settle which was meant.
    pub fn poll(&mut self, live: &[PeerDevice], settings: &Settings, now: Instant) -> MenuPoll {
        let matches: Vec<&PeerDevice> = live
            .iter()
            .filter(|d| !d.for_ask && !d.unsupported && menu_id(d).as_deref() == Some(self.id.as_str()))
            .collect();
        if matches.len() > 1 && self.ambiguous.is_none() {
            self.ambiguous = Some(matches[0].name.trim().to_string());
        }
        if let Some(name) = &self.ambiguous {
            return MenuPoll::Ambiguous(name.clone());
        }
        if let Some(d) = matches.first() {
            let reason = DefaultDevices::protocol_blocked_reason(&DefaultTarget::from_device(d), settings);
            if !reason.is_empty() {
                return MenuPoll::Blocked(reason);
            }
            if !d.busy {
                return MenuPoll::Ready(Box::new((*d).clone()));
            }
        }
        if now >= self.deadline {
            MenuPoll::TimedOut
        } else {
            MenuPoll::Waiting
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(id: &str, name: &str, protocol: &str) -> PeerDevice {
        PeerDevice::new(id, name, protocol)
    }

    #[test]
    fn labels_lose_control_and_bidi_characters() {
        assert_eq!(sanitize_label("Kevin\u{202E}s\u{200B} iPhone\u{0}\u{7}", 40), "Kevins iPhone");
        assert_eq!(sanitize_label("a\u{2066}b\u{2069}c\u{FEFF}d\u{061C}", 40), "abcd");
        assert_eq!(sanitize_label("  two \t\r\n lines  ", 40), "two lines");
        assert_eq!(sanitize_label("\u{202E}\u{0}", 40), "");
    }

    #[test]
    fn ampersand_cannot_become_an_accelerator() {
        let label = sanitize_label("Tom & Jerry&&", 40);
        assert!(!label.contains('&'));
        assert_eq!(label, "Tom \u{FF06} Jerry\u{FF06}\u{FF06}");
    }

    #[test]
    fn labels_are_capped_by_characters() {
        let label = sanitize_label(&"\u{732b}".repeat(100), 10);
        assert_eq!(label.chars().count(), 10);
        assert!(label.ends_with('\u{2026}'));
        assert_eq!(sanitize_label("short", 10), "short");
        assert_eq!(sanitize_label(&"x".repeat(10), 10), "x".repeat(10));
    }

    #[test]
    fn ids_are_opaque_stable_and_follow_default_device_matching() {
        let a = menu_id(&peer("1", "iPhone", "airdrop")).unwrap();
        assert!(valid_id(&a));
        assert!(!a.contains("iPhone") && !a.contains("iphone"));
        assert_eq!(menu_id(&peer("2", "IPHONE", "airdrop")), Some(a.clone()));
        assert_ne!(menu_id(&peer("1", "iPhone", "mta2")), Some(a));
        let ls = menu_id(&peer("ls:aa", "Pixel", "localsend")).unwrap();
        assert_ne!(menu_id(&peer("ls:AA", "Pixel", "localsend")), Some(ls.clone()));
        assert_eq!(menu_id(&peer("ls:aa", "Renamed", "localsend")), Some(ls));
        assert_eq!(menu_id(&peer("x", "Thing", "plugin:sample")), None);
        assert_eq!(menu_id(&peer("x", "  ", "airdrop")), None);
    }

    #[test]
    fn entries_skip_unusable_and_ambiguous_devices_and_cap_the_list() {
        let mut ask = peer("req", "Asker", "airdrop");
        ask.for_ask = true;
        let mut old = peer("old", "Old", "airdrop");
        old.unsupported = true;
        let peers = vec![
            peer("1", "Zed", "airdrop"),
            peer("2", "twin", "airdrop"),
            peer("3", "Twin", "airdrop"),
            peer("ls:1", "alpha", "localsend"),
            peer("4", "\u{202E}", "airdrop"),
            peer("5", "plug", "plugin:sample"),
            ask,
            old,
        ];
        let entries = entries_from_peers(&peers);
        let labels: Vec<_> = entries.iter().map(|e| e.label.as_str()).collect();
        assert_eq!(labels, ["alpha \u{b7} LocalSend", "Zed \u{b7} AirDrop"]);

        let many: Vec<_> = (0..25).map(|i| peer(&i.to_string(), &format!("dev{i:02}"), "airdrop")).collect();
        let entries = entries_from_peers(&many);
        assert_eq!(entries.len(), MAX_ENTRIES);
        assert_eq!(entries_from_peers(&many), entries);
    }

    #[test]
    fn snapshot_roundtrip_and_age() {
        let entries = entries_from_peers(&[peer("1", "iPhone", "airdrop"), peer("ls:1", "Pixel", "localsend")]);
        let text = render(&entries, "Choose device...", 1_000);
        assert!(text.starts_with("nekodrop-menu 1\n1000\nChoose device...\n"));
        let (choose, back) = parse(&text, 1_000).unwrap();
        assert_eq!((choose.as_str(), &back), ("Choose device...", &entries));
        assert!(parse(&text, 1_000 + MAX_AGE_SECS).is_some());
        assert!(parse(&text, 1_000 + MAX_AGE_SECS + 1).is_none());
        assert!(parse(&text, 1_000 - MAX_FUTURE_SECS).is_some());
        assert!(parse(&text, 1_000 - MAX_FUTURE_SECS - 1).is_none());
    }

    #[test]
    fn parse_rejects_garbage_and_never_trusts_labels() {
        let id = "0123456789abcdef";
        let ok = format!("nekodrop-menu 1\n500\nPick\n{id}\tPhone\n");
        assert!(parse(&ok, 500).is_some());
        for bad in [
            String::new(),
            "nekodrop-menu 2\n500\nPick\n".to_string(),
            format!("nekodrop-menu 1\nsoon\nPick\n{id}\tPhone\n"),
            format!("nekodrop-menu 1\n500\nPick\n"),
            format!("nekodrop-menu 1\n500\nPick\nnot-an-id\tPhone\n"),
            format!("nekodrop-menu 1\n500\nPick\n{}\tPhone\n", id.to_uppercase()),
            format!("nekodrop-menu 1\n500\nPick\n{id}\t\u{202E}\n"),
            format!("{ok}{}", "x".repeat(MAX_FILE_BYTES)),
        ] {
            assert!(parse(&bad, 500).is_none(), "{bad:?}");
        }
        let hostile = format!("nekodrop-menu 1\n500\n\u{202E}\n{id}\t--send C:\\x\u{0}&\n");
        let (choose, entries) = parse(&hostile, 500).unwrap();
        assert_eq!(choose, FALLBACK_CHOOSE);
        assert_eq!(entries[0].id, id);
        assert!(!entries[0].label.contains(['&', '\u{0}']));
        let many: String = (0..30).map(|i| format!("{i:016x}\tdev{i}\n")).collect();
        assert_eq!(parse(&format!("nekodrop-menu 1\n500\nPick\n{many}"), 500).unwrap().1.len(), MAX_ENTRIES);
    }

    #[test]
    fn send_to_needs_one_well_formed_id() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let id = "0123456789abcdef";
        assert_eq!(send_to_arg(&args(&["--send-to", id, "--send", "C:\\a.txt"])), Some(id.into()));
        assert_eq!(send_to_arg(&args(&["--send", "C:\\a.txt"])), None);
        assert_eq!(send_to_arg(&args(&["--send-to"])), None);
        assert_eq!(send_to_arg(&args(&["--send-to", "--send", "C:\\a.txt"])), None);
        assert_eq!(send_to_arg(&args(&["--send-to", "iPhone", "--send"])), None);
        assert_eq!(send_to_arg(&args(&["--send-to", "0123456789ABCDEF"])), None);
        assert_eq!(send_to_arg(&args(&["--send-to", "0123456789abcdef0"])), None);
    }

    #[test]
    fn publisher_writes_refreshes_and_removes() {
        let dir = tempfile::tempdir().unwrap();
        let path = snapshot_path(dir.path());
        fs::write(&path, "left behind by a crash").unwrap();
        let mut p = Publisher::new(Some(path.clone()));
        assert!(!path.exists(), "an old file is removed on start");

        let t0 = Instant::now();
        let one = entries_from_peers(&[peer("1", "iPhone", "airdrop")]);
        p.publish(&one, "Pick", 100, t0);
        assert!(parse(&fs::read_to_string(&path).unwrap(), 100).is_some());
        assert!(!path.with_extension("txt.tmp").exists());

        // Unchanged: left alone until the refresh interval, then stamped again.
        p.publish(&one, "Pick", 110, t0 + Duration::from_secs(10));
        assert!(fs::read_to_string(&path).unwrap().contains("\n100\n"));
        p.publish(&one, "Pick", 135, t0 + Duration::from_secs(35));
        assert!(fs::read_to_string(&path).unwrap().contains("\n135\n"));

        // Changed: rewritten, but debounced to once a second.
        let two = entries_from_peers(&[peer("1", "iPhone", "airdrop"), peer("2", "Mac", "airdrop")]);
        p.publish(&two, "Pick", 135, t0 + Duration::from_millis(35_300));
        assert_eq!(parse(&fs::read_to_string(&path).unwrap(), 135).unwrap().1.len(), 1);
        p.publish(&two, "Pick", 137, t0 + Duration::from_secs(37));
        assert_eq!(parse(&fs::read_to_string(&path).unwrap(), 137).unwrap().1.len(), 2);

        // No devices: no file, so Explorer shows the plain command.
        p.publish(&[], "Pick", 140, t0 + Duration::from_secs(40));
        assert!(!path.exists());
        p.publish(&one, "Pick", 141, t0 + Duration::from_secs(41));
        assert!(path.exists());
        drop(p);
        assert!(!path.exists(), "the file goes away when the client exits");
    }

    #[test]
    fn disabled_publisher_touches_nothing() {
        let mut p = Publisher::new(None);
        p.publish(&entries_from_peers(&[peer("1", "iPhone", "airdrop")]), "Pick", 1, Instant::now());
        p.clear();
    }

    #[test]
    fn menu_send_waits_for_a_late_device_then_sends_once_it_is_idle() {
        let s = Settings::default();
        let t0 = Instant::now();
        let id = menu_id(&peer("a", "iPhone", "airdrop")).unwrap();
        let mut send = MenuSend::start(&id, t0).unwrap();
        assert_eq!(send.remaining_seconds(t0), 12);
        assert_eq!(send.poll(&[], &s, t0), MenuPoll::Waiting);
        let other = peer("o", "Other", "airdrop");
        assert_eq!(send.poll(&[other.clone()], &s, t0 + Duration::from_secs(5)), MenuPoll::Waiting);
        let mut phone = peer("a", "iPhone", "airdrop");
        phone.busy = true;
        assert_eq!(send.poll(&[phone.clone()], &s, t0 + Duration::from_secs(6)), MenuPoll::Waiting);
        phone.busy = false;
        match send.poll(&[other, phone], &s, t0 + Duration::from_secs(7)) {
            MenuPoll::Ready(d) => assert_eq!(d.id, "a"),
            x => panic!("{x:?}"),
        }
    }

    #[test]
    fn menu_send_times_out_after_the_wait_window() {
        let s = Settings::default();
        let t0 = Instant::now();
        let id = menu_id(&peer("a", "iPhone", "airdrop")).unwrap();
        let mut send = MenuSend::start(&id, t0).unwrap();
        assert_eq!(send.poll(&[], &s, t0 + Duration::from_secs(11)), MenuPoll::Waiting);
        assert_eq!(send.poll(&[], &s, t0 + Duration::from_secs(12)), MenuPoll::TimedOut);
        assert_eq!(send.remaining_seconds(t0 + Duration::from_secs(12)), 0);
    }

    #[test]
    fn menu_send_rejects_namesakes_instead_of_guessing() {
        let s = Settings::default();
        let t0 = Instant::now();
        let id = menu_id(&peer("a", "iPhone", "airdrop")).unwrap();
        let mut send = MenuSend::start(&id, t0).unwrap();
        let a = peer("a", "iPhone", "airdrop");
        let b = peer("b", "iphone", "airdrop");
        assert_eq!(send.poll(&[a.clone(), b], &s, t0), MenuPoll::Ambiguous("iPhone".into()));
        assert_eq!(send.poll(&[a], &s, t0), MenuPoll::Ambiguous("iPhone".into()));
    }

    #[test]
    fn menu_send_respects_switched_off_protocols_and_bad_ids() {
        let t0 = Instant::now();
        let ls = peer("ls:1", "Pixel", "localsend");
        let id = menu_id(&ls).unwrap();
        let mut send = MenuSend::start(&id, t0).unwrap();
        assert!(matches!(send.poll(std::slice::from_ref(&ls), &Settings::default(), t0), MenuPoll::Blocked(_)));
        let on = Settings { local_send_on: true, ..Settings::default() };
        assert!(matches!(send.poll(&[ls], &on, t0), MenuPoll::Ready(_)));
        for bad in ["", "iPhone", "0123456789ABCDEF", "0123456789abcde", "--send"] {
            assert!(MenuSend::start(bad, t0).is_none(), "{bad}");
        }
    }
}

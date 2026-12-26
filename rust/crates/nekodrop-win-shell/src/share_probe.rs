// SPDX-License-Identifier: GPL-2.0-only
//! Experimental probe (branch exp/quicklink-probe, not for merging as is):
//! can nekodrop show single devices in the Windows 11 Share window?
//!
//! Two routes are tried and everything is written to
//! `%LOCALAPPDATA%\nekodrop\quicklink-probe.log`:
//!
//! 1. QuickLink: a share to nekodrop reports a `QuickLink` instead of a plain
//!    `ReportCompleted`. Windows may then list it as a shortcut. One QuickLink
//!    per finished share is all the API allows.
//! 2. Windows People: the devices are stored as contacts with a `Share`
//!    annotation and a rank, which is how apps fill the suggestions row of the
//!    Share window. Storing needs package identity, which only a process
//!    started from the `nekodrop.shell` package has, so the client starts
//!    `nekodrop.exe --share-probe-sync` through the package (see `request_sync`).
//!
//! Device names come from the network: only opaque ids and sanitized labels from
//! `nekodrop_core::explorer_menu` are used, and an activation is only turned
//! into a send when its id is well formed (the client then resolves it against
//! its own live device list, like the Explorer flyout does).

use nekodrop_core::explorer_menu::{self, MenuEntry};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::core::HSTRING;
use windows::ApplicationModel::Contacts::{
    Contact, ContactAnnotation, ContactAnnotationOperations, ContactAnnotationStoreAccessType,
    ContactListOtherAppReadAccess, ContactManager, ContactStoreAccessType,
};
use windows::ApplicationModel::DataTransfer::ShareTarget::{QuickLink, ShareOperation};
use windows::ApplicationModel::DataTransfer::StandardDataFormats;
use windows::ApplicationModel::UserDataAccounts::{
    UserDataAccount, UserDataAccountManager, UserDataAccountStoreAccessType,
};
use windows::Foundation::{PropertyValue, Uri};
use windows::Storage::Streams::RandomAccessStreamReference;
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::UI::Shell::{ApplicationActivationManager, IApplicationActivationManager, AO_NONE};

pub const SYNC_ARG: &str = "--share-probe-sync";
const ACCOUNT_NAME: &str = "com.microsoft.peoplecontract";
const SYSTEM_PFN: &str = "com.microsoft.windows.system";
const LIST_NAME: &str = "nekodrop devices";
const QUICKLINK_PREFIX: &str = "nd:";
const GENERIC_QUICKLINK: &str = "nd:probe";
const MAX_LOG_BYTES: u64 = 512 * 1024;
const RESYNC: Duration = Duration::from_secs(600);

static LOG_GATE: Mutex<()> = Mutex::new(());
static SYNC_BUSY: AtomicBool = AtomicBool::new(false);
static SYNC_STATE: Mutex<Option<(String, Instant)>> = Mutex::new(None);
static SHARE_TARGET: Mutex<Option<String>> = Mutex::new(None);

fn data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("nekodrop"))
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

/// UTC wall clock from a unix time, so the log is readable without a tool.
fn stamp(unix: u64) -> String {
    let (days, rem) = (unix / 86_400, unix % 86_400);
    // Civil-from-days (Howard Hinnant), valid for the whole range we need.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

pub fn log(msg: &str) {
    let Some(dir) = data_dir() else {
        return;
    };
    let _gate = LOG_GATE.lock();
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("quicklink-probe.log");
    if fs::metadata(&path).is_ok_and(|m| m.len() > MAX_LOG_BYTES) {
        let _ = fs::remove_file(&path);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{} pid={} {}", stamp(unix_now()), std::process::id(), msg);
    }
}

/// Full name of the package this process runs in, `None` without package identity.
pub fn package_full_name() -> Option<String> {
    unsafe {
        let mut len = 0u32;
        let rc = GetCurrentPackageFullName(&mut len, windows::core::PWSTR::null());
        // 122 = ERROR_INSUFFICIENT_BUFFER (we asked for the size), 15700 = no package.
        if rc.0 != 122 || len == 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize];
        let rc = GetCurrentPackageFullName(&mut len, windows::core::PWSTR(buf.as_mut_ptr()));
        if rc.0 != 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]))
    }
}

fn snapshot() -> Option<(String, Vec<MenuEntry>)> {
    let path = data_dir()?.join(explorer_menu::FILE_NAME);
    let raw = fs::read_to_string(path).ok()?;
    explorer_menu::parse(&raw, unix_now())
}

fn quicklink_id_to_device(id: &str) -> Option<String> {
    let dev = id.strip_prefix(QUICKLINK_PREFIX)?;
    explorer_menu::valid_id(dev).then(|| dev.to_string())
}

/// The device the current share activation asked for, if any (left in place).
pub fn peek_share_target() -> Option<String> {
    SHARE_TARGET.lock().ok().and_then(|t| t.clone())
}

/// Same, taken once: the client turns it into `--send --send-to <id>`.
pub fn take_share_target() -> Option<String> {
    SHARE_TARGET.lock().ok().and_then(|mut t| t.take())
}

/// Logs what Windows handed us for this share and remembers a device the user
/// picked in the Share window (QuickLink id or contact remote id).
pub fn log_activation(op: &ShareOperation) {
    let ql = op.QuickLinkId().map(|s| s.to_string_lossy()).unwrap_or_default();
    let mut contacts: Vec<String> = Vec::new();
    if let Ok(list) = op.Contacts() {
        for c in list {
            contacts.push(c.RemoteId().map(|s| s.to_string_lossy()).unwrap_or_default());
        }
    }
    let mut formats = Vec::new();
    let mut title = String::new();
    if let Ok(data) = op.Data() {
        title = data
            .Properties()
            .and_then(|p| p.Title())
            .map(|s| explorer_menu::sanitize_label(&s.to_string_lossy(), 60))
            .unwrap_or_default();
        for (name, fmt) in [
            ("StorageItems", StandardDataFormats::StorageItems()),
            ("Bitmap", StandardDataFormats::Bitmap()),
            ("WebLink", StandardDataFormats::WebLink()),
            ("Text", StandardDataFormats::Text()),
        ] {
            if let Ok(f) = fmt {
                if data.Contains(&f).unwrap_or(false) {
                    formats.push(name);
                }
            }
        }
    }
    log(&format!(
        "share activation: quickLinkId={:?} contacts={:?} formats={:?} title={:?} package={:?}",
        sanitize(&ql),
        contacts.iter().map(|c| sanitize(c)).collect::<Vec<_>>(),
        formats,
        title,
        package_full_name()
    ));
    let device = quicklink_id_to_device(&ql)
        .or_else(|| contacts.iter().find(|c| explorer_menu::valid_id(c)).cloned());
    match &device {
        Some(id) => log(&format!("share activation names device id {id}")),
        None => log("share activation names no device (plain share to nekodrop)"),
    }
    if let Ok(mut t) = SHARE_TARGET.lock() {
        *t = device;
    }
}

fn sanitize(s: &str) -> String {
    explorer_menu::sanitize_label(s, 80)
}

fn logo() -> Option<RandomAccessStreamReference> {
    let root = windows::ApplicationModel::Package::Current()
        .ok()?
        .InstalledLocation()
        .ok()?
        .Path()
        .ok()?
        .to_string_lossy();
    let file = PathBuf::from(root).join("Assets").join("logo.png");
    if !file.is_file() {
        log(&format!("logo not found at {}", file.display()));
        return None;
    }
    let uri = Uri::CreateUri(&HSTRING::from(format!(
        "file:///{}",
        file.to_string_lossy().replace('\\', "/")
    )))
    .ok()?;
    RandomAccessStreamReference::CreateFromUri(&uri).ok()
}

fn build_quicklink(id: &str, title: &str) -> windows::core::Result<QuickLink> {
    let ql = QuickLink::new()?;
    ql.SetId(&HSTRING::from(id))?;
    ql.SetTitle(&HSTRING::from(title))?;
    if let Some(l) = logo() {
        ql.SetThumbnail(&l)?;
    }
    ql.SupportedFileTypes()?.Append(&HSTRING::from("*"))?;
    let formats = ql.SupportedDataFormats()?;
    for f in [
        StandardDataFormats::StorageItems()?,
        StandardDataFormats::Bitmap()?,
        StandardDataFormats::WebLink()?,
        StandardDataFormats::Text()?,
    ] {
        formats.Append(&f)?;
    }
    Ok(ql)
}

/// Ends a share. Reports a QuickLink for the device that was asked for (so it
/// stays in the list), or a generic probe QuickLink for a plain share, and falls
/// back to a plain completion if Windows refuses.
pub fn complete(op: &ShareOperation, device: Option<&str>) {
    let (id, title) = match device {
        Some(dev) => {
            let label = snapshot()
                .and_then(|(_, es)| es.into_iter().find(|e| e.id == dev).map(|e| e.label))
                .unwrap_or_else(|| "nekodrop device".to_string());
            (format!("{QUICKLINK_PREFIX}{dev}"), label)
        }
        None => (GENERIC_QUICKLINK.to_string(), "nekodrop (QuickLink test)".to_string()),
    };
    let reported = build_quicklink(&id, &title).and_then(|ql| op.ReportCompletedWithQuickLink(&ql));
    match reported {
        Ok(()) => log(&format!("reported QuickLink id={id} title={title:?}")),
        Err(e) => {
            log(&format!("ReportCompleted(QuickLink) failed: {e}; completing plainly"));
            let _ = op.ReportCompleted();
        }
    }
}

fn rank_ok(rank: usize) -> i32 {
    rank as i32 + 1
}

fn step<T>(what: &str, r: windows::core::Result<T>) -> Result<T, String> {
    r.map_err(|e| {
        let msg = format!("{what}: {e}");
        log(&format!("sync failed at {msg}"));
        msg
    })
}

fn find_account(
    store: &windows::ApplicationModel::UserDataAccounts::UserDataAccountStore,
) -> Result<UserDataAccount, String> {
    let accounts = step("FindAccountsAsync", store.FindAccountsAsync().and_then(|o| o.get()))?;
    for a in accounts {
        if a.UserDisplayName().is_ok_and(|n| n.to_string_lossy() == ACCOUNT_NAME) {
            return Ok(a);
        }
    }
    log("creating the people-contract account");
    step(
        "CreateAccountAsync",
        store.CreateAccountAsync(&HSTRING::from(ACCOUNT_NAME)).and_then(|o| o.get()),
    )
}

/// Stores the devices as Windows People contacts with a ranked `Share`
/// annotation. Needs package identity and the `contacts` capability.
pub fn sync_contacts(entries: &[MenuEntry]) -> Result<(), String> {
    log(&format!("sync: {} device(s), package={:?}", entries.len(), package_full_name()));
    let udas = step(
        "UserDataAccountManager.RequestStoreAsync",
        UserDataAccountManager::RequestStoreAsync(UserDataAccountStoreAccessType::AppAccountsReadWrite)
            .and_then(|o| o.get()),
    )?;
    let uda = find_account(&udas)?;
    let names = step("ExplictReadAccessPackageFamilyNames", uda.ExplictReadAccessPackageFamilyNames())?;
    let have = names.into_iter().any(|n| n.to_string_lossy() == SYSTEM_PFN);
    if !have {
        step("Append system family", names_append(&uda))?;
        step("UserDataAccount.SaveAsync", uda.SaveAsync().and_then(|o| o.get()))?;
        log("granted read access to the Windows system family");
    }
    let uda_id = step("UserDataAccount.Id", uda.Id())?;

    let store = step(
        "ContactManager.RequestStoreAsync",
        ContactManager::RequestStoreAsyncWithAccessType(ContactStoreAccessType::AppContactsReadWrite)
            .and_then(|o| o.get()),
    )?;
    let lists = step("FindContactListsAsync", store.FindContactListsAsync().and_then(|o| o.get()))?;
    let mut list = None;
    for l in lists {
        if l.DisplayName().is_ok_and(|n| n.to_string_lossy() == LIST_NAME) {
            list = Some(l);
            break;
        }
    }
    let list = match list {
        Some(l) => l,
        None => {
            log("creating the contact list");
            let l = step(
                "CreateContactListInAccountAsync",
                store
                    .CreateContactListInAccountAsync(&HSTRING::from(LIST_NAME), &uda_id)
                    .and_then(|o| o.get()),
            )?;
            step("SetOtherAppReadAccess", l.SetOtherAppReadAccess(ContactListOtherAppReadAccess::None))?;
            step("ContactList.SaveAsync", l.SaveAsync().and_then(|o| o.get()))?;
            l
        }
    };

    let picture = logo();
    let mut stored = Vec::new();
    for e in entries {
        let existing = list.GetContactFromRemoteIdAsync(&HSTRING::from(e.id.as_str())).and_then(|o| o.get());
        let contact = match existing {
            Ok(c) => c,
            Err(_) => {
                let c = step("Contact.new", Contact::new())?;
                step("SetFirstName", c.SetFirstName(&HSTRING::from(e.label.as_str())))?;
                step("SetRemoteId", c.SetRemoteId(&HSTRING::from(e.id.as_str())))?;
                if let Some(p) = &picture {
                    step("SetSourceDisplayPicture", c.SetSourceDisplayPicture(p))?;
                }
                step("SaveContactAsync", list.SaveContactAsync(&c).and_then(|o| o.get()))?;
                step(
                    "GetContactFromRemoteIdAsync",
                    list.GetContactFromRemoteIdAsync(&HSTRING::from(e.id.as_str())).and_then(|o| o.get()),
                )?
            }
        };
        stored.push((e, contact));
    }

    let ann_store = step(
        "ContactManager.RequestAnnotationStoreAsync",
        ContactManager::RequestAnnotationStoreAsync(ContactAnnotationStoreAccessType::AppAnnotationsReadWrite)
            .and_then(|o| o.get()),
    )?;
    let old = step(
        "FindAnnotationListsAsync",
        ann_store.FindAnnotationListsAsync().and_then(|o| o.get()),
    )?;
    for l in old {
        let _ = l.DeleteAsync().and_then(|a| a.get());
    }
    let ann_list = step(
        "CreateAnnotationListInAccountAsync",
        ann_store.CreateAnnotationListInAccountAsync(&uda_id).and_then(|o| o.get()),
    )?;
    let mut saved = 0;
    for (rank, (e, contact)) in stored.iter().enumerate() {
        let a = step("ContactAnnotation.new", ContactAnnotation::new())?;
        step("SetContactId", a.SetContactId(&contact.Id().unwrap_or_default()))?;
        step("SetRemoteId", a.SetRemoteId(&HSTRING::from(e.id.as_str())))?;
        step("SetSupportedOperations", a.SetSupportedOperations(ContactAnnotationOperations::Share))?;
        let props = step("ProviderProperties", a.ProviderProperties())?;
        let value = step("PropertyValue", PropertyValue::CreateInt32(rank_ok(rank)))?;
        step("Insert Rank", props.Insert(&HSTRING::from("Rank"), &value).map(|_| ()))?;
        match ann_list.TrySaveAnnotationAsync(&a).and_then(|o| o.get()) {
            Ok(true) => saved += 1,
            Ok(false) => log(&format!("annotation for {} was not saved", e.id)),
            Err(err) => log(&format!("TrySaveAnnotationAsync {}: {err}", e.id)),
        }
    }
    log(&format!("sync done: {} contact(s), {saved} share annotation(s)", stored.len()));
    Ok(())
}

fn names_append(uda: &UserDataAccount) -> windows::core::Result<()> {
    uda.ExplictReadAccessPackageFamilyNames()?.Append(&HSTRING::from(SYSTEM_PFN))
}

/// Entry point of `nekodrop.exe --share-probe-sync` (runs with package identity).
pub fn run_sync_command() -> i32 {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    log("--share-probe-sync started");
    let Some((_, entries)) = snapshot() else {
        log("sync: no fresh device snapshot, nothing to do");
        return 0;
    };
    match sync_contacts(&entries) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

/// Client side: asks Windows to start `nekodrop.exe --share-probe-sync` inside
/// the `nekodrop.shell` package, when the device list changed or is old.
pub fn request_sync(entries: &[MenuEntry]) {
    if entries.is_empty() {
        return;
    }
    // Only the installed client (it owns the snapshot file), like the flyout publisher.
    let installed = std::env::current_exe().is_ok_and(|exe| {
        exe.with_file_name("nekodrop-engine.exe").is_file()
            || exe.with_file_name("nekodrop-service-rs.exe").is_file()
    });
    if !installed {
        return;
    }
    let sig = entries.iter().map(|e| e.id.as_str()).collect::<Vec<_>>().join(",");
    {
        let Ok(mut st) = SYNC_STATE.lock() else {
            return;
        };
        if st.as_ref().is_some_and(|(s, t)| *s == sig && t.elapsed() < RESYNC) {
            return;
        }
        if SYNC_BUSY.swap(true, Ordering::SeqCst) {
            return;
        }
        *st = Some((sig, Instant::now()));
    }
    std::thread::spawn(|| {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        // Give the snapshot publisher a moment to write the new list first.
        std::thread::sleep(Duration::from_millis(2500));
        match activate_sync() {
            Ok(pid) => log(&format!("client started the sync helper, pid {pid}")),
            Err(e) => log(&format!("client could not start the sync helper: {e}")),
        }
        SYNC_BUSY.store(false, Ordering::SeqCst);
    });
}

fn activate_sync() -> Result<u32, String> {
    let pkgs = crate::shell_reg::list_registered_menu_packages()?;
    let pkg = pkgs.first().ok_or("package nekodrop.shell is not registered")?;
    let publisher = pkg.full_name.rsplit("__").next().unwrap_or_default();
    if publisher.is_empty() {
        return Err(format!("odd package full name {}", pkg.full_name));
    }
    let aumid = format!("{}_{}!nekodrop", crate::shell_reg::MENU_PACKAGE, publisher);
    unsafe {
        let mgr: IApplicationActivationManager =
            CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)
                .map_err(|e| format!("ApplicationActivationManager: {e}"))?;
        mgr.ActivateApplication(&HSTRING::from(aumid), &HSTRING::from(SYNC_ARG), AO_NONE)
            .map_err(|e| format!("ActivateApplication: {e}"))
    }
}

// SPDX-License-Identifier: GPL-2.0-only
// nekodrop's entry in the Windows 11 Explorer context menu ("用 nekodrop 发送"
// on the first level, not under "Show more options"). Windows 11 only shows
// verbs from packaged apps there, so this IExplorerCommand is declared by a
// sparse package (installer\sparse\AppxManifest.xml) whose external location
// is the install folder. Invoking it starts nekodrop.exe --send with the
// selected paths; the client takes it from there.
//
// When the running client has published the devices it can send to (see
// "Device flyout" below), the entry becomes a flyout: "Choose device..." opens
// the client as before, a device sends right away.
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shlobj.h>
#include <shobjidl.h>
#include <shlwapi.h>
#include <mutex>
#include <string>
#include <utility>
#include <vector>
#include <new>

// {79AAAA41-782F-4AF2-B937-4A587C77FABE}, also in AppxManifest.xml.
static const CLSID CLSID_NekoSend = {0x79aaaa41, 0x782f, 0x4af2, {0xb9, 0x37, 0x4a, 0x58, 0x7c, 0x77, 0xfa, 0xbe}};

static HMODULE g_module;
static LONG g_objects;

static std::wstring folder()
{
    wchar_t path[MAX_PATH * 2];
    DWORD n = GetModuleFileNameW(g_module, path, ARRAYSIZE(path));
    std::wstring s(path, n);
    return s.substr(0, s.find_last_of(L'\\'));
}

static std::wstring exe() { return folder() + L"\\nekodrop.exe"; }

// The running client writes the same localized label used by the classic
// verb. Before first launch (or during an update), retain a Windows fallback.
static HRESULT menu_title(LPWSTR *name)
{
    wchar_t label[96] = {};
    DWORD labelSize = sizeof label;
    if (RegGetValueW(HKEY_CURRENT_USER, L"Software\\nekodrop", L"SendMenuTitle",
                     RRF_RT_REG_SZ, nullptr, label, &labelSize) == ERROR_SUCCESS && label[0])
        return SHStrDupW(label, name);
    wchar_t v[8] = {};
    DWORD size = sizeof v;
    if (RegGetValueW(HKEY_CURRENT_USER, L"Software\\nekodrop", L"Language", RRF_RT_REG_SZ, nullptr, v, &size) == ERROR_SUCCESS)
    {
        if (lstrcmpW(v, L"zh") == 0) return SHStrDupW(L"用 nekodrop 发送", name);
        if (lstrcmpW(v, L"en") == 0) return SHStrDupW(L"Send with nekodrop", name);
    }
    LANGID lang = GetUserDefaultUILanguage();
    switch (PRIMARYLANGID(lang))
    {
        case LANG_CHINESE: return SHStrDupW(SUBLANGID(lang) == SUBLANG_CHINESE_SIMPLIFIED ||
            SUBLANGID(lang) == SUBLANG_CHINESE_SINGAPORE ? L"用 nekodrop 发送" : L"使用 nekodrop 傳送", name);
        case LANG_FRENCH: return SHStrDupW(L"Envoyer avec nekodrop", name);
        case LANG_SPANISH: return SHStrDupW(L"Enviar con nekodrop", name);
        case LANG_KOREAN: return SHStrDupW(L"nekodrop으로 보내기", name);
        case LANG_JAPANESE: return SHStrDupW(L"nekodropで送信", name);
        default: return SHStrDupW(L"Send with nekodrop", name);
    }
}

static void quote(std::wstring &cmd, const std::wstring &arg)
{
    // CommandLineToArgvW rules: backslashes before a quote are doubled.
    cmd += L" \"";
    size_t slashes = 0;
    for (wchar_t c : arg) {
        if (c == L'\\') { slashes++; continue; }
        if (c == L'"') cmd.append(slashes * 2 + 1, L'\\');
        else cmd.append(slashes, L'\\');
        slashes = 0;
        cmd += c;
    }
    cmd.append(slashes * 2, L'\\');
    cmd += L'"';
}

// CreateProcessW enforces a 32,767 UTF-16 code-unit ceiling on lpCommandLine.
// Split large multi-file selections below that ceiling so right-click sending
// hundreds of files does not fail with ERROR_FILENAME_EXCED_RANGE.
static constexpr size_t kMaxBatchCommandChars = 30000;

// A non-empty `target` is a device id from the flyout: every batch then starts
// the client with "--send-to <id> --send". The client resolves the id itself.
static std::vector<std::wstring> build_command_batches(
    const std::wstring &app,
    const std::vector<std::wstring> &paths,
    const std::wstring &target = std::wstring(),
    size_t max_chars = kMaxBatchCommandChars)
{
    std::vector<std::wstring> batches;
    if (paths.empty()) return batches;

    std::wstring prefix;
    quote(prefix, app);
    if (!target.empty()) {
        prefix += L" --send-to";
        quote(prefix, target);
    }
    prefix += L" --send";

    std::wstring current = prefix;
    size_t in_batch = 0;
    for (const auto &path : paths) {
        std::wstring arg;
        quote(arg, path);
        if (in_batch > 0 && current.size() + arg.size() > max_chars) {
            batches.push_back(std::move(current));
            current = prefix;
            in_batch = 0;
        }
        current += arg;
        in_batch++;
    }
    if (in_batch > 0) batches.push_back(std::move(current));
    return batches;
}

// ---- Device flyout --------------------------------------------------------
// The client writes %LOCALAPPDATA%\nekodrop\explorer-menu.txt (format and writer:
// rust/crates/nekodrop-core/src/explorer_menu.rs). Explorer builds menus on its
// UI thread, so this is the only thing read here: a small local file, no pipe
// and no client call. Device names come from the network, so the file is only
// a hint. It is ignored when older than two minutes, and every label is cleaned
// again below. A device is named by an opaque id that is passed to the client
// as one quoted argument; the client looks it up in its own live device list.
struct MenuItem {
    std::wstring id;
    std::wstring label;
};

struct Menu {
    std::wstring choose;
    std::vector<MenuItem> items;
};

static constexpr size_t kMenuMaxEntries = 10;
static constexpr size_t kMenuMaxLabel = 80;
static constexpr size_t kMenuMaxBytes = 16 * 1024;
static constexpr ULONGLONG kMenuMaxAge = 120;
static constexpr ULONGLONG kMenuMaxFuture = 60;

static bool is_invisible(wchar_t c)
{
    return c == 0x00AD || c == 0x061C || c == 0x180E ||
           (c >= 0x200B && c <= 0x200F) || (c >= 0x2028 && c <= 0x202E) ||
           (c >= 0x2060 && c <= 0x206F) || c == 0xFEFF || (c >= 0xFFF9 && c <= 0xFFFB);
}

static bool is_blank(wchar_t c)
{
    return c <= 0x20 || (c >= 0x7F && c <= 0xA0) || c == 0x1680 ||
           (c >= 0x2000 && c <= 0x200A) || c == 0x202F || c == 0x205F || c == 0x3000;
}

// Drops control, bidi and other invisible characters, collapses blanks, turns
// "&" (a menu accelerator) into a fullwidth ampersand and caps the length.
static std::wstring clean_label(const std::wstring &raw, size_t max_len = kMenuMaxLabel)
{
    std::wstring out;
    bool blank = false;
    for (size_t i = 0; i < raw.size(); i++) {
        wchar_t c = raw[i];
        // U+E0000..U+E007F (tag characters) are the surrogate pairs DB40 DC00..DC7F.
        if (c == 0xDB40 && i + 1 < raw.size() && raw[i + 1] >= 0xDC00 && raw[i + 1] <= 0xDC7F) {
            i++;
            continue;
        }
        if (is_invisible(c)) continue;
        if (is_blank(c)) {
            blank = !out.empty();
            continue;
        }
        if (blank) {
            out += L' ';
            blank = false;
        }
        out += (c == L'&') ? static_cast<wchar_t>(0xFF06) : c;
    }
    if (out.size() > max_len) {
        out.resize(max_len - 1);
        // Do not leave half of a surrogate pair behind.
        if (!out.empty() && out.back() >= 0xD800 && out.back() <= 0xDBFF) out.pop_back();
        while (!out.empty() && out.back() == L' ') out.pop_back();
        out += static_cast<wchar_t>(0x2026);
    }
    return out;
}

static bool valid_id(const std::wstring &id)
{
    if (id.size() != 16) return false;
    for (wchar_t c : id)
        if (!((c >= L'0' && c <= L'9') || (c >= L'a' && c <= L'f'))) return false;
    return true;
}

static bool utf8_to_wide(const std::string &raw, std::wstring &out)
{
    out.clear();
    if (raw.empty()) return false;
    int len = static_cast<int>(raw.size());
    int n = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, raw.data(), len, nullptr, 0);
    if (n <= 0) return false;
    out.resize(static_cast<size_t>(n));
    return MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, raw.data(), len, &out[0], n) == n;
}

// "nekodrop-menu 1", unix seconds, label of "Choose device...", then one
// "<16 hex digits>\t<label>" line per device. False for anything malformed, too
// old or without a device: the entry then stays a plain command.
static bool parse_menu(const std::string &raw, ULONGLONG now, Menu &menu)
{
    menu = Menu();
    if (raw.size() > kMenuMaxBytes) return false;
    std::wstring text;
    if (!utf8_to_wide(raw, text)) return false;

    size_t pos = 0;
    auto next_line = [&](std::wstring &line) {
        if (pos >= text.size()) return false;
        size_t end = text.find(L'\n', pos);
        if (end == std::wstring::npos) end = text.size();
        line = text.substr(pos, end - pos);
        pos = end + 1;
        if (!line.empty() && line.back() == L'\r') line.pop_back();
        return true;
    };

    std::wstring line;
    if (!next_line(line) || line != L"nekodrop-menu 1") return false;
    if (!next_line(line) || line.empty() || line.size() > 12) return false;
    ULONGLONG stamp = 0;
    for (wchar_t c : line) {
        if (c < L'0' || c > L'9') return false;
        stamp = stamp * 10 + static_cast<ULONGLONG>(c - L'0');
    }
    if (stamp > now + kMenuMaxFuture) return false;
    if (now > stamp && now - stamp > kMenuMaxAge) return false;

    if (!next_line(line)) return false;
    menu.choose = clean_label(line);
    if (menu.choose.empty()) menu.choose = L"Choose device...";

    while (menu.items.size() < kMenuMaxEntries && next_line(line)) {
        size_t tab = line.find(L'\t');
        if (tab == std::wstring::npos) continue;
        MenuItem item;
        item.id = line.substr(0, tab);
        item.label = clean_label(line.substr(tab + 1));
        if (valid_id(item.id) && !item.label.empty()) menu.items.push_back(std::move(item));
    }
    return !menu.items.empty();
}

static ULONGLONG unix_now()
{
    FILETIME ft;
    GetSystemTimeAsFileTime(&ft);
    ULARGE_INTEGER u;
    u.LowPart = ft.dwLowDateTime;
    u.HighPart = ft.dwHighDateTime;
    const ULONGLONG epoch = 116444736000000000ULL;
    return u.QuadPart > epoch ? (u.QuadPart - epoch) / 10000000ULL : 0;
}

static bool read_menu_file(std::string &raw)
{
    wchar_t base[MAX_PATH] = {};
    DWORD n = GetEnvironmentVariableW(L"LOCALAPPDATA", base, ARRAYSIZE(base));
    if (n == 0 || n >= ARRAYSIZE(base)) return false;
    std::wstring path = std::wstring(base) + L"\\nekodrop\\explorer-menu.txt";
    // The client replaces the file by renaming; allow that while it is open here.
    HANDLE file = CreateFileW(path.c_str(), GENERIC_READ,
                              FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                              nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (file == INVALID_HANDLE_VALUE) return false;
    bool ok = false;
    if (GetFileType(file) == FILE_TYPE_DISK) {
        // One byte more than allowed, so an oversized file is noticed. Not static:
        // Explorer may build menus on several threads.
        std::string buf(kMenuMaxBytes + 1, '\0');
        DWORD got = 0;
        if (ReadFile(file, &buf[0], static_cast<DWORD>(buf.size()), &got, nullptr) && got <= kMenuMaxBytes) {
            raw.assign(buf, 0, got);
            ok = true;
        }
    }
    CloseHandle(file);
    return ok;
}

static bool load_menu(Menu &menu)
{
    try {
        std::string raw;
        return read_menu_file(raw) && parse_menu(raw, unix_now(), menu);
    } catch (...) {
        return false;
    }
}

// Starts the client for the selected items. An empty `target` opens its send
// window as before; a device id sends to that device right away.
static HRESULT launch(IShellItemArray *items, const std::wstring &target)
{
    if (!items) return E_INVALIDARG;
    DWORD count = 0;
    if (FAILED(items->GetCount(&count))) return E_FAIL;

    std::vector<std::wstring> paths;
    paths.reserve(count);
    for (DWORD i = 0; i < count; i++) {
        IShellItem *item = nullptr;
        if (FAILED(items->GetItemAt(i, &item))) continue;
        LPWSTR path = nullptr;
        if (SUCCEEDED(item->GetDisplayName(SIGDN_FILESYSPATH, &path)) && path) {
            paths.emplace_back(path);
            CoTaskMemFree(path);
        }
        item->Release();
    }
    if (paths.empty()) return S_OK;

    std::wstring app = exe();
    auto batches = build_command_batches(app, paths, target);
    for (size_t i = 0; i < batches.size(); i++) {
        STARTUPINFOW si = {sizeof si};
        PROCESS_INFORMATION pi = {};
        if (!CreateProcessW(app.c_str(), &batches[i][0], nullptr, nullptr, FALSE, 0, nullptr, nullptr, &si, &pi))
            return HRESULT_FROM_WIN32(GetLastError());
        // The client brings its own window forward; let it.
        if (i == 0) AllowSetForegroundWindow(pi.dwProcessId);
        // Serialize multi-batch forwarding so subsequent chunks preserve order
        // without delaying past the client's short auto-dispatch window.
        if (i + 1 < batches.size()) WaitForSingleObject(pi.hProcess, 150);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    }
    return S_OK;
}

static void file_system_only(IShellItemArray *items, EXPCMDSTATE *state)
{
    // Only things on disk can be sent (not Control Panel items and the like).
    *state = ECS_ENABLED;
    if (items) {
        SFGAOF attrs = 0;
        if (SUCCEEDED(items->GetAttributes(SIATTRIBFLAGS_AND, SFGAO_FILESYSTEM, &attrs)) &&
            !(attrs & SFGAO_FILESYSTEM))
            *state = ECS_HIDDEN;
    }
}

// One child of the flyout: "Choose device..." (empty id) or a device.
class ChildCommand final : public IExplorerCommand {
    LONG _refs = 1;
    std::wstring _id;
    std::wstring _label;
public:
    ChildCommand(std::wstring id, std::wstring label) : _id(std::move(id)), _label(std::move(label))
    {
        InterlockedIncrement(&g_objects);
    }
    ~ChildCommand() { InterlockedDecrement(&g_objects); }

    IFACEMETHODIMP QueryInterface(REFIID riid, void **ppv) override
    {
        if (!ppv) return E_POINTER;
        if (riid == IID_IUnknown || riid == IID_IExplorerCommand) {
            *ppv = static_cast<IExplorerCommand *>(this);
            AddRef();
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    IFACEMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&_refs); }
    IFACEMETHODIMP_(ULONG) Release() override
    {
        LONG r = InterlockedDecrement(&_refs);
        if (!r) delete this;
        return r;
    }

    IFACEMETHODIMP GetTitle(IShellItemArray *, LPWSTR *name) override
    {
        return SHStrDupW(_label.c_str(), name);
    }
    IFACEMETHODIMP GetIcon(IShellItemArray *, LPWSTR *icon) override
    {
        *icon = nullptr;
        return E_NOTIMPL;
    }
    IFACEMETHODIMP GetToolTip(IShellItemArray *, LPWSTR *tip) override
    {
        *tip = nullptr;
        return E_NOTIMPL;
    }
    IFACEMETHODIMP GetCanonicalName(GUID *guid) override
    {
        *guid = GUID();
        return E_NOTIMPL;
    }
    IFACEMETHODIMP GetState(IShellItemArray *items, BOOL, EXPCMDSTATE *state) override
    {
        file_system_only(items, state);
        return S_OK;
    }
    IFACEMETHODIMP Invoke(IShellItemArray *items, IBindCtx *) override
    {
        return launch(items, _id);
    }
    IFACEMETHODIMP GetFlags(EXPCMDFLAGS *flags) override
    {
        *flags = ECF_DEFAULT;
        return S_OK;
    }
    IFACEMETHODIMP EnumSubCommands(IEnumExplorerCommand **e) override
    {
        *e = nullptr;
        return E_NOTIMPL;
    }
};

class ChildEnum final : public IEnumExplorerCommand {
    LONG _refs = 1;
    std::vector<IExplorerCommand *> _items; // each holds one reference
    size_t _pos = 0;
public:
    // Takes over the references in `items`.
    explicit ChildEnum(std::vector<IExplorerCommand *> items) : _items(std::move(items))
    {
        InterlockedIncrement(&g_objects);
    }
    ~ChildEnum()
    {
        for (IExplorerCommand *c : _items) c->Release();
        InterlockedDecrement(&g_objects);
    }

    IFACEMETHODIMP QueryInterface(REFIID riid, void **ppv) override
    {
        if (!ppv) return E_POINTER;
        if (riid == IID_IUnknown || riid == __uuidof(IEnumExplorerCommand)) {
            *ppv = static_cast<IEnumExplorerCommand *>(this);
            AddRef();
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    IFACEMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&_refs); }
    IFACEMETHODIMP_(ULONG) Release() override
    {
        LONG r = InterlockedDecrement(&_refs);
        if (!r) delete this;
        return r;
    }

    IFACEMETHODIMP Next(ULONG count, IExplorerCommand **out, ULONG *fetched) override
    {
        if (fetched) *fetched = 0;
        if (count && !out) return E_POINTER;
        ULONG n = 0;
        while (n < count && _pos < _items.size()) {
            out[n] = _items[_pos++];
            out[n]->AddRef();
            n++;
        }
        if (fetched) *fetched = n;
        return n == count ? S_OK : S_FALSE;
    }
    IFACEMETHODIMP Skip(ULONG count) override
    {
        size_t left = _items.size() - _pos;
        if (count > left) {
            _pos = _items.size();
            return S_FALSE;
        }
        _pos += count;
        return S_OK;
    }
    IFACEMETHODIMP Reset() override
    {
        _pos = 0;
        return S_OK;
    }
    IFACEMETHODIMP Clone(IEnumExplorerCommand **out) override
    {
        if (!out) return E_POINTER;
        *out = nullptr;
        std::vector<IExplorerCommand *> copy;
        try {
            copy = _items;
        } catch (...) {
            return E_OUTOFMEMORY;
        }
        auto *clone = new (std::nothrow) ChildEnum(std::move(copy));
        if (!clone) return E_OUTOFMEMORY;
        // The clone's list now owns its own references.
        for (IExplorerCommand *c : clone->_items) c->AddRef();
        clone->_pos = _pos;
        *out = clone;
        return S_OK;
    }
};

class SendCommand final : public IExplorerCommand {
    LONG _refs = 1;
    // Read once per object: GetFlags and EnumSubCommands must agree.
    std::once_flag _loaded;
    bool _hasMenu = false;
    Menu _menu;
    const Menu *menu()
    {
        std::call_once(_loaded, [this] { _hasMenu = load_menu(_menu); });
        return _hasMenu ? &_menu : nullptr;
    }
public:
    SendCommand() { InterlockedIncrement(&g_objects); }
    ~SendCommand() { InterlockedDecrement(&g_objects); }

    IFACEMETHODIMP QueryInterface(REFIID riid, void **ppv) override
    {
        if (!ppv) return E_POINTER;
        if (riid == IID_IUnknown || riid == IID_IExplorerCommand) {
            *ppv = static_cast<IExplorerCommand *>(this);
            AddRef();
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    IFACEMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&_refs); }
    IFACEMETHODIMP_(ULONG) Release() override
    {
        LONG r = InterlockedDecrement(&_refs);
        if (!r) delete this;
        return r;
    }

    IFACEMETHODIMP GetTitle(IShellItemArray *, LPWSTR *name) override
    {
        return menu_title(name);
    }
    IFACEMETHODIMP GetIcon(IShellItemArray *, LPWSTR *icon) override
    {
        return SHStrDupW((exe() + L",0").c_str(), icon);
    }
    IFACEMETHODIMP GetToolTip(IShellItemArray *, LPWSTR *tip) override
    {
        *tip = nullptr;
        return E_NOTIMPL;
    }
    IFACEMETHODIMP GetCanonicalName(GUID *guid) override
    {
        *guid = CLSID_NekoSend;
        return S_OK;
    }
    IFACEMETHODIMP GetState(IShellItemArray *items, BOOL, EXPCMDSTATE *state) override
    {
        file_system_only(items, state);
        return S_OK;
    }
    IFACEMETHODIMP Invoke(IShellItemArray *items, IBindCtx *) override
    {
        return launch(items, std::wstring());
    }
    IFACEMETHODIMP GetFlags(EXPCMDFLAGS *flags) override
    {
        // Without a usable device list this stays the plain command it always was.
        *flags = menu() ? ECF_HASSUBCOMMANDS : ECF_DEFAULT;
        return S_OK;
    }
    IFACEMETHODIMP EnumSubCommands(IEnumExplorerCommand **e) override
    {
        *e = nullptr;
        const Menu *m = menu();
        if (!m) return E_NOTIMPL;
        std::vector<IExplorerCommand *> kids;
        try {
            kids.reserve(m->items.size() + 1);
            auto add = [&kids](const std::wstring &id, const std::wstring &label) {
                auto *c = new (std::nothrow) ChildCommand(id, label);
                if (!c) return false;
                try {
                    kids.push_back(c);
                } catch (...) {
                    c->Release();
                    return false;
                }
                return true;
            };
            bool ok = add(std::wstring(), m->choose);
            for (size_t i = 0; ok && i < m->items.size(); i++) ok = add(m->items[i].id, m->items[i].label);
            // The list takes over the references in `kids`.
            ChildEnum *list = ok ? new (std::nothrow) ChildEnum(kids) : nullptr;
            if (!list) {
                for (IExplorerCommand *c : kids) c->Release();
                return E_OUTOFMEMORY;
            }
            *e = list;
            return S_OK;
        } catch (...) {
            for (IExplorerCommand *c : kids) c->Release();
            return E_OUTOFMEMORY;
        }
    }
};

class Factory final : public IClassFactory {
public:
    IFACEMETHODIMP QueryInterface(REFIID riid, void **ppv) override
    {
        if (!ppv) return E_POINTER;
        if (riid == IID_IUnknown || riid == IID_IClassFactory) {
            *ppv = static_cast<IClassFactory *>(this);
            return S_OK;
        }
        *ppv = nullptr;
        return E_NOINTERFACE;
    }
    IFACEMETHODIMP_(ULONG) AddRef() override { return 2; }
    IFACEMETHODIMP_(ULONG) Release() override { return 1; }
    IFACEMETHODIMP CreateInstance(IUnknown *outer, REFIID riid, void **ppv) override
    {
        if (outer) return CLASS_E_NOAGGREGATION;
        auto *cmd = new (std::nothrow) SendCommand();
        if (!cmd) return E_OUTOFMEMORY;
        HRESULT hr = cmd->QueryInterface(riid, ppv);
        cmd->Release();
        return hr;
    }
    IFACEMETHODIMP LockServer(BOOL lock) override
    {
        if (lock) InterlockedIncrement(&g_objects);
        else InterlockedDecrement(&g_objects);
        return S_OK;
    }
};

static Factory g_factory;

BOOL APIENTRY DllMain(HMODULE module, DWORD reason, LPVOID)
{
    if (reason == DLL_PROCESS_ATTACH) {
        g_module = module;
        DisableThreadLibraryCalls(module);
    }
    return TRUE;
}

STDAPI DllGetClassObject(REFCLSID clsid, REFIID riid, void **ppv)
{
    if (clsid != CLSID_NekoSend) {
        *ppv = nullptr;
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    return g_factory.QueryInterface(riid, ppv);
}

STDAPI DllCanUnloadNow() { return g_objects ? S_FALSE : S_OK; }

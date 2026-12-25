// SPDX-License-Identifier: GPL-2.0-only
// Offline checks for the Explorer menu DLL (shell.cpp), run by
// scripts\test-shellext.ps1 without Explorer: the device flyout reads the
// snapshot file the client writes, cleans every label, and passes a device id
// to the client as one quoted argument.
#include "shell.cpp"

#include <cstdio>

static int g_failures;

static void check(bool ok, const char *what, int line)
{
    if (!ok) {
        std::printf("FAIL line %d: %s\n", line, what);
        g_failures++;
    }
}
#define CHECK(cond) check((cond), #cond, __LINE__)

static const char kId1[] = "0123456789abcdef";
static const char kId2[] = "fedcba9876543210";

static std::string snapshot(ULONGLONG stamp, const std::string &body)
{
    return "nekodrop-menu 1\n" + std::to_string(stamp) + "\nChoose device...\n" + body;
}

static std::string make_id(unsigned n)
{
    static const char digits[] = "0123456789abcdef";
    std::string id(16, '0');
    for (int i = 15; i >= 0 && n; i--, n >>= 4) id[static_cast<size_t>(i)] = digits[n & 15];
    return id;
}

static void test_parse()
{
    Menu m;
    const std::string good = snapshot(1000, std::string(kId1) + "\tiPhone \xC2\xB7 AirDrop\n" +
                                                kId2 + "\tPixel \xC2\xB7 LocalSend\n");
    CHECK(parse_menu(good, 1000, m));
    CHECK(m.items.size() == 2 && m.choose == L"Choose device...");
    CHECK(m.items.size() == 2 && m.items[0].id == L"0123456789abcdef");
    CHECK(m.items.size() == 2 && m.items[0].label == L"iPhone \u00B7 AirDrop");
    CHECK(m.items.size() == 2 && m.items[1].label == L"Pixel \u00B7 LocalSend");

    // Age: up to two minutes old, and a clock a little behind is tolerated.
    CHECK(parse_menu(good, 1120, m));
    CHECK(!parse_menu(good, 1121, m) && m.items.empty());
    CHECK(parse_menu(good, 940, m));
    CHECK(!parse_menu(good, 939, m));

    // Malformed or empty snapshots leave the entry a plain command.
    const std::string id1 = kId1;
    CHECK(!parse_menu("", 1000, m));
    CHECK(!parse_menu("nekodrop-menu 2\n1000\nPick\n" + id1 + "\tPhone\n", 1000, m));
    CHECK(!parse_menu("nekodrop-menu 1\nsoon\nPick\n" + id1 + "\tPhone\n", 1000, m));
    CHECK(!parse_menu("nekodrop-menu 1\n1000\n", 1000, m));
    CHECK(!parse_menu(snapshot(1000, ""), 1000, m));
    CHECK(!parse_menu(snapshot(1000, "0123456789ABCDEF\tPhone\n"), 1000, m));
    CHECK(!parse_menu(snapshot(1000, "0123456789abcde\tPhone\n"), 1000, m));
    CHECK(!parse_menu(snapshot(1000, "0123456789abcdeg\tPhone\n"), 1000, m));
    CHECK(!parse_menu(snapshot(1000, id1 + "\t\n"), 1000, m));
    CHECK(!parse_menu(snapshot(1000, id1 + " no tab\n"), 1000, m));
    CHECK(!parse_menu(snapshot(1000, id1 + "\tbad \xFF utf-8\n"), 1000, m));
    CHECK(!parse_menu(snapshot(1000, std::string(20000, 'x')), 1000, m));
    CHECK(parse_menu("nekodrop-menu 1\r\n1000\r\nPick\r\n" + id1 + "\tPhone\r\n", 1000, m));
    CHECK(m.items.size() == 1 && m.choose == L"Pick" && m.items[0].label == L"Phone");

    // Labels come from the network: bidi and control characters go, "&" cannot
    // become an accelerator, and nothing in a label can name another target.
    CHECK(parse_menu(snapshot(1000, id1 + "\tA&B\xE2\x80\xAE end\x01\n"), 1000, m));
    CHECK(m.items.size() == 1 && m.items[0].label == L"A\uFF06B end");
    CHECK(parse_menu("nekodrop-menu 1\n1000\n\xE2\x80\xAE\n" + id1 + "\tPhone\n", 1000, m));
    CHECK(m.choose == L"Choose device...");
    CHECK(parse_menu(snapshot(1000, id1 + "\t--send C:\\x\n"), 1000, m));
    CHECK(m.items.size() == 1 && m.items[0].id == L"0123456789abcdef");
    CHECK(parse_menu(snapshot(1000, id1 + "\t" + std::string(200, 'x') + "\n"), 1000, m));
    CHECK(m.items.size() == 1 && m.items[0].label.size() == kMenuMaxLabel &&
          m.items[0].label.back() == 0x2026);

    // At most ten devices.
    std::string many;
    for (unsigned i = 0; i < 25; i++) many += make_id(i) + "\tdev" + std::to_string(i) + "\n";
    CHECK(parse_menu(snapshot(1000, many), 1000, m) && m.items.size() == kMenuMaxEntries);
}

static void test_batches()
{
    const std::wstring app = L"C:\\Program Files\\nekodrop\\nekodrop.exe";
    const std::vector<std::wstring> one = {L"C:\\Users\\me\\a b.txt"};
    const std::wstring appQuoted = L" \"C:\\Program Files\\nekodrop\\nekodrop.exe\"";

    auto plain = build_command_batches(app, one);
    CHECK(plain.size() == 1 && plain[0] == appQuoted + L" --send \"C:\\Users\\me\\a b.txt\"");

    auto device = build_command_batches(app, one, L"0123456789abcdef");
    CHECK(device.size() == 1 &&
          device[0] == appQuoted + L" --send-to \"0123456789abcdef\" --send \"C:\\Users\\me\\a b.txt\"");

    // Quotes and trailing backslashes in paths stay inside their argument.
    auto odd = build_command_batches(app, {L"C:\\dir\\", L"a\"b"}, L"0123456789abcdef");
    CHECK(odd.size() == 1 && odd[0].find(L" \"C:\\dir\\\\\" \"a\\\"b\"") != std::wstring::npos);

    CHECK(build_command_batches(app, {}, L"0123456789abcdef").empty());

    // Large selections still split into several launches, each with the target.
    std::vector<std::wstring> paths;
    for (int i = 0; i < 6; i++) paths.push_back(L"C:\\some\\folder\\file-number-" + std::to_wstring(i) + L".txt");
    const std::wstring prefix = appQuoted + L" --send-to \"0123456789abcdef\" --send";
    auto split = build_command_batches(app, paths, L"0123456789abcdef", 160);
    CHECK(split.size() > 1);
    for (const auto &batch : split) CHECK(batch.compare(0, prefix.size(), prefix) == 0);
}

static std::wstring g_file;

static void put_file(const std::string &data)
{
    HANDLE h = CreateFileW(g_file.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
    check(h != INVALID_HANDLE_VALUE, "write the snapshot", __LINE__);
    if (h == INVALID_HANDLE_VALUE) return;
    DWORD wrote = 0;
    WriteFile(h, data.data(), static_cast<DWORD>(data.size()), &wrote, nullptr);
    CloseHandle(h);
}

static IExplorerCommand *make_command()
{
    IClassFactory *factory = nullptr;
    if (FAILED(DllGetClassObject(CLSID_NekoSend, IID_IClassFactory, reinterpret_cast<void **>(&factory))))
        return nullptr;
    IExplorerCommand *cmd = nullptr;
    HRESULT hr = factory->CreateInstance(nullptr, IID_IExplorerCommand, reinterpret_cast<void **>(&cmd));
    factory->Release();
    return SUCCEEDED(hr) ? cmd : nullptr;
}

static std::wstring title_of(IExplorerCommand *c)
{
    LPWSTR t = nullptr;
    if (FAILED(c->GetTitle(nullptr, &t)) || !t) return L"<error>";
    std::wstring s = t;
    CoTaskMemFree(t);
    return s;
}

// No usable snapshot: the command is a plain command, exactly as before.
static void expect_plain(const char *why)
{
    IExplorerCommand *cmd = make_command();
    check(cmd != nullptr, why, __LINE__);
    if (!cmd) return;
    EXPCMDFLAGS flags = ECF_HASSUBCOMMANDS;
    check(SUCCEEDED(cmd->GetFlags(&flags)) && flags == ECF_DEFAULT, why, __LINE__);
    IEnumExplorerCommand *list = nullptr;
    check(cmd->EnumSubCommands(&list) == E_NOTIMPL && list == nullptr, why, __LINE__);
    cmd->Release();
}

static void test_flyout()
{
    put_file(snapshot(unix_now(), std::string(kId1) + "\tiPhone \xC2\xB7 AirDrop\n" +
                                      kId2 + "\tA&B \xC2\xB7 LocalSend\n"));
    IExplorerCommand *cmd = make_command();
    CHECK(cmd != nullptr);
    if (!cmd) return;

    EXPCMDFLAGS flags = ECF_DEFAULT;
    CHECK(SUCCEEDED(cmd->GetFlags(&flags)) && (flags & ECF_HASSUBCOMMANDS) != 0);
    CHECK(cmd->Invoke(nullptr, nullptr) == E_INVALIDARG);

    IEnumExplorerCommand *list = nullptr;
    CHECK(cmd->EnumSubCommands(&list) == S_OK && list != nullptr);
    if (list) {
        IUnknown *other = nullptr;
        CHECK(list->QueryInterface(IID_IExplorerCommand, reinterpret_cast<void **>(&other)) == E_NOINTERFACE);
        IEnumExplorerCommand *same = nullptr;
        CHECK(list->QueryInterface(__uuidof(IEnumExplorerCommand), reinterpret_cast<void **>(&same)) == S_OK);
        if (same) same->Release();

        IExplorerCommand *kids[8] = {};
        ULONG got = 0;
        CHECK(list->Next(8, kids, &got) == S_FALSE && got == 3);
        if (got == 3) {
            CHECK(title_of(kids[0]) == L"Choose device...");
            CHECK(title_of(kids[1]) == L"iPhone \u00B7 AirDrop");
            CHECK(title_of(kids[2]) == L"A\uFF06B \u00B7 LocalSend");
            EXPCMDSTATE state = ECS_HIDDEN;
            CHECK(kids[1]->GetState(nullptr, FALSE, &state) == S_OK && state == ECS_ENABLED);
            EXPCMDFLAGS kidFlags = ECF_HASSUBCOMMANDS;
            CHECK(kids[1]->GetFlags(&kidFlags) == S_OK && kidFlags == ECF_DEFAULT);
            IEnumExplorerCommand *none = nullptr;
            CHECK(kids[1]->EnumSubCommands(&none) == E_NOTIMPL && none == nullptr);
            CHECK(kids[1]->Invoke(nullptr, nullptr) == E_INVALIDARG);
        }
        for (ULONG i = 0; i < got; i++) kids[i]->Release();

        // Reset, Skip and Clone behave like any COM enumerator.
        CHECK(list->Reset() == S_OK);
        CHECK(list->Skip(1) == S_OK);
        IEnumExplorerCommand *copy = nullptr;
        CHECK(list->Clone(&copy) == S_OK && copy != nullptr);
        IExplorerCommand *one = nullptr;
        got = 0;
        CHECK(list->Next(1, &one, &got) == S_OK && got == 1 && one != nullptr);
        if (one) {
            CHECK(title_of(one) == L"iPhone \u00B7 AirDrop");
            one->Release();
        }
        if (copy) {
            one = nullptr;
            CHECK(copy->Next(1, &one, nullptr) == S_OK && one != nullptr);
            if (one) {
                CHECK(title_of(one) == L"iPhone \u00B7 AirDrop");
                one->Release();
            }
            copy->Release();
        }
        CHECK(list->Skip(5) == S_FALSE);
        list->Release();
    }

    // The object keeps one view of the file, even when it changes meanwhile.
    DeleteFileW(g_file.c_str());
    EXPCMDFLAGS again = ECF_DEFAULT;
    CHECK(SUCCEEDED(cmd->GetFlags(&again)) && (again & ECF_HASSUBCOMMANDS) != 0);
    cmd->Release();
}

int main()
{
    test_parse();
    test_batches();

    wchar_t tmp[MAX_PATH] = {};
    DWORD n = GetTempPathW(ARRAYSIZE(tmp), tmp);
    check(n > 0 && n < ARRAYSIZE(tmp), "temp folder", __LINE__);
    const std::wstring root = std::wstring(tmp, n) + L"nekodrop-shell-test-" + std::to_wstring(GetCurrentProcessId());
    CreateDirectoryW(root.c_str(), nullptr);
    CreateDirectoryW((root + L"\\nekodrop").c_str(), nullptr);
    SetEnvironmentVariableW(L"LOCALAPPDATA", root.c_str());
    g_file = root + L"\\nekodrop\\explorer-menu.txt";

    DeleteFileW(g_file.c_str());
    expect_plain("no snapshot");
    put_file(snapshot(unix_now() - 500, std::string(kId1) + "\tPhone\n"));
    expect_plain("old snapshot");
    put_file(snapshot(unix_now(), ""));
    expect_plain("no devices");
    put_file("not a snapshot");
    expect_plain("garbage");

    test_flyout();

    DeleteFileW(g_file.c_str());
    RemoveDirectoryW((root + L"\\nekodrop").c_str());
    RemoveDirectoryW(root.c_str());

    // Every command and enumerator that was handed out has been released.
    CHECK(DllCanUnloadNow() == S_OK);

    if (g_failures) {
        std::printf("%d shell check(s) failed\n", g_failures);
        return 1;
    }
    std::printf("shell checks passed\n");
    return 0;
}

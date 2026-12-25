// SPDX-License-Identifier: GPL-2.0-only
using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

namespace NekoDrop.Service;

/// <summary>Windows refused to bind a driver to the card (with its error code).</summary>
public sealed class CardBindException(string message, Exception inner) : Exception(message, inner);

/// <summary>
/// Which driver owns the Wi-Fi card. Taking it binds the register-proxy driver
/// (WinUSB on a USB adapter), which is what devcon's "update" does:
/// UpdateDriverForPlugAndPlayDevices with INSTALLFLAG_FORCE, since the vendor's
/// driver ranks higher; giving it back binds the vendor's own INF the same way,
/// so no package is ever deleted. Which cards, and their proxy and driver names,
/// come from CardCatalog.
/// </summary>
public static class Card
{
    /// <summary>
    /// The device IDs (PCI DEV, USB PID) of the cards the service takes, without
    /// the vendor. Kept for callers of the earlier list; new code uses
    /// CardCatalog, where a device ID is only meaningful with its bus and vendor ID.
    /// </summary>
    public static readonly string[] DeviceIds = CardCatalog.ActiveProfiles.Select(p => p.DeviceId).ToArray();

    /// <param name="Profile">the catalog entry the card matched: vendor, radio, capabilities, proxy names</param>
    /// <param name="Provider">the bound driver's provider (class key ProviderName)</param>
    /// <param name="Problem">Device Manager's problem code (0: none, or the device is not started yet)</param>
    public sealed record Info(string InstanceId, string HardwareId, string Service, string InfPath,
                              AdapterProfile Profile, string Provider = "", uint Problem = 0, Guid? NetworkInterfaceId = null,
                              bool Started = false);

    /// <summary>
    /// The vendor's INF for a card in %windir%\INF, when none was recorded: the
    /// card was already on the proxy when the service first saw it (it had no
    /// driver, and Windows put the proxy on as soon as setup added it to the
    /// driver store), or service.json was lost. Read from the published INFs,
    /// not pnputil, whose XML output Windows 10 lacks. "" when there is none.
    /// </summary>
    public static string FindVendorInfInStore(AdapterProfile profile)
    {
        var dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows), "INF");
        var infs = new List<(string, string, DateTime)>();
        try
        {
            foreach (var f in Directory.EnumerateFiles(dir, "oem*.inf"))
            {
                try
                {
                    if ((File.GetAttributes(f) & FileAttributes.ReparsePoint) != 0) continue;
                    infs.Add((f, File.ReadAllText(f), File.GetLastWriteTimeUtc(f)));
                }
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
            }
        }
        catch (IOException) { }
        catch (UnauthorizedAccessException) { }
        return PickVendorInf(infs, profile);
    }

    /// <summary>
    /// Of these INFs, the newest network (Class=Net) one that names the card's
    /// hardware ID and is not nekodrop's own; "" when none does.
    /// </summary>
    public static string PickVendorInf(IEnumerable<(string Path, string Text, DateTime Written)> infs, AdapterProfile profile)
    {
        var id = new System.Text.RegularExpressions.Regex(
            System.Text.RegularExpressions.Regex.Escape(profile.HardwareId) + "(?![0-9A-Fa-f])",
            System.Text.RegularExpressions.RegexOptions.IgnoreCase);
        var net = new System.Text.RegularExpressions.Regex(@"^\s*Class\s*=\s*""?Net""?\s*(;.*)?$",
            System.Text.RegularExpressions.RegexOptions.IgnoreCase | System.Text.RegularExpressions.RegexOptions.Multiline);
        return infs
            .Where(i => i.Text is { Length: > 0 } t && id.IsMatch(t) && net.IsMatch(t) &&
                        !t.Contains(profile.ProxyInfStem, StringComparison.OrdinalIgnoreCase) &&
                        !t.Contains(profile.ProxyProvider, StringComparison.OrdinalIgnoreCase) &&
                        !t.Contains("nekodrop-wlan", StringComparison.OrdinalIgnoreCase))
            .OrderByDescending(i => i.Written)
            .Select(i => i.Path)
            .FirstOrDefault() ?? "";
    }

    /// <summary>The user's manual choice (Settings, "Wi-Fi card"): a PCI or USB hardware ID and a CardCatalog.ManualModels key.</summary>
    public static (string HardwareId, string Model) Manual { get; set; } = ("", "");

    /// <summary>The bus trees a card can be found in: PCI (register proxy) and USB (WinUSB).</summary>
    static readonly string[] BusEnumerators = [CardCatalog.PciBus, CardCatalog.UsbBus];

    /// <summary>
    /// A composite USB device's interface child ("USB\VID_..&amp;PID_..&amp;MI_00"), not the
    /// device node a driver for the whole adapter binds to.
    /// </summary>
    static bool UsbInterfaceChild(string instanceId) => instanceId.Contains("&MI_", StringComparison.OrdinalIgnoreCase);

    /// <summary>
    /// The card to drive: a card the catalog recognizes by its ID first; when
    /// there is none, the card the user matched to a model by hand.
    /// </summary>
    public static Info? Find(string? instanceId = null)
    {
        Info? manual = null;
        var (manualHw, manualModel) = Manual;
        foreach (var bus in BusEnumerators)
        {
            var set = SetupDiGetClassDevsW(IntPtr.Zero, bus, IntPtr.Zero, DIGCF_PRESENT | DIGCF_ALLCLASSES);
            if (set == new IntPtr(-1)) continue;
            try
            {
                var data = new SP_DEVINFO_DATA { cbSize = (uint)Marshal.SizeOf<SP_DEVINFO_DATA>() };
                for (uint i = 0; SetupDiEnumDeviceInfo(set, i, ref data); i++)
                {
                    var id = InstanceId(set, ref data);
                    if (instanceId is not null && !id.Equals(instanceId, StringComparison.OrdinalIgnoreCase)) continue;
                    // Only skip interface children while enumerating: the parent is
                    // matched and redirected to the Wi-Fi function. With an explicit
                    // instance filter, the request itself may be the MI_02 function
                    // the WinUSB package binds, and Find(instance) must see it start.
                    if (instanceId is null && UsbInterfaceChild(id)) continue;
                    // Only active profiles: cards listed for diagnostics only are never taken.
                    var profile = CardCatalog.MatchActive(id);
                    if (profile is null && manual is null && manualHw.Length > 0 &&
                        id.StartsWith(manualHw, StringComparison.OrdinalIgnoreCase) &&
                        (id.Length == manualHw.Length || id[manualHw.Length] is '&' or '\\'))
                    {
                        if (CardCatalog.ManualProfile(id, manualModel) is { } mp &&
                            !TryFindUsbFunction(set, mp, out manual))
                            manual = Describe(set, ref data, id, mp);
                        continue;
                    }
                    if (profile is null) continue;
                    // A composite USB adapter (RTL8821CU 0BDA:C820): drive and bind its
                    // Wi-Fi function (USB interface MI_02), not the composite parent.
                    if (TryFindUsbFunction(set, profile, out var function)) return function;
                    return Describe(set, ref data, id, profile);
                }
            }
            finally { SetupDiDestroyDeviceInfoList(set); }
        }
        return manual;
    }

    /// <summary>
    /// A Realtek USB adapter power-cycled while taken by WinUSB comes back in
    /// "driver CD" mode (USB\VID_0BDA&amp;PID_1A2B): no vendor driver is left to
    /// switch it to the Wi-Fi function, so Find sees no card. Eject the virtual
    /// CD (usb_modeswitch's StandardEject for 0bda:1a2b) to switch the firmware
    /// back. Targets only the RTK Driver Storage volume, never another CD, and
    /// only runs when no supported card was found. Returns true once a card appears.
    /// </summary>
    public static bool SwitchRealtekCdMode()
    {
        foreach (var drive in DriveInfo.GetDrives())
        {
            if (drive.DriveType != DriveType.CDRom) continue;
            var letter = drive.Name[..2];
            if (!IsRtkDriverStorage(letter)) continue;
            EjectVolume(letter);
            var deadline = DateTime.UtcNow + TimeSpan.FromSeconds(10);
            while (DateTime.UtcNow < deadline)
            {
                if (Find() is not null) return true;
                Thread.Sleep(500);
            }
            return Find() is not null;
        }
        return false;
    }

    static IntPtr OpenVolume(string letter, uint access)
        => CreateFileW(@"\\.\" + letter, access, 0x3, IntPtr.Zero, 3, 0, IntPtr.Zero);

    /// <summary>The CD is the Realtek driver storage (vendor "RTK", product "Driver Storage").</summary>
    static bool IsRtkDriverStorage(string letter)
    {
        var h = OpenVolume(letter, 0x80000000);
        if (h == new IntPtr(-1)) return false;
        try
        {
            var query = new byte[8]; // StorageDeviceProperty, PropertyStandardQuery
            var buf = new byte[1024];
            if (!DeviceIoControl(h, 0x2D1400, query, (uint)query.Length, buf, (uint)buf.Length, out _, IntPtr.Zero))
                return false;
            var vendor = DescriptorString(buf, BitConverter.ToUInt32(buf, 12));
            var product = DescriptorString(buf, BitConverter.ToUInt32(buf, 16));
            return vendor.Contains("RTK", StringComparison.OrdinalIgnoreCase) &&
                   product.Contains("Driver Storage", StringComparison.OrdinalIgnoreCase);
        }
        finally { CloseHandle(h); }
    }

    static string DescriptorString(byte[] buf, uint offset)
    {
        if (offset == 0 || offset >= buf.Length) return "";
        var end = (int)offset;
        while (end < buf.Length && buf[end] != 0) end++;
        return Encoding.ASCII.GetString(buf, (int)offset, end - (int)offset);
    }

    /// <summary>Lock, dismount, then eject: a bare eject stalls while the volume is mounted.</summary>
    static void EjectVolume(string letter)
    {
        var h = OpenVolume(letter, 0xC0000000);
        if (h == new IntPtr(-1)) return;
        try
        {
            DeviceIoControl(h, 0x90018, null, 0, null, 0, out _, IntPtr.Zero); // FSCTL_LOCK_VOLUME
            DeviceIoControl(h, 0x90020, null, 0, null, 0, out _, IntPtr.Zero); // FSCTL_DISMOUNT_VOLUME
            DeviceIoControl(h, 0x2D4808, null, 0, null, 0, out _, IntPtr.Zero); // IOCTL_STORAGE_EJECT_MEDIA
        }
        finally { CloseHandle(h); }
    }

    /// <summary>
    /// The hardware ID Windows binds a driver to: a USB interface function's own ID
    /// ("USB\VID_0BDA&PID_C820&MI_02"), otherwise the profile's ID.
    /// </summary>
    static string BindingHardwareId(string instanceId, AdapterProfile profile)
    {
        if (instanceId.StartsWith("USB\\", StringComparison.OrdinalIgnoreCase))
        {
            var slash = instanceId.IndexOf('\\', 4);
            if (slash > 0) return instanceId.Substring(0, slash).ToUpperInvariant();
        }
        if (profile.Chip == ChipKind.QcaWcn7850 && CardCatalog.Wcn7850VerifiedSubsysId(instanceId) is { } board) return board;
        return profile.HardwareId;
    }

    /// <summary>
    /// For the composite Realtek RTL8821CU (0BDA:C820) the Wi-Fi function is the
    /// USB interface MI_02; returns its Info (instance, binding ID) when present.
    /// Other adapters (and single-function USB cards) return false.
    /// </summary>
    static bool TryFindUsbFunction(IntPtr set, AdapterProfile profile, out Info? info)
    {
        info = null;
        if (profile.Bus != CardCatalog.UsbBus || profile.VendorId != "0BDA" || profile.DeviceId != "C820") return false;
        const string prefix = "USB\\VID_0BDA&PID_C820&MI_02";
        var data = new SP_DEVINFO_DATA { cbSize = (uint)Marshal.SizeOf<SP_DEVINFO_DATA>() };
        for (uint j = 0; SetupDiEnumDeviceInfo(set, j, ref data); j++)
        {
            var cid = InstanceId(set, ref data);
            if (cid.Equals(prefix, StringComparison.OrdinalIgnoreCase) ||
                (cid.Length > prefix.Length && cid.StartsWith(prefix, StringComparison.OrdinalIgnoreCase) && cid[prefix.Length] == '\\'))
            {
                info = Describe(set, ref data, cid, profile);
                return true;
            }
        }
        return false;
    }

    static Info Describe(IntPtr set, ref SP_DEVINFO_DATA data, string id, AdapterProfile profile)
    {
        var service = RegistryProperty(set, ref data, SPDRP_SERVICE);
        var (inf, provider, interfaceId) = DriverInfo(id);
        const uint DN_STARTED = 0x8;
        bool hasStatus = CM_Get_DevNode_Status(out var status, out var problem, data.DevInst, 0) == 0;
        return new Info(id, BindingHardwareId(id, profile), service, inf, profile, provider, problem, interfaceId,
                        hasStatus && (status & DN_STARTED) != 0);
    }

    /// <summary>A PCI or USB device that may be a Wi-Fi card, for the manual choice.</summary>
    /// <param name="HardwareId">"PCI\VEN_xxxx&amp;DEV_yyyy" or "USB\VID_xxxx&amp;PID_yyyy"</param>
    /// <param name="Recognized">the catalog takes it by its ID</param>
    public sealed record Candidate(string HardwareId, string Name, bool Recognized);

    static readonly Guid NetClass = new("4d36e972-e325-11ce-bfc1-08002be10318");

    /// <summary>
    /// Network controllers on PCI and USB (class Net, nekodrop's own class, or no
    /// driver at all) from vendors with a nekodrop backend, for Settings' card list.
    /// </summary>
    public static IReadOnlyList<Candidate> Candidates()
    {
        var list = new List<Candidate>();
        foreach (var bus in BusEnumerators)
        {
            // A bus only offers the vendors that have a manual model for it.
            var vendors = CardCatalog.ManualModels.Where(m => m.Bus == bus).Select(m => m.VendorId).ToHashSet();
            var set = SetupDiGetClassDevsW(IntPtr.Zero, bus, IntPtr.Zero, DIGCF_PRESENT | DIGCF_ALLCLASSES);
            if (set == new IntPtr(-1)) continue;
            try
            {
                var data = new SP_DEVINFO_DATA { cbSize = (uint)Marshal.SizeOf<SP_DEVINFO_DATA>() };
                for (uint i = 0; SetupDiEnumDeviceInfo(set, i, ref data); i++)
                {
                    var id = InstanceId(set, ref data);
                    if (UsbInterfaceChild(id)) continue;
                    if (!CardCatalog.TryParseBusId(id, out var b, out var v, out var d) || !vendors.Contains(v)) continue;
                    var recognized = CardCatalog.MatchActive(id) is not null;
                    var className = RegistryProperty(set, ref data, SPDRP_CLASS);
                    // Network adapters, nekodrop's own class, or a card with no driver yet;
                    // never the vendors' Ethernet chips' audio, USB or bridge functions.
                    if (!recognized && data.ClassGuid != NetClass && data.ClassGuid != Guid.Empty &&
                        !className.Equals("WinAwdlRadio", StringComparison.OrdinalIgnoreCase)) continue;
                    var name = RegistryProperty(set, ref data, SPDRP_FRIENDLYNAME);
                    if (name.Length == 0) name = RegistryProperty(set, ref data, SPDRP_DEVICEDESC);
                    list.Add(new Candidate(CardCatalog.HardwareIdOf(b, v, d), name, recognized));
                }
            }
            finally { SetupDiDestroyDeviceInfoList(set); }
        }
        return list;
    }

    public static bool TakenByProxy(Info card) =>
        string.Equals(card.Service, card.Profile.ProxyService, StringComparison.OrdinalIgnoreCase);

    /// <summary>
    /// Bound to nekodrop's proxy, running or not. The INF name says nothing
    /// (Windows renames it oemNN.inf), so the proxy INF's Provider tells it
    /// apart: a proxy that failed to start was taken for the vendor's driver
    /// and recorded as the one to give the card back to (issue #12).
    /// </summary>
    public static bool BoundToProxy(Info card) =>
        TakenByProxy(card) || string.Equals(card.Provider, card.Profile.ProxyProvider, StringComparison.OrdinalIgnoreCase);

    /// <summary>
    /// Bound to nekodrop's own proxy specifically. WinUSB is a generic service
    /// shared by libwdi/Zadig and other WinUSB devices, so for a USB card the
    /// service name alone does not prove the card is ours: the proxy INF's
    /// Provider must match too, or TakeCard would skip binding our INF over a
    /// foreign WinUSB. PCI keeps the service-name test (unchanged).
    /// </summary>
    public static bool TakenByOurProxy(Info card) =>
        TakenByProxy(card) && (card.Profile.Bus != CardCatalog.UsbBus ||
            string.Equals(card.Provider, card.Profile.ProxyProvider, StringComparison.OrdinalIgnoreCase));
    internal static bool VendorDriverStarted(Info? card, string instanceId, string inf) =>
        card is { Started: true, Problem: 0, Service.Length: > 0, InfPath.Length: > 0 } &&
        card.InstanceId.Equals(instanceId, StringComparison.OrdinalIgnoreCase) &&
        Path.GetFileName(card.InfPath).Equals(Path.GetFileName(inf), StringComparison.OrdinalIgnoreCase) &&
        !BoundToProxy(card);

    static readonly CardBindings Bindings = new();
    internal static Task? PendingBind(string hardwareId) => Bindings.Pending(hardwareId);
    /// <summary>
    /// Binds `inf` to the card, whatever ranks higher. The call has been seen to
    /// block for minutes (hardware, 2026-11-17); after `timeout` the caller goes
    /// on and checks which driver owns the card.
    /// </summary>
    public static void Bind(string hardwareId, string inf, TimeSpan? timeout = null)
    {
        Bindings.Run(hardwareId, inf, timeout ?? TimeSpan.FromSeconds(45), () =>
        {
            if (!UpdateDriverForPlugAndPlayDevicesW(IntPtr.Zero, hardwareId, inf, INSTALLFLAG_FORCE, out _))
            {
                var w = new Win32Exception(Marshal.GetLastWin32Error());
                throw new CardBindException(
                    $"binding {Path.GetFileName(inf)} failed: 0x{w.NativeErrorCode:x8} {w.Message}", w);
            }
        });
    }

    /// <summary>
    /// Restarts the card through PnP. A user-mode radio that was stopped while
    /// the card was still in its AWDL/firmware state can leave the Intel
    /// adapter "up but slow" after Windows takes it back; stopping the radio
    /// process cannot always reset the hardware (nic_lock can fail). Restarting
    /// the vendor device makes Windows reload the firmware and DMA from a clean
    /// state, which is what an uninstall/reboot does.
    /// </summary>
    public static bool Restart(string instanceId)
    {
        try
        {
            var psi = new ProcessStartInfo(Path.Combine(Environment.SystemDirectory, "pnputil.exe"))
            {
                UseShellExecute = false,
                CreateNoWindow = true,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
            };
            psi.ArgumentList.Add("/restart-device");
            psi.ArgumentList.Add(instanceId);
            using var p = Process.Start(psi);
            if (p is null) return false;
            var output = p.StandardOutput.ReadToEndAsync();
            var errors = p.StandardError.ReadToEndAsync();
            if (!p.WaitForExit(30000))
            {
                try { p.Kill(); } catch { }
                throw new InvalidOperationException("pnputil /restart-device timed out");
            }
            string text = ((output.Wait(1000) ? output.Result : "") + " " +
                           (errors.Wait(1000) ? errors.Result : "")).Trim();
            if (p.ExitCode != 0)
            {
                // The caller logs the failure; include what pnputil said.
                throw new InvalidOperationException(
                    "pnputil /restart-device exited " + p.ExitCode + ": " +
                    text.Replace("\r", " ").Replace("\n", " "));
            }
            return true;
        }
        catch (Exception e)
        {
            throw new InvalidOperationException("could not restart the Wi-Fi device: " + e.Message, e);
        }
    }

    static string InstanceId(IntPtr set, ref SP_DEVINFO_DATA data)
    {
        var sb = new StringBuilder(512);
        return SetupDiGetDeviceInstanceIdW(set, ref data, sb, sb.Capacity, out _) ? sb.ToString() : "";
    }

    static string RegistryProperty(IntPtr set, ref SP_DEVINFO_DATA data, uint property)
    {
        var buf = new byte[1024];
        return SetupDiGetDeviceRegistryPropertyW(set, ref data, property, out _, buf, (uint)buf.Length, out var size)
            ? Encoding.Unicode.GetString(buf, 0, (int)Math.Max(0, size - 2)).TrimEnd('\0')
            : "";
    }

    /// <summary>The current Windows network interface of this PnP instance after the vendor driver binds.</summary>
    public static Guid? NetworkInterfaceId(string instanceId) => DriverInfo(instanceId).InterfaceId;

    static (string Inf, string Provider, Guid? InterfaceId) DriverInfo(string instanceId)
    {
        using var key = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(
            $@"SYSTEM\CurrentControlSet\Enum\{instanceId}");
        var driver = key?.GetValue("Driver") as string;
        if (driver is null) return ("", "", null);
        using var cls = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(
            $@"SYSTEM\CurrentControlSet\Control\Class\{driver}");
        var inf = cls?.GetValue("InfPath") as string;
        var provider = cls?.GetValue("ProviderName") as string ?? "";
        Guid? interfaceId = Guid.TryParse(cls?.GetValue("NetCfgInstanceId") as string, out var guid) ? guid : null;
        return (inf is null ? "" : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows), "INF", inf),
                provider, interfaceId);
    }

    const uint DIGCF_PRESENT = 0x2, DIGCF_ALLCLASSES = 0x4, SPDRP_SERVICE = 0x4, INSTALLFLAG_FORCE = 0x1,
               SPDRP_DEVICEDESC = 0x0, SPDRP_CLASS = 0x7, SPDRP_FRIENDLYNAME = 0xC;

    [StructLayout(LayoutKind.Sequential)]
    struct SP_DEVINFO_DATA { public uint cbSize; public Guid ClassGuid; public uint DevInst; public IntPtr Reserved; }

    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr SetupDiGetClassDevsW(IntPtr classGuid, string enumerator, IntPtr parent, uint flags);
    [DllImport("setupapi.dll", SetLastError = true)]
    static extern bool SetupDiEnumDeviceInfo(IntPtr set, uint index, ref SP_DEVINFO_DATA data);
    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool SetupDiGetDeviceInstanceIdW(IntPtr set, ref SP_DEVINFO_DATA data, StringBuilder id, int size, out int required);
    [DllImport("setupapi.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool SetupDiGetDeviceRegistryPropertyW(IntPtr set, ref SP_DEVINFO_DATA data, uint property,
        out uint type, byte[] buffer, uint size, out uint required);
    [DllImport("setupapi.dll", SetLastError = true)]
    static extern bool SetupDiDestroyDeviceInfoList(IntPtr set);
    [DllImport("cfgmgr32.dll")]
    static extern uint CM_Get_DevNode_Status(out uint status, out uint problem, uint devInst, uint flags);
    [DllImport("newdev.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool UpdateDriverForPlugAndPlayDevicesW(IntPtr hwnd, string hardwareId, string infPath,
        uint flags, out bool reboot);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateFileW(string name, uint access, uint share, IntPtr sa, uint disp, uint flags, IntPtr tmpl);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool DeviceIoControl(IntPtr h, uint code, byte[]? inBuf, uint inSize, byte[]? outBuf, uint outSize, out uint returned, IntPtr ov);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool CloseHandle(IntPtr h);
}

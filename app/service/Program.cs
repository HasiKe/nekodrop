// SPDX-License-Identifier: GPL-2.0-only
// NekoDropService: runs as LocalSystem, so taking the Wi-Fi card, locking DMA
// memory, creating the AWDL adapter and reading the Wi-Fi profile need no UAC.
using NekoDrop.Service;

// --selftest: checks the card catalog and Wi-Fi selection offline (no card or administrator rights; its only
// registry key is a scratch one under HKCU, deleted again), so scriptsuild-installer.ps1 runs it on the build machine.
if (args.Contains("--selftest"))
{
    var failures = CardCatalog.SelfTest().Concat(WifiSelection.SelfTest()).Concat(ModeTransitionSelfTest.Run()).Concat(RadioPluginSelfTest.Run()).Concat(WlanIpv4.SelfTest()).Concat(WlanWake.SelfTest()).Concat(StationDns.SelfTest()).Concat(Wlan.SelfTest()).Concat(WlanUserData.SelfTest()).ToArray();
    foreach (var f in failures) Console.Error.WriteLine("FAIL: " + f);
    Console.WriteLine(failures.Length == 0
        ? $"card catalog and Wi-Fi selection self-tests passed ({CardCatalog.AllProfiles.Count} profiles, {CardCatalog.ActiveProfiles.Count} active); mode transition checks passed"
        : $"service self-test: {failures.Length} failure(s)");
    Environment.ExitCode = failures.Length == 0 ? 0 : 1;
    return;
}

// --dump-radio-launches: every card's radio command line (RadioLaunchDump.cs), to diff across refactors.
if (args.Contains("--dump-radio-launches"))
{
    Console.Out.NewLine = "\n"; // Match the Rust dump byte for byte on Windows.
    foreach (var line in RadioLaunchDump.Lines()) Console.WriteLine(line);
    return;
}

// The card the user matched to a model by hand, for every path below that looks for the card.
{
    var manual = ServiceConfig.Load();
    Card.Manual = (manual.ManualCard, manual.ManualModel);
}

// --give-back: hand the card to the vendor's driver (Intel's today) and exit (uninstall, recovery).
if (args.Contains("--give-back"))
{
    using var s = new Supervisor();
    s.Shutdown("--give-back", giveBack: true);
    if (s.State == Supervisor.RadioState.Error)
    {
        Console.Error.WriteLine("Could not confirm that Windows' Wi-Fi driver started.");
        Environment.ExitCode = 1;
        return;
    }
    // The process ends here: wait for the vendor driver's interface and restore in line.
    if (Card.Find() is { } card) WlanBackup.Restore(Console.WriteLine, TimeSpan.FromSeconds(60), card.InstanceId);
    return;
}

// --status: what the service would work with (no keys are read or printed).
if (args.Contains("--status"))
{
    var tap = StationTap.Find();
    Console.WriteLine(tap is null ? "station TAP: no nekodrop TAP-Windows adapter found"
        : $"station TAP: {tap.Name} {tap.Id} ({tap.OperationalStatus})");
    var card = Card.Find();
    Console.WriteLine(card is null ? "card: none found"
        : $"card: {card.InstanceId}{Environment.NewLine}  driver service {card.Service}, INF {card.InfPath}, taken by nekodrop: {Card.TakenByProxy(card)}");
    if (card is not null)
    {
        var p = card.Profile;
        var c = p.Capabilities;
        Console.WriteLine($"  profile: {p.VendorName} {p.FamilyName} ({p.VendorId}:{p.DeviceId}), radio {p.Chip} ({RadioBackends.VendorOf(p.Chip)} backend), " +
                          $"concurrent Wi-Fi {c.SupportsConcurrentWifi}, register BAR >= 0x{c.MinBarBytes:x}");
        // Whether the bound driver looks like the vendor's own (only informative:
        // the service records any non-proxy driver to give the card back to).
        Console.WriteLine($"  bound driver provider \"{card.Provider}\": " +
                          (Card.BoundToProxy(card) ? "nekodrop's register proxy"
                           : CardCatalog.IsVendorProviderMatch(p, card.Provider) ? $"{p.VendorName}'s driver" : "not recognised as the vendor's driver"));
    }
    var why = "the selected card has no Windows WLAN interface";
    var net = card?.NetworkInterfaceId is { } wlan
        ? Wlan.Current(out why, readKey: false, interfaceId: wlan) : null;
    Console.WriteLine(net is null ? $"wifi: {why}"
        : $"wifi: \"{net.Ssid}\" {net.Bssid} channel {net.Channel}, {net.Security}{(why == "" ? "" : " - " + why)}");
    var cfg = ServiceConfig.Load();
    Console.WriteLine($"mode {cfg.Mode}, start channel {cfg.StartChannel}, country \"{cfg.Country}\", peer channel {cfg.PeerChannel}");
    return;
}

// The service owns the card and reads the Wi-Fi key: only as LocalSystem.
if (!System.Security.Principal.WindowsIdentity.GetCurrent().IsSystem)
{
    Console.Error.WriteLine("NekoDropService runs as a Windows service (LocalSystem). Use --status, --selftest or --give-back here.");
    return;
}

var builder = Host.CreateApplicationBuilder(args);
builder.Services.AddWindowsService(o => o.ServiceName = "NekoDropService");
builder.Services.AddSingleton<Supervisor>();
builder.Services.AddHostedService<Worker>();
builder.Build().Run();

sealed class Worker(Supervisor sup) : BackgroundService
{
    protected override async Task ExecuteAsync(CancellationToken stoppingToken)
    {
        sup.Boot();
        await new ControlPipe(sup).Run(stoppingToken);
    }

    public override Task StopAsync(CancellationToken cancellationToken)
    {
        sup.Dispose();
        return base.StopAsync(cancellationToken);
    }
}

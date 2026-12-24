// SPDX-License-Identifier: GPL-2.0-only
namespace NekoDrop.Service;

/// <summary>
/// `NekoDropService --dump-radio-launches`: every card's radio command line over
/// channels, settings and countries, one line each. Used to prove a backend
/// refactor leaves every card's launch byte-for-byte the same (diff two dumps).
/// </summary>
static class RadioLaunchDump
{
    static string ManualId(CardCatalog.ManualModel m)
    {
        var dev = m.Key switch { "mt7925" => "7925", "mt7927" => "7927", "rtl8922ae" => "8922", "rtl8832cu" => "0150", "wcn7850" => "1107", _ => "9999" };
        if (m.Key == "wcn7850") return @"PCI\VEN_17CB&DEV_1107&SUBSYS_E0F7105B";
        return m.Bus == CardCatalog.UsbBus
            ? "USB" + (char)92 + "VID_" + m.VendorId + "&PID_" + dev
            : "PCI" + (char)92 + "VEN_" + m.VendorId + "&DEV_" + dev;
    }

    public static IEnumerable<string> Lines()
    {
        var profiles = CardCatalog.AllProfiles
            .Concat([CardCatalog.MatchActive(@"PCI\VEN_8086&DEV_7AF0&SUBSYS_00748086\3&1")!])
            .Concat([CardCatalog.Ax211Bz])
            .Concat([CardCatalog.Be201Arl])
            .Concat(CardCatalog.ManualModels.Select(m => CardCatalog.ManualProfile(ManualId(m), m.Key)!))
            // A card picked by hand as a sibling model keeps its own chip's behaviour.
            .Concat([CardCatalog.ManualProfile("PCI" + (char)92 + "VEN_14C3&DEV_7925", "mt7902")!,
                     CardCatalog.ManualProfile("PCI" + (char)92 + "VEN_14C3&DEV_0717", "mt7902")!,
                     CardCatalog.ManualProfile("PCI" + (char)92 + "VEN_14C3&DEV_7927", "mt7902")!])
            .Where(p => p is not null);
        foreach (var p in profiles)
        {
            yield return $"{p.VendorId}:{p.DeviceId} {p.FamilyName} supported={CardCatalog.SupportedOptions(p)}";
            foreach (var ch in new[] { 6, 44, 149, 36 })
            foreach (var country in new[] { "", "US", "ZZ" })
            foreach (var sta in new string?[] { null, "sta.conf" })
            for (int bits = 0; bits < 16; bits++)
            foreach (var sof in new[] { false, true })
            {
                var l = CardCatalog.BuildRadioLaunch(p, ch, country, sta, aggregate: true,
                    fastUnlock: (bits & 1) != 0, coexPlan: (bits & 2) != 0, btCoexBalanced: (bits & 4) != 0,
                    highThroughput: (bits & 8) != 0, ax201SofChannel149Test20MHz: sof);
                yield return $"  ch{ch} c{country} s{(sta is null ? 0 : 1)} b{bits} sof{(sof ? 1 : 0)}: " +
                             $"{l.ExeName} {string.Join(' ', l.Args)} he80={l.AwdlHe80Override?.ToString() ?? "-"}";
            }
        }
    }
}

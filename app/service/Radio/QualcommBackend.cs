// SPDX-License-Identifier: GPL-2.0-only
namespace NekoDrop.Service;

/// <summary>
/// Qualcomm: WCN7850 / FastConnect 7800 (qcaradio/, nekodrop-radio-qca.exe).
/// On-demand 5 GHz VHT80 AWDL with host-managed TCL/REO data path.
/// Grammar: channel, width, and --country when known.
/// </summary>
public sealed class QualcommBackend : IVendorBackend
{
    public RadioVendor Vendor => RadioVendor.Qualcomm;
    public string VendorId => "17CB";
    public IReadOnlyList<IChipModule> Chips { get; } = [new QcaWcn7850Chip()];

    public IReadOnlyList<string> BuildArgs(IChipModule chip, RadioStart s)
    {
        var args = new List<string> { s.Channel.ToString(), "--width", s.Width.ToString() };
        args.AddRange(chip.ChipArgs(s));
        return args;
    }
}

/// <summary>Qualcomm WCN7850 / FastConnect 7800 (17CB:1107, qcaradio/).</summary>
public sealed class QcaWcn7850Chip : IChipModule
{
    public ChipKind Kind => ChipKind.QcaWcn7850;
    public RadioVendor Vendor => RadioVendor.Qualcomm;
    public string ExeName => "nekodrop-radio-qca.exe";
    // Orderly WMI/MHI shutdown before handing the adapter back to qcwlan.
    public ChipTraits Traits { get; } = new()
    {
        Stop = RadioStop.QuitCheckExit,
        RestoreDriverOnFailedStart = true,
        PassiveChannelFallback = false,
    };
    // WCN7850 runs 2SS VHT80 A-MPDU natively without AWDL HE80 (-H).
    public RadioOptions Supported(AdapterProfile profile) => RadioOptions.None;
    public int ChannelFor(int channel, string? country) => Mt7925Chip.SocialChannelFor(channel, country);
    public RadioStart Adapt(RadioStart s) => s with { Channel = ChannelFor(s.Channel, s.Country), Width = 80 };
    public IEnumerable<string> ChipArgs(RadioStart s)
    {
        if (s.FirmwareCountry is { } c)
        {
            yield return "--country";
            yield return c;
        }
        if (!string.IsNullOrEmpty(s.InstanceId))
        {
            yield return "--instance";
            yield return s.InstanceId;
        }
    }
}

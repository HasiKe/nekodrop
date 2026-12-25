// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::card_catalog::ChipKind;
#[derive(Default)]
struct Sim {
    ops: Vec<String>,
    lines: Vec<Output>,
    generation: u64,
    radio: bool,
    awdl: bool,
    proxy: bool,
    /// The next radio stop is unclean.
    dirty: bool,
    /// Device restarts until the Windows driver starts.
    code10: u32,
    // SetupAPI can succeed while the vendor driver reports Code 10.
    bind_succeeds_but_stopped: bool,
    busy: bool,
    native_private: bool,
    categories: Vec<bool>,
    category_resets: u8,
    reset_failures: u8,
    current: Option<WlanNetwork>,
    silent: bool,
    no_gateway: bool,
    restore_fail: bool,
    fail_proxy: bool,
    no_auto_saved: bool,
    wired: bool,
    ipv6_repair: Option<crate::awdl_ipv6::Ipv6>,
    last_launch: Option<RadioLaunch>,
}
pub struct MockHardwareBackend {
    profile: AdapterProfile,
    sim: Mutex<Sim>,
}
impl MockHardwareBackend {
    pub fn new(chip: ChipKind) -> Self {
        Self::with_profile(
            builtin_profiles()
                .into_iter()
                .find(|p| p.chip == chip)
                .unwrap(),
        )
    }
    pub fn with_profile(profile: AdapterProfile) -> Self {
        Self {
            profile,
            sim: Default::default(),
        }
    }
    fn state(&self) -> std::sync::MutexGuard<'_, Sim> {
        self.sim.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn record(&self, name: &str) {
        self.state().ops.push(name.into())
    }
    pub fn line(&self, line: &str) {
        let mut m = self.state();
        let generation = m.generation;
        m.lines.push(Output {
            generation,
            radio: true,
            line: line.into(),
        })
    }
    fn ordered(&self, ops: &[&str]) {
        let m = self.state();
        let mut all = m.ops.iter();
        for op in ops {
            assert!(all.any(|x| x == op), "missing {op} in {:?}", m.ops)
        }
    }
}
impl HardwareBackend for MockHardwareBackend {
    fn bind_pending(&self, _: &CardInfo) -> bool {
        false
    }
    fn background(&self, job: Box<dyn FnOnce() + Send>) -> Option<std::thread::JoinHandle<()>> {
        job();
        None
    }
    fn repair_awdl_ipv6(&self) -> crate::awdl_ipv6::Ipv6 {
        self.record("repair-ipv6");
        self.state()
            .ipv6_repair
            .unwrap_or(crate::awdl_ipv6::Ipv6::Repaired)
    }
    fn still_off_bus(&self, _: &CardInfo) -> bool {
        self.record("probe-off-bus");
        true
    }
    fn initialize(&self) -> Result<()> {
        self.record("initialize");
        Ok(())
    }
    fn known(&self) -> KnownNetworks {
        self.record("load");
        KnownNetworks::memory()
    }
    fn persist(&self, _: &ServiceConfig) {
        self.record("save")
    }
    fn find(&self, _: Option<&str>) -> Option<CardInfo> {
        self.record("find");
        let (proxy, failed) = {
            let m = self.state();
            (m.proxy, !m.proxy && m.code10 > 0)
        };
        Some(CardInfo {
            instance_id: "PCI\\mock".into(),
            hardware_id: self.profile.hardware_id(),
            profile: self.profile.clone(),
            service: if proxy {
                self.profile.proxy_service.clone()
            } else {
                "vendor".into()
            },
            inf_path: if proxy { "proxy.inf" } else { "vendor.inf" }.into(),
            provider: "vendor".into(),
            network_interface_id: Some(Uuid::nil()),
            problem: if failed { 10 } else { 0 },
            started: !failed,
        })
    }
    fn candidates(&self) -> Vec<CardCandidate> {
        self.record("candidates");
        vec![CardCandidate {
            hardware_id: self.profile.hardware_id(),
            name: "mock".into(),
            recognized: true,
        }]
    }
    fn manual(&self, _: &str, _: &str) {
        self.record("manual")
    }
    fn native_private(&self, _: Uuid, _: &WlanNetwork) -> bool {
        self.state().native_private
    }
    fn tap_category(&self, _: Uuid, private: bool) -> crate::network_category::Category {
        use crate::network_category::Category;
        let mut sim = self.state();
        sim.categories.push(private);
        if !private {
            sim.ops.push("reset-category".into());
        }
        if !private && sim.reset_failures > 0 {
            sim.reset_failures -= 1;
            return Category::Unavailable;
        }
        if private && sim.category_resets > 0 {
            sim.category_resets -= 1;
            return Category::Confirming;
        }
        if private { Category::Private } else { Category::Public }
    }
    fn native(&self, _: &CardInfo) -> Native {
        self.record("current");
        self.record("profiles");
        self.record("radio-state");
        self.record("windows-mac");
        let (current, no_auto_saved) = {
            let m = self.state();
            (m.current.clone(), m.no_auto_saved)
        };
        Native {
            current_denied: false,
            current,
            saved: vec![SavedProfile {
                ssid: "Home".into(),
                auto_connect: !no_auto_saved,
                passphrase: Some("password".into()),
                ..Default::default()
            }],
            mac: Some("123456789abc".into()),
            radio: Some(true),
        }
    }
    fn wired(&self) -> bool {
        self.record("wired");
        self.state().wired
    }
    fn backup(&self, _: &CardInfo) -> Result<()> {
        self.record("backup");
        self.record("save-ipv4");
        self.record("save-wake");
        Ok(())
    }
    fn bind_proxy(&self, _: &CardInfo) -> Result<()> {
        self.record("proxy");
        let mut m = self.state();
        if m.fail_proxy {
            return Err("proxy failed".into());
        }
        m.proxy = true;
        Ok(())
    }
    fn bind_vendor(&self, _: &CardInfo, _: &str) -> Result<()> {
        self.record("vendor");
        let mut m = self.state();
        if std::mem::take(&mut m.busy) {
            return Err("driver bind pending".into());
        }
        m.proxy = false;
        if m.code10 > 0 && !m.bind_succeeds_but_stopped {
            return Err("driver did not start".into());
        }
        Ok(())
    }
    fn restart(&self, _: &CardInfo) -> bool {
        self.record("restart");
        let mut m = self.state();
        m.code10 = m.code10.saturating_sub(1);
        true
    }
    fn vendor_running(&self, _: &CardInfo) -> bool {
        self.state().code10 == 0
    }
    fn restore(
        &self,
        _: &CardInfo,
        preferred: &str,
        r: Option<bool>,
        connect: bool,
        _: &dyn Fn() -> bool,
    ) -> bool {
        self.record("restore-ipv4");
        if r.is_some() {
            self.record("restore-radio")
        }
        self.record("restore-wlan");
        if connect {
            self.state().ops.push(format!("prefer {preferred}"));
            self.record("connect-default")
        }
        !std::mem::take(&mut self.state().restore_fail)
    }
    fn sync_wake(&self, _: &CardInfo, _: &dyn Fn() -> bool) {
        self.record("sync-wake")
    }
    fn tap(&self) -> Option<Adapter> {
        self.record("tap");
        Some(Adapter {
            id: Uuid::from_u128(10),
            ..Default::default()
        })
    }
    fn station(&self, _: &Adapter, n: &WlanNetwork, _: &ServiceConfig, _: &str) -> Result<String> {
        self.record(&format!("station:{}", n.bssid));
        self.record("apply-ipv4");
        Ok("sta.conf".into())
    }
    fn release(&self, _: Uuid) -> Result<()> {
        self.record("release");
        Ok(())
    }
    fn has_gateway(&self, _: Uuid) -> bool {
        self.record("gateway");
        !self.state().no_gateway
    }
    fn ping(&self, _: Uuid) -> Gateway {
        self.record("ping");
        let ip = std::net::Ipv4Addr::new(192, 168, 1, 1);
        let m = self.state();
        if m.no_gateway {
            Gateway::Missing
        } else if m.silent {
            Gateway::Silent(ip)
        } else {
            Gateway::Alive(ip)
        }
    }
    fn dns(&self, _: Uuid, _: Instant) {
        self.record("dns")
    }
    fn radio(&self, launch: RadioLaunch, g: u64) -> Result<()> {
        self.record("radio");
        let mut m = self.state();
        m.last_launch = Some(launch);
        m.radio = true;
        m.generation = g;
        Ok(())
    }
    fn awdl(&self, _: i32, _: bool, _: bool, _: bool, no_rotation: bool, _: u64) -> Result<()> {
        if no_rotation {
            self.record("awdld -R");
        }
        self.record("awdld");
        self.state().awdl = true;
        Ok(())
    }
    fn stop(&self, _: ChipTraits, only: bool) -> bool {
        let mut m = self.state();
        let mut clean = true;
        if only {
            m.ops.push("stop-awdl".into())
        } else if m.radio || m.awdl {
            m.ops.push("kill".into());
            clean = !(m.radio && std::mem::take(&mut m.dirty));
            m.radio = false
        }
        m.awdl = false;
        clean
    }
    fn command(&self, line: &str) {
        self.record(line)
    }
    fn alive(&self, r: bool) -> bool {
        let m = self.state();
        if r {
            m.radio
        } else {
            m.awdl
        }
    }
    fn output(&self) -> Vec<Output> {
        std::mem::take(&mut self.state().lines)
    }
}
fn setup(cfg: ServiceConfig, chip: ChipKind) -> (Supervisor, Arc<MockHardwareBackend>, Instant) {
    let h = Arc::new(MockHardwareBackend::new(chip));
    let s = Supervisor::with_backend(cfg, &RadioPluginHost::default(), h.clone());
    (s, h, Instant::now())
}
fn sec(n: u64) -> Duration {
    Duration::from_secs(n)
}
fn boot(s: &Supervisor, h: &MockHardwareBackend, t: Instant) {
    s.boot();
    s.tick(t);
    h.line(r#"{"v":1,"event":"ready","channel":6}"#);
    s.tick(t);
    assert_eq!(s.snapshot()["radio"], "on")
}
#[test]
fn only_concurrent_be200_and_be201_disable_awdl_rotation() {
    use crate::card_catalog::match_active;
    for (id, fixed) in [
        (r"PCI\VEN_8086&DEV_7740&SUBSYS_00E48086", true),
        (r"PCI\VEN_8086&DEV_A840&SUBSYS_00E08086", true),
        (r"PCI\VEN_8086&DEV_7740&SUBSYS_01108086", false), // AX203
        (r"PCI\VEN_8086&DEV_A840&SUBSYS_00948086", false), // AX211
        (r"PCI\VEN_8086&DEV_272B", true), // BE200
        (r"PCI\VEN_8086&DEV_E440", false), // BE211
    ] {
        for mode in [NetMode::Concurrent, NetMode::OnDemand] {
            let h = Arc::new(MockHardwareBackend::with_profile(match_active(id).unwrap()));
            h.state().current = Some(WlanNetwork {
                ssid: "Home".into(),
                channel: 36,
                passphrase: Some("password".into()),
                ..Default::default()
            });
            let cfg = ServiceConfig { mode, ..Default::default() };
            let s = Supervisor::with_backend(cfg, &RadioPluginHost::default(), h.clone());
            let t = Instant::now();
            if mode == NetMode::Concurrent {
                boot(&s, &h, t);
            } else {
                s.boot();
                s.tick(t);
                s.dispatch(1, &json!({"do":"wake"}), t);
                s.tick(t);
                h.line("ready on channel 6");
                s.tick(t + sec(1));
            }
            let m = h.state();
            assert!(m.awdl, "{id} {mode:?}");
            assert_eq!(m.ops.iter().any(|op| op == "awdld -R"),
                       fixed && mode == NetMode::Concurrent, "{id} {mode:?}");
        }
    }
}

/// awdld without IPv6 on awdl0: looked into once, and started again once mended (#504).
#[cfg_attr(test, test)]
fn awdl_ipv6_is_mended_once() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let missing = || {
        let mut m = h.state();
        let generation = m.generation;
        m.lines.push(Output {
            generation,
            radio: false,
            line: "WARN : no host interface, AWDL data will be dropped: cannot configure IPv6 on the adapter (error 1168)".into(),
        })
    };
    let count = |op: &str| h.state().ops.iter().filter(|o| *o == op).count();
    let started = count("awdld");
    missing();
    s.tick(t + sec(1));
    h.line("ready on channel 6");
    s.tick(t + sec(2));
    s.tick(t + sec(3));
    assert_eq!((count("repair-ipv6"), count("awdld")), (1, started + 1));
    missing();
    s.tick(t + sec(4));
    assert_eq!(count("repair-ipv6"), 1);
    assert!(!s.lock().detail.is_empty());
}

#[cfg_attr(test, test)]
fn late_ipv6_repair_relaunches_once() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let count = || h.state().ops.iter().filter(|o| *o == "awdld").count();
    let started = count();
    s.lock().rt.ipv6_retries = 1;
    {
        let mut m = h.state();
        let generation = m.generation;
        m.lines.push(Output {
            generation, radio: false,
            line: "WARN : no host interface, AWDL data will be dropped: cannot configure IPv6 on the adapter (error 1168)".into(),
        });
    }
    s.tick(t + sec(1));
    h.line("ready on channel 6");
    s.tick(t + sec(2));
    s.tick(t + sec(3));
    assert_eq!(count(), started + 1);
}

/// Transient boot-time error 1168 (awdl0 already torn down by awdld -> Ipv6::Unknown):
/// retries with 10s/20s/40s non-blocking backoff and resets budget + detail once awdl0 comes up.
#[cfg_attr(test, test)]
fn awdl_ipv6_unknown_retries_with_backoff_and_resets_on_ready() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().ipv6_repair = Some(crate::awdl_ipv6::Ipv6::Unknown);
    boot(&s, &h, t);
    let emit_awdl = |line: &str| {
        let mut m = h.state();
        let generation = m.generation;
        m.lines.push(Output {
            generation,
            radio: false,
            line: line.into(),
        })
    };
    let missing = || {
        emit_awdl(
            "WARN : no host interface, AWDL data will be dropped: cannot configure IPv6 on the adapter (error 1168)",
        )
    };
    let count = |op: &str| h.state().ops.iter().filter(|o| *o == op).count();
    let started = count("awdld");

    // 1st failure -> schedules 10 s retry without immediate relaunch.
    missing();
    s.tick(t + sec(1));
    assert_eq!((count("repair-ipv6"), count("awdld")), (1, started));
    assert_eq!(s.lock().rt.ipv6_retry_at, Some(t + sec(11)));

    // Before 10 s deadline -> still waiting.
    s.tick(t + sec(10));
    assert_eq!(count("awdld"), started);

    // At 10 s deadline -> relaunches.
    s.tick(t + sec(11));
    h.line("ready on channel 6");
    s.tick(t + sec(12));
    s.tick(t + sec(13));
    assert_eq!(count("awdld"), started + 1);

    // 2nd failure -> schedules 20 s retry.
    missing();
    s.tick(t + sec(14));
    assert_eq!(count("repair-ipv6"), 2);
    assert_eq!(s.lock().rt.ipv6_retry_at, Some(t + sec(34)));

    // At 20 s deadline -> relaunches again and succeeds with host interface ready.
    s.tick(t + sec(34));
    h.line("ready on channel 6");
    s.tick(t + sec(35));
    s.tick(t + sec(36));
    assert_eq!(count("awdld"), started + 2);

    emit_awdl("14:03:04 INFO : host interface awdl0, index 47");
    s.tick(t + sec(37));
    assert_eq!(s.lock().rt.ipv6_retries, 0);
    assert!(s.lock().rt.ipv6_retry_at.is_none());
    assert_eq!(s.snapshot()["detail"], "");

    // Budget was reset: a later failure starts fresh at 10 s.
    missing();
    s.tick(t + sec(38));
    assert_eq!(s.lock().rt.ipv6_retry_at, Some(t + sec(48)));
}

/// Exhausting the 10s/20s/40s retry budget keeps RadioState::On, surfaces the error in
/// detail, and stops further retries.
#[cfg_attr(test, test)]
fn awdl_ipv6_unknown_stops_after_budget_and_sets_detail() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().ipv6_repair = Some(crate::awdl_ipv6::Ipv6::Unknown);
    boot(&s, &h, t);
    let missing = || {
        let mut m = h.state();
        let generation = m.generation;
        m.lines.push(Output {
            generation,
            radio: false,
            line: "WARN : no host interface, AWDL data will be dropped: cannot configure IPv6 on the adapter (error 1168)".into(),
        })
    };
    let count = |op: &str| h.state().ops.iter().filter(|o| *o == op).count();
    let started = count("awdld");

    let mut now = t + sec(1);
    for (idx, delay) in [10u64, 20, 40].into_iter().enumerate() {
        missing();
        s.tick(now);
        assert_eq!(s.lock().rt.ipv6_retry_at, Some(now + sec(delay)));
        now += sec(delay);
        s.tick(now);
        h.line("ready on channel 6");
        now += sec(1);
        s.tick(now);
        now += sec(1);
        s.tick(now);
        assert_eq!(count("awdld"), started + idx + 1);
    }

    // 4th failure exhausts budget: keeps radio "on", sets detail, no retry scheduled.
    missing();
    now += sec(1);
    s.tick(now);
    assert_eq!(s.snapshot()["radio"], "on");
    assert_eq!(
        s.snapshot()["detail"],
        crate::awdl_ipv6::message(crate::awdl_ipv6::Ipv6::Unknown)
    );
    assert!(s.lock().rt.ipv6_retry_at.is_none());
    let repairs_at_cap = count("repair-ipv6");

    // Further missing lines and elapsed time do not retry or re-run repair.
    missing();
    s.tick(now + sec(60));
    assert_eq!(count("repair-ipv6"), repairs_at_cap);
    assert_eq!(count("awdld"), started + 3);
}

/// Non-transient IPv6 failures (DisabledComponents off or awdl0 already bound) do not retry.
#[cfg_attr(test, test)]
fn awdl_ipv6_off_and_bound_do_not_retry() {
    for state in [crate::awdl_ipv6::Ipv6::Off(0x10), crate::awdl_ipv6::Ipv6::Bound] {
        let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
        h.state().ipv6_repair = Some(state);
        boot(&s, &h, t);
        let missing = || {
            let mut m = h.state();
            let generation = m.generation;
            m.lines.push(Output {
                generation,
                radio: false,
                line: "WARN : no host interface, AWDL data will be dropped: cannot configure IPv6 on the adapter (error 1168)".into(),
            })
        };
        let count = |op: &str| h.state().ops.iter().filter(|o| *o == op).count();
        let started = count("awdld");

        missing();
        s.tick(t + sec(1));
        assert_eq!(count("repair-ipv6"), 1);
        assert_eq!(count("awdld"), started);
        assert!(s.lock().rt.ipv6_retry_at.is_none());
        assert_eq!(s.snapshot()["radio"], "on");
        assert_eq!(s.snapshot()["detail"], crate::awdl_ipv6::message(state));

        missing();
        s.tick(t + sec(60));
        assert_eq!(count("repair-ipv6"), 1);
        assert_eq!(count("awdld"), started);
    }
}

/// Stopping/switching mode off cancels any pending delayed awdl0 IPv6 retry.
#[cfg_attr(test, test)]
fn awdl_ipv6_pending_retry_is_cancelled_on_mode_off() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().ipv6_repair = Some(crate::awdl_ipv6::Ipv6::Unknown);
    boot(&s, &h, t);
    {
        let mut m = h.state();
        let generation = m.generation;
        m.lines.push(Output {
            generation,
            radio: false,
            line: "WARN : no host interface, AWDL data will be dropped: cannot configure IPv6 on the adapter (error 1168)".into(),
        });
    }
    let count = |op: &str| h.state().ops.iter().filter(|o| *o == op).count();
    let started = count("awdld");

    s.tick(t + sec(1));
    assert_eq!(s.lock().rt.ipv6_retry_at, Some(t + sec(11)));

    s.dispatch(1, &json!({"do":"mode","mode":"off"}), t + sec(5));
    s.tick(t + sec(6));
    s.tick(t + sec(20));
    assert!(s.lock().rt.ipv6_retry_at.is_none());
    assert_eq!(s.lock().rt.ipv6_retries, 0);
    assert_eq!(count("awdld"), started);
}
#[cfg(test)]
#[test]
fn width_persists_only_for_matching_adapter() {
    let (s,_h,t) = setup(ServiceConfig::default(), ChipKind::Rtl8821);
    s.boot(); // On-demand adapters stay off until a transfer is requested.
    let initial = s.snapshot();
    assert_eq!(initial["supportedWidths"], json!([20,40]));
    assert_eq!(initial["channelWidth"], 0);
    let mut req = json!({"do":"channel-width","width":20,"card":"different"});
    s.dispatch(17,&req,t+sec(2));
    assert_eq!(s.snapshot()["channelWidth"], 0);
    req["card"] = initial["hardwareId"].clone();
    for invalid in [json!(80), json!(-1), json!("40"), json!(4294967316u64)] {
        req["width"] = invalid;
        s.dispatch(17,&req,t+sec(3));
        assert_eq!(s.snapshot()["channelWidth"], 0);
    }
    req["width"] = json!(20);
    s.dispatch(17,&req,t+sec(4));
    assert_eq!(s.snapshot()["channelWidth"], 20);
    let cfg:ServiceConfig = serde_json::from_value(json!(s.lock().config)).unwrap();
    assert_eq!(cfg.channel_widths[initial["hardwareId"].as_str().unwrap()],20);
    req["width"] = json!(0);
    s.dispatch(17,&req,t+sec(5));
    assert!(s.lock().config.channel_widths.is_empty());
}

#[test]
fn width_reaches_on_demand_launch_and_auto_restores_default() {
    let cfg = ServiceConfig { pin_channel: 44, ..Default::default() };
    let (s, h, t) = setup(cfg, ChipKind::Rtl8821);
    s.boot();
    s.tick(t); // Finish the initial hand-back before requesting an on-demand wake.
    let card = s.snapshot()["hardwareId"].clone();
    let set = |width| s.dispatch(1, &json!({"do":"channel-width","card":card,"width":width}), t);
    let width_arg = || h.state().last_launch.as_ref().unwrap().args[2].clone();
    set(20);
    assert!(h.state().last_launch.is_none());
    s.dispatch(1, &json!({"do":"wake"}), t);
    s.tick(t);
    assert_eq!(width_arg(), "20");
    h.line("ready on channel 44");
    s.tick(t + sec(1));
    set(0);
    s.tick(t + sec(2));
    assert_eq!(width_arg(), "40");
}

#[cfg_attr(test, test)]
fn imported_radio_profile() {
    let (s,h,t)=setup(ServiceConfig::default(),ChipKind::Iwx);
    boot(&s,&h,t);
    h.line("ready on channel 6");
    s.tick(t+sec(2));
    let initial=s.snapshot();
    let on=!initial["highThroughput"].as_bool().unwrap();
    let mut req=json!({"do":"radio-profile","card":"wrong","options":{"highThroughput":on,"pinChannel":44}});
    s.dispatch(17,&req,t+sec(3));
    assert_eq!(s.snapshot()["radioSaved"],false);
    req["card"]=initial["hardwareId"].clone();
    req["options"]["pinChannel"]=json!(36);
    s.dispatch(17,&req,t+sec(3));
    assert_eq!(s.snapshot()["radioSaved"],false);
    req["options"]["pinChannel"]=json!(44);
    s.dispatch(17,&req,t+sec(3));
    assert_eq!(s.snapshot()["highThroughput"],on);
    assert_eq!(s.snapshot()["pinChannel"],44);
    s.dispatch(17,&json!({"do":"radio-profile","reset":true}),t+sec(4));
    for k in ["pinChannel","highThroughput","radioSaved"]{assert_eq!(s.snapshot()[k],initial[k]);}
}
#[cfg_attr(test, test)]
fn mcp_channel_trial() {
    let (s,h,t)=setup(ServiceConfig::default(),ChipKind::Iwx);
    boot(&s,&h,t);
    h.line("ready on channel 6");
    s.tick(t+sec(2));
    for ch in [36,149]{
        s.dispatch(17,&json!({"do":"radio-trial","key":"pinChannel","on":ch}),t+sec(3));
        assert_eq!(s.lock().effective_pin(),if ch==149{149}else{0});
    }
    assert_eq!(s.snapshot()["pinChannel"],0);
    assert_eq!(s.snapshot()["radioTrial"]["on"],149);
    assert_eq!(s.lock().launch_config().pin_channel,149);
    s.on_client_disconnect(17);
    assert_eq!(s.lock().effective_pin(),0);
}
#[cfg_attr(test, test)]
fn mcp_radio_trial() {
    for disconnect in [true, false] {
        let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
        boot(&s, &h, t);
        h.line("ready on channel 6");
        s.tick(t + sec(2));
        let baseline = s.lock().config.high_throughput;
        let req = json!({"do":"radio-trial","key":"highThroughput","on":!baseline});
        s.dispatch(17, &req, t + sec(3));
        assert_eq!(s.lock().launch_config().high_throughput, !baseline);
        assert_eq!(s.lock().config.high_throughput, baseline);
        s.on_client_disconnect(18);
        assert!(s.lock().trial.is_some());
        if disconnect { s.on_client_disconnect(17); } else { s.tick(t + sec(124)); }
        assert_eq!(s.lock().launch_config().high_throughput, baseline);
        assert!(s.lock().trial.is_none());
    }
}
#[cfg_attr(test, test)]
fn concurrent() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    assert!(s.lock().rt.down.is_some());
    boot(&s, &h, t);
    assert_eq!(s.lock().rt.down, None);
    h.line("event: bss 11:22:33:44:55:66 6 -42 wpa2-psk 486F6D65");
    h.line(r#"{"event":"bss","ssid":"Home","channel":36,"dbm":-55,"security":"wpa2-psk","bssid":"11:22:33:44:55:77"}"#);
    h.line("event: scan-done");
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["networks"].as_array().unwrap().len(), 1);
    h.line("ready on channel 6");
    h.line("event: wifi connected");
    s.tick(t + sec(2));
    assert_eq!(s.lock().rt.known.find("Home").unwrap().last_success_ms, 0);
    s.tick(t + sec(23));
    assert!(s.lock().rt.known.find("Home").unwrap().last_success_ms > 0);
    assert!(!s.snapshot().to_string().contains("password"));
    h.line("event: wifi disconnected");
    s.tick(t + sec(24));
    assert_eq!(s.lock().rt.down, Some(t + sec(24)));
    h.state().restore_fail = true;
    s.handle_command(1, &json!({"do":"stop"}));
    s.tick(t + sec(24));
    h.ordered(&[
        "backup",
        "save-ipv4",
        "save-wake",
        "proxy",
        "radio",
        "awdld",
        "scan",
        "kill",
        "station:11:22:33:44:55:77",
        "apply-ipv4",
        "radio",
        "awdld",
        "ping",
        "dns",
        "kill",
        "release",
        "vendor",
        "restore-ipv4",
        "restore-wlan",
        "restart",
        "connect-default",
        "sync-wake",
    ]);
    assert_eq!(s.snapshot()["radio"], "off");
}
#[cfg_attr(test, test)]
fn demand() {
    let (s, h, t) = setup(
        ServiceConfig {
            mode: NetMode::OnDemand,
            quick_release_ondemand: true,
            idle_seconds: 15,
            ..Default::default()
        },
        ChipKind::Iwx,
    );
    s.boot();
    s.tick(t);
    let wake = json!({"do":"wake","fromBle":true});
    s.dispatch(1, &wake, t);
    s.tick(t);
    h.line("ready on channel 6");
    s.tick(t);
    s.dispatch(1, &json!({"do":"transfer-done"}), t);
    s.tick(t + sec(4));
    assert!(h.state().radio);
    s.tick(t + sec(5));
    assert!(!h.state().radio);
    s.dispatch(1, &wake, t + sec(10));
    s.tick(t + sec(10));
    assert!(!h.state().radio);
    s.dispatch(1, &wake, t + sec(42));
    s.tick(t + sec(42));
    h.line("ready on channel 6");
    s.tick(t + sec(42));
    s.tick(t + sec(58));
    assert!(!h.state().radio);
    h.ordered(&[
        "proxy",
        "radio",
        "kill",
        "vendor",
        "restore-radio",
        "proxy",
        "radio",
        "kill",
        "vendor",
    ])
}
#[cfg_attr(test, test)]
fn modes() {
    use NetMode::*;
    assert!(should_resume_after_quit(Concurrent, false));
    assert!(should_resume_after_quit(Dedicated, false));
    assert!(should_resume_after_quit(OnDemand, true));
    assert!(!should_resume_after_quit(Off, true));
    assert!(!should_resume_after_quit(OnDemand, false));
    assert!(!wake_can_start(true, false, true, false, false));
    assert!(wake_can_start(true, true, false, true, true));
    assert!(!wake_can_start(false, false, false, true, false));
    assert!(can_skip_start(false, true, false, true, RadioState::Off));
    assert!(!can_skip_start(true, true, false, true, RadioState::Off));
    assert!(keep_user_wifi_off(Concurrent, true));
    assert!(!keep_user_wifi_off(OnDemand, true));
    assert!(!keep_user_wifi_off(Off, true));
    assert!(can_switch_awdl(Concurrent, Off, true, true, false, true));
    assert!(!can_switch_awdl(Off, OnDemand, true, true, true, false));
    assert!(!awdl_pipe_confirmed(true, true, true, 4, 4));
    assert!(awdl_pipe_confirmed(false, false, true, 4, 5));
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Mt7925);
    h.state().current = Some(WlanNetwork {
        ssid: "Home".into(),
        channel: 36,
        passphrase: Some("password".into()),
        ..Default::default()
    });
    boot(&s, &h, t);
    h.line("client connected");
    h.line("event: wifi connected");
    s.tick(t);
    assert!(s.lock().mode_selection_noop(Concurrent));
    s.handle_command(1, &json!({"do":"mode","mode":"off"}));
    s.tick(t);
    h.line("client gone");
    s.tick(t);
    assert_eq!(s.snapshot()["stationRetained"], true);
    assert!(h.state().radio);
    s.handle_command(1, &json!({"do":"mode","mode":"concurrent"}));
    s.tick(t);
    h.line("client connected");
    s.tick(t);
    assert_eq!(s.snapshot()["stationRetained"], false);
    h.state().busy = true;
    assert_eq!(
        s.handle_command(1, &json!({"do":"client-quit"})),
        [json!({"event":"client-quit"})]
    );
    s.tick(t);
    s.handle_command(2, &json!({"do":"client-open"}));
    s.tick(t + sec(2));
    s.tick(t + sec(3));
    h.ordered(&[
        "stop-awdl",
        "awdld",
        "kill",
        "vendor",
        "vendor",
        "restore-wlan",
        "proxy",
        "radio",
    ]);
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().current = Some(WlanNetwork {
        ssid: "Campus".into(),
        security: "WPA2-Enterprise".into(),
        ..Default::default()
    });
    s.boot();
    s.tick(t);
    assert_eq!(s.snapshot()["concurrentFallback"], "enterprise");
    assert_eq!(s.snapshot()["effectiveMode"], "ondemand");
    assert!(!h.state().proxy);
    // On demand, the hand-back returns to the network Windows was on (#473).
    s.tick(t);
    s.handle_command(1, &json!({"do":"wake"}));
    s.tick(t + sec(1));
    h.line("ready on channel 6");
    s.tick(t + sec(2));
    assert!(h.state().proxy);
    s.tick(t + sec(200));
    s.tick(t + sec(201));
    assert!(!h.state().proxy);
    h.ordered(&["prefer Campus", "connect-default"]);
}
#[cfg_attr(test, test)]
fn dedicated_mode_stays_always_on_without_wifi_station() {
    let mut cfg = ServiceConfig::default();
    cfg.mode = NetMode::Dedicated;
    cfg.idle_seconds = 15;
    let (s, h, t) = setup(cfg, ChipKind::QcaWcn7850);
    h.state().current = Some(WlanNetwork {
        ssid: "Office".into(),
        channel: 44,
        passphrase: Some("password".into()),
        ..Default::default()
    });
    boot(&s, &h, t);
    assert_eq!(s.snapshot()["mode"], "dedicated");
    assert_eq!(s.snapshot()["effectiveMode"], "dedicated");
    assert_eq!(s.snapshot()["radio"], "on");
    assert!(h.state().proxy);
    assert!(h.state().ops.iter().any(|op| op == "awdld -R"));
    assert!(s.snapshot()["stationTapId"].is_null());
    // Must stay running well past idle_seconds without releasing the card.
    s.tick(t + sec(300));
    s.tick(t + sec(600));
    assert_eq!(s.snapshot()["radio"], "on");
    assert!(h.state().proxy);
    // Tray quit still hands the card back; reopening resumes dedicated mode.
    s.handle_command(1, &json!({"do":"client-quit"}));
    s.tick(t + sec(601));
    assert!(!h.state().proxy);
    assert_eq!(s.snapshot()["radio"], "off");
    s.handle_command(2, &json!({"do":"client-open"}));
    s.tick(t + sec(602));
    h.line("ready on channel 44");
    s.tick(t + sec(603));
    assert!(h.state().proxy);
    assert_eq!(s.snapshot()["radio"], "on");
    // Switching to Off releases the card cleanly.
    s.handle_command(2, &json!({"do":"mode","mode":"off"}));
    s.tick(t + sec(604));
    assert!(!h.state().proxy);
    assert_eq!(s.snapshot()["radio"], "off");
}
/// The periodic "wifi: connected, ..." statistics must not read as a lost connection:
/// in 3.0.5-alpha they did, and the service scanned, joined again and restarted the radio
/// about every 40 s.
#[cfg_attr(test, test)]
fn wifi_statistics_keep_the_connection() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().current = Some(WlanNetwork {
        ssid: "Home".into(),
        security: "WPA2-Personal".into(),
        passphrase: Some("password".into()),
        channel: 36,
        ..Default::default()
    });
    s.boot();
    s.tick(t);
    h.line("ready on channel 6");
    h.line("event: wifi connected");
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["wifi"], "connected");
    let generation = h.state().generation;
    for n in (6..180).step_by(5) {
        h.line("wifi: connected, 1352 packets in, 1450 out; frames to the AP 1457 submitted");
        s.tick(t + sec(n));
        assert_eq!(s.snapshot()["wifi"], "connected");
    }
    let m = h.state();
    assert_eq!(m.generation, generation);
    assert!(!m.ops.iter().any(|o| o.starts_with("scan")), "{:?}", m.ops)
}
#[cfg_attr(test, test)]
fn watchdog() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    h.line(r#"{"event":"stats","rx":0}"#);
    s.tick(t);
    h.line(r#"{"event":"stats","rx":0}"#);
    s.tick(t + sec(61));
    assert_eq!(s.snapshot()["deaf"], true);
    h.line("event: peer-sequence 3 6,44,149");
    h.line("event: peer-channel 44");
    s.tick(t + sec(62));
    h.line("ready on channel 44");
    s.tick(t + sec(63));
    s.tick(t + sec(154));
    assert_eq!(s.snapshot()["channel"], 6);
    h.line("ready on channel 44");
    for n in [155, 171, 172, 188] {
        if n == 172 {
            h.line("ready on channel 44")
        }
        h.line("tx: 50 submitted, 0 done, 0 failed");
        s.tick(t + sec(n))
    }
    assert_eq!(s.snapshot()["channel"], 6);
    h.line("ready on channel 6");
    s.tick(t + sec(189));
    h.state().radio = false;
    s.tick(t + sec(190));
    assert_eq!(s.snapshot()["radio"], "error");
    s.tick(t + sec(194));
    assert!(!h.state().radio);
    s.tick(t + sec(195));
    assert!(h.state().radio);
    h.line(r#"{"event":"fault","kind":"off_bus","detail":"off bus"}"#);
    s.tick(t + sec(196));
    assert!(s.lock().config.card_off_bus);
    assert!(!h.state().ops.contains(&"vendor".into()));
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    h.line("firmware/DMA error: failed");
    s.tick(t + sec(1));
    assert!(s.lock().rt.hold);
    assert!(!h.state().proxy);
    s.handle_command(1, &json!({"do":"wake","retry":true}));
    s.tick(t + sec(2));
    assert!(h.state().proxy);
}
#[cfg_attr(test, test)]
fn commands() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let send = |cmd| s.dispatch(1, &cmd, t);
    let cards = send(json!({"do":"cards"}));
    assert!(cards[0]["models"][0]["vendor"].is_string());
    assert!(cards[0]["candidates"][0]["hw"].is_string());
    assert_eq!(
        send(json!({"do":"card-manual","hw":"bad"}))[0]["error"],
        "this model does not fit this card"
    );
    send(json!({"do":"panel-visible","on":true}));
    assert!(s.lock().visible_panels.contains(&1));
    s.on_client_disconnect(1);
    assert!(s.lock().visible_panels.is_empty());
    send(json!({"do":"wifi-disconnect"}));
    s.tick(t);
    h.line("ready on channel 6");
    s.tick(t);
    send(json!({"do":"wifi-scan","ssid":"Cafe"}));
    s.tick(t);
    h.line("event: bss 01:02:03:04:05:06 6 -55 wpa2-psk 43616665");
    h.line("event: scan-done");
    s.tick(t);
    assert_ne!(
        send(json!({"do":"wifi-connect","ssid":"Cafe","password":"a\nbad"}))[0]["error"],
        ""
    );
    assert_eq!(
        send(json!({"do":"wifi-connect","ssid":"Cafe","password":"password","hidden":true}))[0],
        json!({"event":"wifi-connect","ssid":"Cafe","error":""})
    );
    send(json!({"do":"wifi-auto","ssid":"Cafe","on":false}));
    assert_eq!(s.snapshot()["known"][0]["auto"], false);
    send(json!({"do":"wifi-forget","ssid":"Cafe"}));
    assert!(s.lock().rt.user_off);
    for opt in [
        "fast-unlock",
        "coex-plan",
        "high-throughput",
        "data-plane-accel",
        "station-wifi6",
        "quick-release-ondemand",
        "keep-windows-mac",
    ] {
        send(json!({"do":opt,"on":opt!="keep-windows-mac"}));
    }
    send(json!({"do":"pin-channel","channel":44}));
    send(json!({"do":"idle-seconds","seconds":9999}));
    let v = send(json!({"do":"status"}));
    assert_eq!(v[0]["idleSeconds"], 600);
    assert_eq!(v[0]["pinChannel"], 44);
    assert_eq!(v[0]["keepWindowsMac"], false);
    assert_eq!(v[0]["stationWifi6"], true);
    for (command,key) in [
        ("data-plane-accel","dataPlaneAccel"),
        ("station-wifi6","stationWifi6"),
        ("coex-plan","coexPlan"),
        ("fast-unlock","fastUnlock"),
        ("high-throughput","highThroughput"),
    ] {
        assert_eq!(v[0][key], true, "{command}");
        send(json!({"do":command,"on":false}));
        assert_eq!(send(json!({"do":"status"}))[0][key],false,"{command}");
    }
    for channel in [6,44,149,0] {
        send(json!({"do":"pin-channel","channel":channel}));
        assert_eq!(send(json!({"do":"status"}))[0]["pinChannel"],channel);
    }
    s.shutdown();
    assert!(!h.state().radio)
}

#[cfg_attr(test, test)]
fn rtl_fragmented_dma() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Rtl8852);
    s.boot();
    s.tick(t);
    // The RTL profile boots in OnDemand, unlike the Intel mock.
    s.dispatch(1, &json!({"do":"wake"}), t);
    s.tick(t);
    assert!(h.state().last_launch.is_some());
    h.line("devourer [I] PcieTransport: no 2 MiB block is free below 4 GiB; 0 of the 5 other blocks found");
    s.tick(t);
    assert!(s.lock().rt.retry_at.is_none());
    s.lock().rt.retries = 5;
    h.line("devourer [E] PcieTransport: could not get 6 locked 2 MiB blocks within 36 address bits with 1 of them, or as many single pages, below 4 GiB — free memory is too fragmented; try after a reboot");
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["detail"], crate::control_parser::FRAGMENTED_DMA);
    assert!(s.lock().rt.dma_until.is_some());
    assert!(!h.state().proxy);
}

#[cfg_attr(test, test)]
fn retry_and_cancel() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let old = h.state().generation;
    h.state().awdl = false;
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["radio"], "error");
    s.dispatch(1, &json!({"do":"wake","fromBle":true}), t + sec(2));
    s.tick(t + sec(2));
    assert_eq!(h.state().generation, old);
    s.tick(t + sec(6));
    assert!(h.state().generation > old);
    h.state().lines.push(Output {
        generation: old,
        radio: true,
        line: "ready on channel 149".into(),
    });
    s.tick(t + sec(7));
    assert_eq!(s.snapshot()["radio"], "starting");
    let mut now = t + sec(8);
    for delay in [10, 20, 30, 30] {
        h.line("bring-up failed: out of DMA memory");
        s.tick(now);
        assert_eq!(s.lock().rt.retry_at, Some(now + sec(delay)));
        now += sec(delay);
        s.tick(now);
        now += sec(1)
    }
    h.line("bring-up failed: DMA memory below 4 GiB: only 123 pages");
    s.tick(now);
    assert!(s.lock().rt.dma_until.is_some());
    assert!(!h.state().proxy);
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().fail_proxy = true;
    s.boot();
    s.tick(t);
    s.tick(t + sec(1));
    assert!(!h.state().radio);
    assert_eq!(s.snapshot()["radio"], "error");
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    s.boot();
    s.handle_command(1, &json!({"do":"mode","mode":"off"}));
    s.tick(t);
    assert!(!h.state().ops.contains(&"proxy".into()));
}
#[cfg_attr(test, test)]
fn manual_join() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    boot(&s, &h, t);
    let connect = json!({"do":"wifi-connect","ssid":"Office","password":"a secret","hidden":true});
    assert_eq!(s.dispatch(1, &connect, t)[0]["error"], "");
    h.line(r#"{"event":"bss","ssid_hex":"4F6666696365","channel":36,"dbm":-50,"security":"wpa3-sae","bssid":"10:00:00:00:00:01"}"#);
    h.line(r#"{"event":"scan","state":"done"}"#);
    s.tick(t);
    h.line("ready on channel 6");
    h.line("event: wifi connected");
    s.tick(t + sec(1));
    h.state().silent = true;
    s.tick(t + sec(23));
    assert_eq!(
        s.lock()
            .rt
            .known
            .find("Office")
            .unwrap()
            .last_manual_success_ms,
        0
    );
    h.state().silent = false;
    s.tick(t + sec(40));
    assert!(
        s.lock()
            .rt
            .known
            .find("Office")
            .unwrap()
            .last_manual_success_ms
            > 0
    );
    h.state().silent = true;
    for i in 1..=4 {
        s.tick(t + sec(40 + 15 * i))
    }
    h.ordered(&["ping", "dns", "rejoin"]);
    h.line("event: wifi failed");
    s.tick(t + sec(101));
    assert_eq!(s.lock().rt.failed.len(), 1);
    s.dispatch(1, &json!({"do":"wifi-disconnect"}), t + sec(102));
    s.tick(t + sec(102));
    assert!(s.snapshot()["stationTapId"].is_null());
}
#[cfg_attr(test, test)]
fn control_contract() {
    let (s, h, t) = setup(
        ServiceConfig {
            mode: NetMode::OnDemand,
            quick_release_ondemand: true,
            ..Default::default()
        },
        ChipKind::Iwx,
    );
    s.boot();
    s.tick(t);
    let send = |cmd| s.dispatch(1, &cmd, t);
    send(json!({"do":"wake"}));
    s.tick(t);
    h.line("ready on channel 6");
    s.tick(t);
    send(json!({"do":"transfer-done"}));
    send(json!({"do":"touch"}));
    s.tick(t + sec(6));
    assert!(h.state().radio);
    send(json!({"do":"idle-seconds","seconds":-1}));
    assert_eq!(s.snapshot()["idleSeconds"], 15);
    send(json!({"do":"panel-visible","visible":true}));
    s.tick(t + sec(20));
    assert!(h.state().radio);
    send(json!({"do":"panel-visible","on":false}));
    send(json!({"do":"client-quit"}));
    send(json!({"do":"wake","retry":true}));
    assert!(s.lock().config.paused_after_quit);
    send(json!({"do":"client-open"}));
    send(json!({"do":"wake"}));
    s.tick(t + sec(21));
    s.tick(t + sec(22));
    h.ordered(&["proxy", "kill", "vendor", "proxy"]);
    let reply = send(json!({"do":"card-manual","hw":r"PCI\VEN_14C3&DEV_7961","model":"mt7922"}));
    assert_eq!(reply[0], json!({"event":"card-manual","error":""}));
    assert_eq!(s.snapshot()["manualModel"], "mt7922");
    let snapshot = s.snapshot();
    assert_eq!(snapshot["channelWidth"], 0);
    assert_eq!(snapshot["supportedWidths"], json!([20, 40, 80]));
    let expected="event radio mode modeChanging stationRetained effectiveMode channel country fastUnlock coexPlan pinChannel supportedWidths channelWidth highThroughput dataPlaneAccel stationWifi6 radioSaved radioTrial supportedOptions keepWindowsMac keepBleBeaconDuringTransfer quickReleaseOnDemand idleSeconds card hardwareId manualCard manualModel wifi wifiCategory stationTapId detail deaf ssid scanning wifiError concurrentFallback networks known";
    assert_eq!(snapshot["keepBleBeaconDuringTransfer"], false);
    assert_eq!(
        snapshot.as_object().unwrap().len(),
        expected.split_whitespace().count()
    );
    for key in expected.split_whitespace() {
        assert!(snapshot.get(key).is_some(), "{key}")
    }
}
#[cfg_attr(test, test)]
fn sleep_and_wake() {
    let cfg = |off_bus| ServiceConfig {
        mode: if off_bus {
            NetMode::Off
        } else {
            NetMode::Concurrent
        },
        card_off_bus: off_bus,
        ..Default::default()
    };
    let launches = |h: &MockHardwareBackend| {
        let m = h.state();
        m.ops.iter().filter(|o| *o == "radio").count()
    };
    let (s, h, t) = setup(cfg(false), ChipKind::Iwx);
    boot(&s, &h, t);
    let before = launches(&h);
    s.tick(t + sec(1));
    assert_eq!(launches(&h), before);
    // Started before the sleep: once, however many times Windows reports it.
    s.woke(t + sec(10));
    s.tick(t + sec(11));
    assert_eq!(launches(&h), before + 1);
    s.woke(t + sec(12));
    s.tick(t + sec(13));
    assert_eq!(launches(&h), before + 1);

    // Off and healthy: nothing to do. Off the bus: look at the card again.
    let (s, h, t) = setup(cfg(true), ChipKind::Iwx);
    h.state().proxy = true;
    s.lock().rt.vendor_returned = true;
    s.woke(t);
    s.tick(t);
    h.ordered(&["probe-off-bus"]);
    s.lock().config.card_off_bus = false;
    let quiet = h.state().ops.len();
    s.woke(t + sec(1));
    s.tick(t + sec(1));
    assert!(!h.state().ops[quiet..].iter().any(|o| o == "kill"));
}
/// Sleep wiped the MT7922: the radio cannot reset it and the Windows driver fails
/// with Code 10 until the device is restarted (#474).
fn sleep_wipes_the_card() {
    for (code10, works) in [(0, true), (1, true), (2, true), (3, false)] {
        let (s, h, t) = setup(
            ServiceConfig {
                mode: NetMode::Concurrent,
                ..Default::default()
            },
            ChipKind::Mt792x,
        );
        boot(&s, &h, t);
        {
            let mut m = h.state();
            m.dirty = true;
            m.code10 = code10;
            m.ops.clear();
        }
        s.woke(t + sec(10));
        s.tick(t + sec(11));
        s.tick(t + sec(12));
        s.tick(t + sec(13));
        h.ordered(&["kill", "vendor", "restart"]);
        let restored = h.state().ops.iter().any(|o| o == "restore-wlan");
        assert_eq!(restored, works, "code10={code10}");
        assert_eq!(s.lock().rt.unclean, !works, "code10={code10}");
    }
}
#[cfg(test)]
#[test]
fn failed_vendor_start_never_claims_handback_or_reclaims_on_passive_wake() {
    for dirty in [false, true] {
        let (s, h, t) = setup(
            ServiceConfig { mode: NetMode::Concurrent, ..Default::default() },
            ChipKind::Mt792x,
        );
        boot(&s, &h, t);
        {
            let mut m = h.state();
            m.dirty = dirty;
            m.code10 = 10;
            m.bind_succeeds_but_stopped = true;
            m.ops.clear();
        }
        s.dispatch(1, &json!({"do": "mode", "mode": "off"}), t + sec(10));
        s.tick(t + sec(11));
        {
            let st = s.lock();
            assert_eq!(st.state, RadioState::Error);
            assert!(st.detail.contains("Code 10"));
            assert!(st.rt.hold && st.rt.retry_at.is_none());
            assert!(!st.rt.vendor_returned);
            assert!(!wake_can_start(false, st.rt.hold, false, false, false));
            assert!(wake_can_start(true, st.rt.hold, false, false, false));
        }
        s.tick(t + sec(120));
        let m = h.state();
        assert_eq!(m.ops.iter().filter(|op| *op == "restart").count(), if dirty { 1 } else { 2 });
        assert!(!m.ops.iter().any(|op| op == "restore-wlan" || op == "proxy"));
    }
}

/// MT7922/RZ616 can hit Code 10 on hand-back even when the radio stopped cleanly (#598):
/// hand_back must still restart the device so Windows Wi-Fi recovers.
#[cfg_attr(test, test)]
fn clean_handback_code10_restarts_device() {
    for (code10, works) in [(1, true), (2, true), (3, false)] {
        let (s, h, t) = setup(
            ServiceConfig {
                mode: NetMode::Concurrent,
                ..Default::default()
            },
            ChipKind::Mt792x,
        );
        boot(&s, &h, t);
        {
            let mut m = h.state();
            m.dirty = false;
            m.code10 = code10;
            m.ops.clear();
        }
        s.dispatch(1, &json!({"do": "mode", "mode": "off"}), t + sec(10));
        s.tick(t + sec(11));
        h.ordered(&["vendor", "restart"]);
        let restored = h.state().ops.iter().any(|o| o == "restore-wlan");
        assert_eq!(restored, works, "code10={code10}");
    }
}
/// AX201 SoF/HR2: 7A70 starts at 80 MHz and persists 20 MHz only if 5 GHz TX
/// actually stalls (#478), while 7AF0 still starts at 20 MHz and explicit false stays 80 MHz.
#[cfg_attr(test, test)]
fn ax201_sof_7a70_adaptive_width() {
    let width_of = |h: &MockHardwareBackend| {
        h.state()
            .last_launch
            .as_ref()
            .unwrap()
            .args
            .windows(2)
            .find(|w| w[0] == "--width")
            .unwrap()[1]
            .clone()
    };

    // a. 7A70 with None launches on channel 149 at 80 MHz
    let cfg = ServiceConfig {
        start_channel: 149,
        ..Default::default()
    };
    let h = Arc::new(MockHardwareBackend::with_profile(
        crate::card_catalog::ax201_sof_hr_7a70_profile(),
    ));
    let s = Supervisor::with_backend(cfg, &RadioPluginHost::default(), h.clone());
    let t = Instant::now();
    s.boot();
    s.tick(t);
    h.line(r#"{"v":1,"event":"ready","channel":149}"#);
    s.tick(t);
    assert_eq!(width_of(&h), "80");
    assert_eq!(s.lock().config.ax201_sof_narrow_149, None);

    // b. 5 GHz TX stall on 7A70 persists Some(true) and relaunches on 149 at 20 MHz
    h.line("tx: 50 submitted, 0 done, 0 failed");
    s.tick(t + sec(1));
    h.line("tx: 50 submitted, 0 done, 0 failed");
    s.tick(t + sec(17));
    assert_eq!(s.lock().config.ax201_sof_narrow_149, Some(true));
    assert_eq!(s.snapshot()["channel"], 149);
    assert_eq!(width_of(&h), "20");

    // c. 7AF0 with None still launches on channel 149 at 20 MHz
    let cfg_7af0 = ServiceConfig {
        start_channel: 149,
        ..Default::default()
    };
    let h_7af0 = Arc::new(MockHardwareBackend::with_profile(
        crate::card_catalog::ax201_sof_hr_profile(),
    ));
    let s_7af0 = Supervisor::with_backend(cfg_7af0, &RadioPluginHost::default(), h_7af0.clone());
    s_7af0.boot();
    s_7af0.tick(t);
    assert_eq!(width_of(&h_7af0), "20");

    // d. Explicit Some(false) on 7A70 is never overridden on stall
    let cfg_false = ServiceConfig {
        start_channel: 149,
        ax201_sof_narrow_149: Some(false),
        ..Default::default()
    };
    let h_false = Arc::new(MockHardwareBackend::with_profile(
        crate::card_catalog::ax201_sof_hr_7a70_profile(),
    ));
    let s_false = Supervisor::with_backend(cfg_false, &RadioPluginHost::default(), h_false.clone());
    s_false.boot();
    s_false.tick(t);
    h_false.line(r#"{"v":1,"event":"ready","channel":149}"#);
    s_false.tick(t);
    assert_eq!(width_of(&h_false), "80");
    h_false.line("tx: 50 submitted, 0 done, 0 failed");
    s_false.tick(t + sec(1));
    h_false.line("tx: 50 submitted, 0 done, 0 failed");
    s_false.tick(t + sec(17));
    assert_eq!(s_false.lock().config.ax201_sof_narrow_149, Some(false));
    assert_eq!(width_of(&h_false), "80");
}
#[cfg_attr(test, test)]
fn hold_radio_blocks_ondemand_wake_until_released_or_disconnected() {
    let (s, h, t) = setup(
        ServiceConfig {
            mode: NetMode::OnDemand,
            ..Default::default()
        },
        ChipKind::Iwx,
    );
    s.boot();
    s.tick(t);

    s.dispatch(7, &json!({"do":"hold-radio","on":true}), t);
    s.dispatch(7, &json!({"do":"wake"}), t);
    s.tick(t);
    assert!(!h.state().radio);

    s.dispatch(7, &json!({"do":"hold-radio","on":false}), t);
    s.dispatch(7, &json!({"do":"wake"}), t + sec(1));
    s.tick(t + sec(1));
    assert!(h.state().radio);
    h.line("ready on channel 6");
    s.tick(t + sec(1));

    // Holding while OnDemand radio is active returns the card, and disconnect clears the hold.
    s.dispatch(9, &json!({"do":"hold-radio","on":true}), t + sec(2));
    s.tick(t + sec(2));
    assert!(!h.state().radio);
    s.on_client_disconnect(9);
    s.dispatch(7, &json!({"do":"wake"}), t + sec(3));
    s.tick(t + sec(3));
    assert!(h.state().radio);
}
#[derive(Clone)]
struct MockAdapterSlot {
    instance_id: String,
    present: bool,
    proxy: bool,
    vendor_inf: String,
}

#[derive(Default)]
struct MultiQcaSim {
    adapters: Vec<MockAdapterSlot>,
    proxy_binds: Vec<String>,
    vendor_binds: Vec<String>,
    restarts: Vec<String>,
    launches: Vec<RadioLaunch>,
    radio_alive: bool,
    fail_radio_start: bool,
    generation: u64,
    lines: Vec<Output>,
}

struct MultiQcaHardwareBackend {
    sim: Mutex<MultiQcaSim>,
}

impl MultiQcaHardwareBackend {
    fn new(adapters: Vec<MockAdapterSlot>) -> Self {
        Self {
            sim: Mutex::new(MultiQcaSim {
                adapters,
                ..Default::default()
            }),
        }
    }
    fn state(&self) -> std::sync::MutexGuard<'_, MultiQcaSim> {
        self.sim.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn slot_to_card(slot: &MockAdapterSlot) -> Option<CardInfo> {
        if !slot.present {
            return None;
        }
        let profile = crate::card_catalog::match_active(&slot.instance_id)?;
        Some(CardInfo {
            instance_id: slot.instance_id.clone(),
            hardware_id: crate::card_catalog::wcn7850_verified_subsys_id(&slot.instance_id)?.into(),
            service: if slot.proxy {
                profile.proxy_service.clone()
            } else {
                "qcwlan".into()
            },
            inf_path: if slot.proxy {
                "oem116.inf".into()
            } else {
                slot.vendor_inf.clone()
            },
            provider: if slot.proxy {
                profile.proxy_provider.clone()
            } else {
                "Qualcomm Technologies, Inc.".into()
            },
            profile,
            problem: 0,
            network_interface_id: Some(Uuid::nil()),
            started: true,
        })
    }
}

impl HardwareBackend for MultiQcaHardwareBackend {
    fn bind_pending(&self, _: &CardInfo) -> bool {
        false
    }
    fn background(&self, job: Box<dyn FnOnce() + Send>) -> Option<std::thread::JoinHandle<()>> {
        job();
        None
    }
    fn repair_awdl_ipv6(&self) -> crate::awdl_ipv6::Ipv6 {
        crate::awdl_ipv6::Ipv6::Repaired
    }
    fn still_off_bus(&self, _: &CardInfo) -> bool {
        false
    }
    fn initialize(&self) -> Result<()> {
        Ok(())
    }
    fn known(&self) -> KnownNetworks {
        KnownNetworks::memory()
    }
    fn persist(&self, _: &ServiceConfig) {}
    fn find(&self, id: Option<&str>) -> Option<CardInfo> {
        let s = self.state();
        match id {
            Some(target) => s
                .adapters
                .iter()
                .find(|a| a.present && a.instance_id.eq_ignore_ascii_case(target))
                .and_then(Self::slot_to_card),
            None => s.adapters.iter().find_map(Self::slot_to_card),
        }
    }
    fn candidates(&self) -> Vec<CardCandidate> {
        vec![]
    }
    fn manual(&self, _: &str, _: &str) {}
    fn native(&self, _: &CardInfo) -> Native {
        Native {
            current: None,
            current_denied: false,
            saved: vec![],
            mac: None,
            radio: Some(true),
        }
    }
    fn wired(&self) -> bool {
        false
    }
    fn backup(&self, _: &CardInfo) -> Result<()> {
        Ok(())
    }
    fn bind_proxy(&self, c: &CardInfo) -> Result<()> {
        let mut s = self.state();
        let slot = s
            .adapters
            .iter_mut()
            .find(|a| a.present && a.instance_id.eq_ignore_ascii_case(&c.instance_id))
            .ok_or_else(|| format!("target instance not found: {}", c.instance_id))?;
        slot.proxy = true;
        s.proxy_binds.push(c.instance_id.clone());
        Ok(())
    }
    fn bind_vendor(&self, c: &CardInfo, _: &str) -> Result<()> {
        let mut s = self.state();
        let slot = s
            .adapters
            .iter_mut()
            .find(|a| a.present && a.instance_id.eq_ignore_ascii_case(&c.instance_id))
            .ok_or_else(|| format!("target instance not found: {}", c.instance_id))?;
        slot.proxy = false;
        s.vendor_binds.push(c.instance_id.clone());
        Ok(())
    }
    fn vendor_running(&self, c: &CardInfo) -> bool {
        self.state()
            .adapters
            .iter()
            .any(|a| a.present && a.instance_id.eq_ignore_ascii_case(&c.instance_id) && !a.proxy)
    }
    fn restart(&self, c: &CardInfo) -> bool {
        self.state().restarts.push(c.instance_id.clone());
        true
    }
    fn restore(&self, _: &CardInfo, _: &str, _: Option<bool>, _: bool, _: &dyn Fn() -> bool) -> bool {
        true
    }
    fn sync_wake(&self, _: &CardInfo, _: &dyn Fn() -> bool) {}
    fn tap(&self) -> Option<Adapter> {
        None
    }
    fn station(&self, _: &Adapter, _: &WlanNetwork, _: &ServiceConfig, _: &str) -> Result<String> {
        Err("no station".into())
    }
    fn release(&self, _: Uuid) -> Result<()> {
        Ok(())
    }
    fn has_gateway(&self, _: Uuid) -> bool {
        false
    }
    fn ping(&self, _: Uuid) -> Gateway {
        Gateway::Missing
    }
    fn dns(&self, _: Uuid, _: Instant) {}
    fn radio(&self, launch: RadioLaunch, g: u64) -> Result<()> {
        let mut s = self.state();
        s.launches.push(launch);
        s.generation = g;
        if s.fail_radio_start {
            s.radio_alive = false;
            return Err("qcaradio bring-up failed".into());
        }
        s.radio_alive = true;
        Ok(())
    }
    fn awdl(&self, _: i32, _: bool, _: bool, _: bool, _: bool, _: u64) -> Result<()> {
        Ok(())
    }
    fn stop(&self, _: ChipTraits, _: bool) -> bool {
        self.state().radio_alive = false;
        true
    }
    fn command(&self, _: &str) {}
    fn alive(&self, r: bool) -> bool {
        r && self.state().radio_alive
    }
    fn output(&self) -> Vec<Output> {
        std::mem::take(&mut self.state().lines)
    }
}

#[cfg_attr(test, test)]
fn qca_wcn7850_board_guard_and_multi_adapter_isolation() {
    let inst_unknown = r"PCI\VEN_17CB&DEV_1107&SUBSYS_12341028&REV_01\4&9999&0&00E9";
    let inst_a = r"PCI\VEN_17CB&DEV_1107&SUBSYS_E0F7105B&REV_01\4&1111&0&00E0";
    let inst_b = r"PCI\VEN_17CB&DEV_1107&SUBSYS_E0F7105B&REV_01\4&2222&0&00E1";
    let t = Instant::now();

    // 1. Unknown OEM 17CB:1107 board: keep qcwlan in place, never bind proxy.
    {
        let hw = Arc::new(MultiQcaHardwareBackend::new(vec![MockAdapterSlot {
            instance_id: inst_unknown.into(),
            present: true,
            proxy: false,
            vendor_inf: r"C:\Windows\INF\oem28.inf".into(),
        }]));
        let sup = Supervisor::with_backend(
            ServiceConfig::default(),
            &RadioPluginHost::default(),
            hw.clone(),
        );
        sup.boot();
        sup.tick(t);
        sup.dispatch(1, &json!({"do":"wake"}), t + sec(1));
        sup.tick(t + sec(1));
        let st = hw.state();
        assert!(st.proxy_binds.is_empty(), "unknown OEM board must never be bound to proxy");
        assert!(st.vendor_binds.is_empty(), "unknown OEM board must keep qcwlan untouched");
        assert!(st.launches.is_empty(), "unknown OEM board must not launch qcaradio");
        assert!(!st.adapters[0].proxy);
        assert_eq!(
            sup.snapshot()["keepBleBeaconDuringTransfer"],
            false,
            "unverified WCN7850 board must keep default BLE transfer yield"
        );
    }

    // 2. Two identical verified WCN7850 cards in reversed enumeration order:
    //    only the selected instance (inst_b) is claimed, launched with --instance inst_b,
    //    and restored on hand-back; sibling inst_a stays on qcwlan throughout.
    {
        let hw = Arc::new(MultiQcaHardwareBackend::new(vec![
            MockAdapterSlot {
                instance_id: inst_b.into(),
                present: true,
                proxy: false,
                vendor_inf: r"C:\Windows\INF\oem28.inf".into(),
            },
            MockAdapterSlot {
                instance_id: inst_a.into(),
                present: true,
                proxy: false,
                vendor_inf: r"C:\Windows\INF\oem28.inf".into(),
            },
        ]));
        let sup = Supervisor::with_backend(
            ServiceConfig::default(),
            &RadioPluginHost::default(),
            hw.clone(),
        );
        sup.boot();
        sup.tick(t);
        assert_eq!(
            sup.snapshot()["keepBleBeaconDuringTransfer"],
            true,
            "verified WCN7850 105B:E0F7 board must advertise BLE coex keep-active policy"
        );
        sup.dispatch(1, &json!({"do":"wake"}), t + sec(1));
        sup.tick(t + sec(1));
        {
            let mut st = hw.state();
            assert_eq!(st.proxy_binds, vec![inst_b.to_string()]);
            assert_eq!(st.launches.len(), 1);
            let args = &st.launches[0].args;
            let pos = args.iter().position(|a| a == "--instance").expect("--instance arg missing");
            assert_eq!(args[pos + 1], inst_b);
            assert!(st.adapters[0].proxy && !st.adapters[1].proxy);
            // Reverse enumeration order after takeover to prove hand-back still targets inst_b.
            st.adapters.reverse();
        }
        sup.dispatch(1, &json!({"do":"stop"}), t + sec(2));
        sup.tick(t + sec(2));
        let st = hw.state();
        assert_eq!(st.vendor_binds, vec![inst_b.to_string()]);
        assert!(st.restarts.is_empty());
        let a_slot = st.adapters.iter().find(|a| a.instance_id == inst_a).unwrap();
        let b_slot = st.adapters.iter().find(|a| a.instance_id == inst_b).unwrap();
        assert!(!a_slot.proxy, "sibling adapter must stay on native qcwlan");
        assert!(!b_slot.proxy, "claimed adapter must be restored to qcwlan");
    }

    // 3. Failed bring-up during startup: restores ONLY the claimed adapter (inst_b)
    //    while the other identical adapter (inst_a) stays untouched on native qcwlan.
    {
        let hw = Arc::new(MultiQcaHardwareBackend::new(vec![
            MockAdapterSlot {
                instance_id: inst_b.into(),
                present: true,
                proxy: false,
                vendor_inf: r"C:\Windows\INF\oem28.inf".into(),
            },
            MockAdapterSlot {
                instance_id: inst_a.into(),
                present: true,
                proxy: false,
                vendor_inf: r"C:\Windows\INF\oem28.inf".into(),
            },
        ]));
        let sup = Supervisor::with_backend(
            ServiceConfig::default(),
            &RadioPluginHost::default(),
            hw.clone(),
        );
        sup.boot();
        sup.tick(t);
        sup.dispatch(1, &json!({"do":"wake"}), t + sec(1));
        sup.tick(t + sec(1));
        // Simulate qcaradio exiting before announcing ready (failed bring-up).
        hw.state().radio_alive = false;
        sup.tick(t + sec(2));
        sup.tick(t + sec(3));
        let st = hw.state();
        assert_eq!(st.proxy_binds, vec![inst_b.to_string()]);
        assert_eq!(st.vendor_binds, vec![inst_b.to_string()]);
        assert!(!st.adapters[0].proxy && !st.adapters[1].proxy);
    }

    // 4. Missing / unplugged claimed target: hand-back fails closed (Error, keeping claimed
    //    instance tracked for retry) without falling back to or touching the sibling adapter;
    //    once the claimed instance reappears, a subsequent stop restores only inst_b.
    {
        let hw = Arc::new(MultiQcaHardwareBackend::new(vec![
            MockAdapterSlot {
                instance_id: inst_b.into(),
                present: true,
                proxy: false,
                vendor_inf: r"C:\Windows\INF\oem28.inf".into(),
            },
            MockAdapterSlot {
                instance_id: inst_a.into(),
                present: true,
                proxy: false,
                vendor_inf: r"C:\Windows\INF\oem28.inf".into(),
            },
        ]));
        let sup = Supervisor::with_backend(
            ServiceConfig::default(),
            &RadioPluginHost::default(),
            hw.clone(),
        );
        sup.boot();
        sup.tick(t);
        sup.dispatch(1, &json!({"do":"wake"}), t + sec(1));
        sup.tick(t + sec(1));
        // Unplug or transiently hide claimed inst_b while inst_a remains present on native qcwlan.
        hw.state().adapters[0].present = false;
        sup.dispatch(1, &json!({"do":"stop"}), t + sec(2));
        sup.tick(t + sec(2));
        {
            let st = hw.state();
            assert!(st.vendor_binds.is_empty(), "missing target must not fall back to sibling adapter");
            assert!(st.restarts.is_empty(), "missing target must not restart sibling adapter");
            assert!(!st.adapters[1].proxy, "sibling adapter must stay on native qcwlan");
        }
        {
            let inner = sup.lock();
            assert_eq!(inner.state, RadioState::Error);
            assert!(!inner.rt.vendor_returned);
            assert_eq!(
                inner.rt.card.as_ref().map(|c| c.instance_id.as_str()),
                Some(inst_b)
            );
            assert!(inner.rt.bind_attempted);
        }
        // Once inst_b reappears, retrying stop restores ONLY inst_b and clears tracking state.
        hw.state().adapters[0].present = true;
        sup.dispatch(1, &json!({"do":"stop"}), t + sec(3));
        sup.tick(t + sec(3));
        {
            let st = hw.state();
            assert_eq!(st.vendor_binds, vec![inst_b.to_string()]);
            assert!(st.restarts.is_empty());
            assert!(!st.adapters[0].proxy, "claimed adapter must be restored once present again");
            assert!(!st.adapters[1].proxy, "sibling adapter must remain untouched");
        }
        {
            let inner = sup.lock();
            assert_eq!(inner.state, RadioState::Off);
            assert!(inner.rt.vendor_returned);
            assert!(inner.rt.card.is_none());
            assert!(!inner.rt.bind_attempted);
        }
    }
}

#[cfg_attr(test, test)]
fn mt7925_skips_auto_scans_without_auto_connect_networks() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Mt7925);
    h.state().no_auto_saved = true;
    boot(&s, &h, t);
    // Without any auto_connect saved network, MT7925 must never fire periodic 10 s
    // full-band scans that break AWDL transfers every 40 s.
    for sec_off in [25, 45, 75, 115, 165, 225] {
        s.tick(t + sec(sec_off));
    }
    assert!(
        !h.state().ops.iter().any(|o| o.starts_with("scan")),
        "unexpected background scan without auto_connect networks: {:?}",
        h.state().ops
    );
    // Explicit UI Wi-Fi scan still sends a foreground "scan".
    s.dispatch(1, &json!({"do":"wifi-scan"}), t + sec(230));
    s.tick(t + sec(230));
    assert!(
        h.state().ops.iter().any(|o| o == "scan"),
        "manual wifi-scan should send foreground scan: {:?}",
        h.state().ops
    );
}
#[cfg_attr(test, test)]
fn mt7925_background_scan_uses_scan_bg_and_backs_off_after_airdrop_yield() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Mt7925);
    boot(&s, &h, t);
    // Boot queued an initial background scan because "Home" has auto_connect=true;
    // MT7925 must use "scan-bg" so the radio can yield to AirDrop.
    assert!(
        h.state().ops.iter().any(|o| o == "scan-bg"),
        "expected scan-bg on MT7925: {:?}",
        h.state().ops
    );
    h.line("event: scan-interrupted air-drop");
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["scanning"], false);
    h.state().ops.clear();

    // Immediately after an air-drop yield (and while AirDrop traffic keeps last_use
    // fresh), the watchdog must NOT spam another scan on the next ticks.
    s.tick(t + sec(2));
    s.tick(t + sec(25));
    assert!(
        !h.state().ops.iter().any(|o| o.starts_with("scan")),
        "scan re-fired too soon after scan-interrupted: {:?}",
        h.state().ops
    );

    // Keep AirDrop active across the 30 s window via unicast rx stats.
    h.line("rx: 100 frames, 10 awdl, 5 addressed to us");
    s.tick(t + sec(35));
    h.line("rx: 200 frames, 20 awdl, 50 addressed to us");
    s.tick(t + sec(40));
    assert!(
        !h.state().ops.iter().any(|o| o.starts_with("scan")),
        "background scan fired during active AirDrop transfer: {:?}",
        h.state().ops
    );

    // Once quiet for >10 s and past the 30 s delay, a backed-off "scan-bg" is allowed
    // and advances slow_scans so the next automatic scan waits 60 s instead of 30 s.
    s.tick(t + sec(55));
    assert!(
        h.state().ops.iter().any(|o| o == "scan-bg"),
        "expected scan-bg once AirDrop went idle: {:?}",
        h.state().ops
    );
    assert!(
        !h.state().ops.iter().any(|o| o == "scan"),
        "automatic MT7925 scan must never send foreground scan: {:?}",
        h.state().ops
    );
    h.line("event: scan-interrupted air-drop");
    s.tick(t + sec(56));
    h.state().ops.clear();
    // 40 s later is past 30 s but still inside the 60 s backoff window: must not scan.
    s.tick(t + sec(96));
    assert!(
        !h.state().ops.iter().any(|o| o.starts_with("scan")),
        "scan fired before 60 s slow_scan backoff expired: {:?}",
        h.state().ops
    );
    // An explicit connect right after scan-interrupted must not treat the interrupted
    // scan as fresh results; it should trigger a foreground scan.
    s.dispatch(1, &json!({"do":"wifi-connect","ssid":"Home"}), t + sec(97));
    s.tick(t + sec(97));
    assert!(
        h.state().ops.iter().any(|o| o.starts_with("scan ") || o == "scan"),
        "explicit connect after scan-interrupted should run foreground scan: {:?}",
        h.state().ops
    );
}
#[cfg_attr(test, test)]
fn mediatek_default_5ghz_and_auto_wifi_failure_stop() {
    // 1. MT7922 / MT7902 start on a 5 GHz social channel (149 in UNII-3, 44 elsewhere)
    //    instead of getting stranded on 2.4 GHz channel 6, while still honoring pinChannel=6.
    for chip in [ChipKind::Mt792x, ChipKind::Mt7902] {
        let (s, h, t) = setup(
            ServiceConfig {
                country: "CN".into(),
                ..Default::default()
            },
            chip,
        );
        h.state().no_auto_saved = true;
        s.boot();
        s.tick(t);
        assert_eq!(h.state().last_launch.as_ref().unwrap().args[0], "149");
        h.line("ready on channel 149");
        s.tick(t + sec(1));
        assert_eq!(s.snapshot()["channel"], 149);

        // A repeated stall must not silently pin automatic mode to channel 6.
        let start = s.lock().default_start_channel();
        assert_eq!(AwdlChannelPolicy::tx_stall_channel(149, start, 0, true), 0);
        assert_eq!(AwdlChannelPolicy::tx_stall_channel(0, start, 0, false), 149);

        // Explicit pin to channel 6 still works, and unpinning returns to 149.
        s.dispatch(1, &json!({"do":"pin-channel","channel":6}), t + sec(2));
        s.tick(t + sec(2));
        assert_eq!(h.state().last_launch.as_ref().unwrap().args[0], "6");
        h.line("ready on channel 6");
        s.tick(t + sec(3));
        assert_eq!(s.snapshot()["channel"], 6);
        s.dispatch(1, &json!({"do":"pin-channel","channel":0}), t + sec(4));
        s.tick(t + sec(4));
        assert_eq!(h.state().last_launch.as_ref().unwrap().args[0], "149");

        let (s_eu, h_eu, t_eu) = setup(
            ServiceConfig {
                country: "DE".into(),
                ..Default::default()
            },
            chip,
        );
        h_eu.state().no_auto_saved = true;
        s_eu.boot();
        s_eu.tick(t_eu);
        assert_eq!(h_eu.state().last_launch.as_ref().unwrap().args[0], "44");
    }

    // 2. An unconfirmed automatic Wi-Fi station that repeatedly emits `event: wifi failed`
    //    stops hammering the radio after 3 failures (or immediately once wired Ethernet comes up).
    let (s, h, t) = setup(
        ServiceConfig {
            country: "CN".into(),
            ..Default::default()
        },
        ChipKind::Mt792x,
    );
    s.boot();
    s.tick(t);
    h.line("ready on channel 149");
    s.tick(t + sec(1));
    h.line("event: bss 08:9b:4b:12:24:06 161 -31 wpa2-psk 486F6D65");
    h.line("event: scan-done");
    s.tick(t + sec(12));
    assert!(
        h.state()
            .last_launch
            .as_ref()
            .unwrap()
            .args
            .iter()
            .any(|a| a == "--sta-config")
    );
    h.line("ready on channel 149");
    s.tick(t + sec(13));
    for attempt in 1..=2 {
        h.line("event: wifi authenticating");
        h.line("event: wifi failed");
        s.tick(t + sec(13 + attempt * 5));
        assert_eq!(s.snapshot()["ssid"], "Home");
    }
    // Third consecutive failure relaunches without --sta-config so AirDrop is uninterrupted.
    h.line("event: wifi authenticating");
    h.line("event: wifi failed");
    s.tick(t + sec(28));
    assert_eq!(s.snapshot()["ssid"], "");
    assert!(
        !h.state()
            .last_launch
            .as_ref()
            .unwrap()
            .args
            .iter()
            .any(|a| a == "--sta-config")
    );

    // If wired Ethernet comes up after an automatic station launched, the very first failure drops Wi-Fi.
    let (s_w, h_w, t_w) = setup(
        ServiceConfig {
            country: "CN".into(),
            ..Default::default()
        },
        ChipKind::Mt792x,
    );
    h_w.state().current = Some(WlanNetwork {
        ssid: "Home".into(),
        bssid: "08:9b:4b:12:24:06".into(),
        channel: 161,
        security: "WPA2-Personal".into(),
        passphrase: Some("password".into()),
        ..Default::default()
    });
    s_w.boot();
    s_w.tick(t_w);
    h_w.line("ready on channel 149");
    s_w.tick(t_w + sec(1));
    assert!(s_w.snapshot()["stationTapId"].is_string());
    h_w.state().wired = true;
    {
        let mut inner = s_w.lock();
        inner.wifi = "connected".into();
        inner.rt.confirmed = true;
        inner.wifi_state("failed", "link lost", true, t_w + sec(3));
        assert!(inner.rt.net.is_some());
        assert!(!inner.rt.confirmed);
        assert_eq!(inner.rt.auto_wifi_failures, 0);
        inner.wifi_state("authenticating", "", true, t_w + sec(4));
    }
    h_w.line("event: wifi failed");
    s_w.tick(t_w + sec(6));
    assert_eq!(s_w.snapshot()["ssid"], "");
    assert!(s_w.snapshot()["stationTapId"].is_null());
}

pub fn selftest() {
    mediatek_default_5ghz_and_auto_wifi_failure_stop();
    mt7925_skips_auto_scans_without_auto_connect_networks();
    mt7925_background_scan_uses_scan_bg_and_backs_off_after_airdrop_yield();
    ax201_sof_7a70_adaptive_width();
    qca_wcn7850_board_guard_and_multi_adapter_isolation();
    hold_radio_blocks_ondemand_wake_until_released_or_disconnected();
    sleep_and_wake();
    sleep_wipes_the_card();
    awdl_ipv6_is_mended_once();
    late_ipv6_repair_relaunches_once();
    awdl_ipv6_unknown_retries_with_backoff_and_resets_on_ready();
    awdl_ipv6_unknown_stops_after_budget_and_sets_detail();
    awdl_ipv6_off_and_bound_do_not_retry();
    awdl_ipv6_pending_retry_is_cancelled_on_mode_off();
    concurrent();
    demand();
    modes();
    watchdog();
    wifi_statistics_keep_the_connection();
    commands();
    manual_join();
    rtl_fragmented_dma();
    retry_and_cancel();
    control_contract()
}

#[test]
fn category_follows_handoff_and_expires_on_disconnect() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().native_private = true;
    h.state().current = Some(WlanNetwork {
        ssid: "Home".into(),
        bssid: "02:11:22:33:44:55".into(),
        security: "WPA2-Personal".into(),
        passphrase: Some("password".into()),
        channel: 36,
        ..Default::default()
    });
    boot(&s, &h, t);
    assert!(s.snapshot()["wifiCategory"].is_null());
    h.line("event: wifi connected");
    s.tick(t + sec(1));
    let view = s.snapshot()["wifiCategory"].clone();
    assert_eq!(view["mode"], "auto");
    assert_eq!(view["actual"], "private");
    let choose = |mode: &str, ticket: Value| {
        let command = json!({"do":"wifi-category","ticket":ticket,"mode":mode});
        s.handle_command(1, &command)[0]["ok"] == true
    };
    assert!(!choose("public", json!("not-the-current-connection")));
    assert!(choose("public", view["ticket"].clone()));
    s.tick(t + sec(2));
    assert_eq!(s.snapshot()["wifiCategory"]["actual"], "public");
    assert!(choose("auto", view["ticket"].clone()));
    s.tick(t + sec(3));
    assert_eq!(s.snapshot()["wifiCategory"]["actual"], "private");
    s.handle_command(1, &json!({"do":"wifi-disconnect"}));
    assert!(!choose("private", view["ticket"].clone()));
    s.tick(t + sec(4));
    assert_eq!(h.state().categories, vec![true, false, true, false]);
    assert!(s.snapshot()["wifiCategory"].is_null());
}

#[test]
fn category_rechecks_after_tun_profile_reclassification() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().native_private = true;
    h.state().current = Some(WlanNetwork {
        ssid: "Home".into(),
        bssid: "02:11:22:33:44:55".into(),
        security: "WPA2-Personal".into(),
        passphrase: Some("password".into()),
        channel: 36,
        ..Default::default()
    });
    // First write succeeds but Windows changes it back before the next read.
    h.state().category_resets = 2;
    boot(&s, &h, t);
    h.line("event: wifi connected");
    for n in 1..=2 {
        s.tick(t + sec(n));
        assert_eq!(s.snapshot()["wifiCategory"]["actual"], "pending");
    }
    s.tick(t + sec(3));
    assert_eq!(s.snapshot()["wifiCategory"]["actual"], "private");
    // Enforce the retry cap if another policy keeps reverting the profile.
    h.state().category_resets = 4;
    for n in 4..=6 { s.tick(t + sec(n)); }
    assert_eq!(s.snapshot()["wifiCategory"]["actual"], "unavailable");
    s.tick(t + sec(7));
    assert_eq!(h.state().categories.len(), 6);
    let view = s.snapshot()["wifiCategory"].clone();
    let cmd = json!({"do":"wifi-category","ticket":view["ticket"],"mode":"public"});
    assert_eq!(s.handle_command(1, &cmd)[0]["ok"], true);
    s.tick(t + sec(8));
    assert_eq!(s.snapshot()["wifiCategory"]["actual"], "public");
    assert_eq!(h.state().categories.last(), Some(&false));
}

#[test]
fn category_releases_unconfirmed_private_on_disconnect() {
    let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
    h.state().native_private = true;
    h.state().category_resets = 1;
    h.state().current = Some(WlanNetwork {
        ssid: "Home".into(), bssid: "02:11:22:33:44:55".into(),
        security: "WPA2-Personal".into(), passphrase: Some("password".into()),
        channel: 36, ..Default::default()
    });
    boot(&s, &h, t);
    h.line("event: wifi connected");
    s.tick(t + sec(1));
    assert_eq!(s.snapshot()["wifiCategory"]["actual"], "pending");
    s.handle_command(1, &json!({"do":"wifi-disconnect"}));
    s.tick(t + sec(2));
    assert_eq!(h.state().categories, vec![true, false]);
}

#[test]
fn category_retries_failed_reset_with_a_limit() {
    for failures in [1, 4, 10] {
        let (s, h, t) = setup(ServiceConfig::default(), ChipKind::Iwx);
        h.state().native_private = true;
        h.state().current = Some(WlanNetwork {
            ssid: "Home".into(), bssid: "02:11:22:33:44:55".into(),
            security: "WPA2-Personal".into(), passphrase: Some("password".into()),
            channel: 36, ..Default::default()
        });
        boot(&s, &h, t);
        h.line("event: wifi connected");
        s.tick(t + sec(1));
        h.state().reset_failures = failures;
        s.handle_command(1, &json!({"do":"wifi-disconnect"}));
        s.tick(t + sec(2));
        assert!(s.snapshot()["wifiCategory"].is_null());
        let attempts = usize::from((failures + 1).min(5));
        let mut order = vec!["reset-category"; attempts];
        order.push("release");
        h.ordered(&order);
        s.tick(t + sec(3));
        let mut expected = vec![false; attempts + 1];
        expected[0] = true;
        assert_eq!(h.state().categories, expected);
    }
}

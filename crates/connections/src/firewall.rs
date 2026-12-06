//! Firewall view (`docs/design/traffic.md`, section 12): reads the firewall's settings, never
//! changes them. One platform interface, [`read`]:
//! - **Windows**: the Windows Firewall settings in the registry, read-only (`windows-registry`,
//!   owner's approval 2026-12-06; keys are only ever opened with read access, guard test): the
//!   three network types and the rules, local and from group policy. A standard account can
//!   read them; anything refused is reported as needing admin rights. Rule names that point
//!   into a Windows resource file (`@FirewallAPI.dll,-28502`) are not resolved: that needs an
//!   `unsafe` Shell call, so the page shows the program and ports instead.
//! - **Linux**: configuration files only, standard library only: ufw's on/off setting,
//!   firewalld's default zone and its allowed services and ports, whether nftables has a
//!   configuration that starts with the system. ufw's rules and nftables' live rules need admin
//!   rights; the report says so.

use vestige_core::connections::Os;
use vestige_core::firewall::FirewallReport;

/// Reads the firewall settings now. Nothing is saved, logged or sent.
#[must_use]
pub fn read() -> Option<FirewallReport> {
    #[cfg(windows)]
    {
        Some(windows(
            &registry::Live,
            std::env::var("USERPROFILE").ok().as_deref(),
        ))
    }
    #[cfg(target_os = "linux")]
    {
        Some(linux(&|p| std::fs::read_to_string(p).ok(), &|p| {
            std::path::Path::new(p).exists()
        }))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

/// One registry read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
enum Read<T> {
    Value(T),
    Missing,
    /// The key exists but this account may not read it.
    Denied,
}

/// The registry calls the Windows reading needs: read-only by construction.
#[cfg_attr(not(windows), allow(dead_code))]
trait Registry {
    /// A number value (`REG_DWORD`) under `HKEY_LOCAL_MACHINE\{key}`.
    fn number(&self, key: &str, name: &str) -> Read<u32>;
    /// Every text value under `HKEY_LOCAL_MACHINE\{key}`.
    fn texts(&self, key: &str) -> Read<Vec<String>>;
}

#[cfg(windows)]
mod registry {
    use super::Read;

    /// The real registry. Keys are opened with `Key::open` only, which asks for read access.
    pub(super) struct Live;

    fn open(key: &str) -> Read<windows_registry::Key> {
        // HRESULT_FROM_WIN32(ERROR_ACCESS_DENIED)
        const DENIED: i32 = 0x8007_0005_u32.cast_signed();
        match windows_registry::LOCAL_MACHINE.open(key) {
            Ok(k) => Read::Value(k),
            Err(e) if e.code().0 == DENIED => Read::Denied,
            Err(_) => Read::Missing,
        }
    }

    impl super::Registry for Live {
        fn number(&self, key: &str, name: &str) -> Read<u32> {
            match open(key) {
                Read::Value(k) => k.get_u32(name).map_or(Read::Missing, Read::Value),
                Read::Missing => Read::Missing,
                Read::Denied => Read::Denied,
            }
        }

        fn texts(&self, key: &str) -> Read<Vec<String>> {
            match open(key) {
                Read::Value(k) => match k.values() {
                    Ok(values) => Read::Value(
                        values
                            .filter_map(|(_, v)| String::try_from(v).ok())
                            .collect(),
                    ),
                    Err(_) => Read::Denied,
                },
                Read::Missing => Read::Missing,
                Read::Denied => Read::Denied,
            }
        }
    }
}

const LOCAL: &str = r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy";
const POLICY: &str = r"SOFTWARE\Policies\Microsoft\WindowsFirewall";

/// The Windows reading, with the registry passed in so it is tested on every system.
#[cfg_attr(not(windows), allow(dead_code))]
fn windows(reg: &dyn Registry, home: Option<&str>) -> FirewallReport {
    use vestige_core::firewall::{NetworkType, Profile, Tool, parse_windows_rule};
    let mut need_admin = false;
    // Group policy wins over the local setting when it sets a value.
    let mut number = |local: &str, policy: &str, name: &str| -> Option<u32> {
        let mut pick = |key: String| match reg.number(&key, name) {
            Read::Value(v) => Some(v),
            Read::Missing => None,
            Read::Denied => {
                need_admin = true;
                None
            }
        };
        pick(format!(r"{POLICY}\{policy}")).or_else(|| pick(format!(r"{LOCAL}\{local}")))
    };
    let profiles = [
        ("DomainProfile", "DomainProfile", NetworkType::Domain),
        ("StandardProfile", "PrivateProfile", NetworkType::Private),
        ("PublicProfile", "PublicProfile", NetworkType::Public),
    ]
    .into_iter()
    .map(|(local, policy, network)| Profile {
        network,
        enabled: number(local, policy, "EnableFirewall").map(|v| v != 0),
        // Not set: Windows' documented default blocks unrequested incoming connections and
        // allows outgoing ones (docs/design/traffic.md, section 12).
        blocks_inbound: Some(number(local, policy, "DefaultInboundAction").is_none_or(|v| v == 1)),
        blocks_outbound: Some(number(local, policy, "DefaultOutboundAction") == Some(1)),
    })
    .collect();
    let mut rules = Vec::new();
    for key in [
        format!(r"{LOCAL}\FirewallRules"),
        format!(r"{POLICY}\FirewallRules"),
    ] {
        match reg.texts(&key) {
            Read::Value(texts) => rules.extend(texts.iter().filter_map(|t| parse_windows_rule(t))),
            Read::Missing => {}
            Read::Denied => need_admin = true,
        }
    }
    for rule in &mut rules {
        // A pointer into a Windows resource file, not a name; the page shows the program.
        if rule.name.starts_with('@') {
            rule.name.clear();
        }
        if let Some(program) = &rule.program {
            rule.program = Some(crate::mask_home(program, home, Os::Windows));
        }
    }
    FirewallReport {
        os: Os::Windows,
        demo: false,
        tools: vec![Tool::WindowsFirewall],
        profiles,
        rules,
        rules_need_admin: need_admin,
    }
}

/// The Linux reading, with the file access passed in so it is tested on every system.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn linux(read: &dyn Fn(&str) -> Option<String>, exists: &dyn Fn(&str) -> bool) -> FirewallReport {
    use vestige_core::firewall::{
        Tool, parse_firewalld_conf, parse_firewalld_zone, parse_ufw_conf,
    };
    let mut report = FirewallReport {
        os: Os::Linux,
        demo: false,
        tools: Vec::new(),
        profiles: Vec::new(),
        rules: Vec::new(),
        rules_need_admin: false,
    };
    if let Some(conf) = read("/etc/ufw/ufw.conf") {
        report.tools.push(Tool::Ufw {
            enabled: parse_ufw_conf(&conf),
        });
        // /etc/ufw/user.rules is readable by root only.
        report.rules_need_admin = true;
    }
    if let Some(conf) = read("/etc/firewalld/firewalld.conf") {
        // firewalld's own default when the setting is missing.
        let zone = parse_firewalld_conf(&conf).unwrap_or_else(|| "public".to_owned());
        let safe = zone
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if safe {
            let file = read(&format!("/etc/firewalld/zones/{zone}.xml"))
                .or_else(|| read(&format!("/usr/lib/firewalld/zones/{zone}.xml")));
            match file {
                Some(xml) => report.rules.extend(parse_firewalld_zone(&xml)),
                None => report.rules_need_admin = true,
            }
        }
        report.tools.push(Tool::Firewalld {
            default_zone: Some(zone),
        });
    }
    let config = exists("/etc/nftables.conf");
    let starts_with_system = [
        "/etc/systemd/system/multi-user.target.wants/nftables.service",
        "/etc/systemd/system/sysinit.target.wants/nftables.service",
    ]
    .iter()
    .any(|p| exists(p));
    if config || starts_with_system {
        report.tools.push(Tool::Nftables {
            config,
            starts_with_system,
        });
        // The live rule set needs CAP_NET_ADMIN.
        report.rules_need_admin = true;
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use vestige_core::firewall::{State, Tool};

    fn files(list: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |p| {
            list.iter()
                .find(|(name, _)| *name == p)
                .map(|(_, text)| (*text).to_owned())
        }
    }

    #[test]
    fn ufw_on() {
        let r = linux(&files(&[("/etc/ufw/ufw.conf", "ENABLED=yes\n")]), &|_| {
            false
        });
        assert_eq!(
            r.tools,
            vec![Tool::Ufw {
                enabled: Some(true)
            }]
        );
        assert!(r.rules_need_admin);
        assert_eq!(r.summary().state, State::On);
    }

    #[test]
    fn firewalld_zone_rules_and_nftables() {
        let r = linux(
            &files(&[
                ("/etc/firewalld/firewalld.conf", "DefaultZone=home\n"),
                (
                    "/usr/lib/firewalld/zones/home.xml",
                    r#"<zone><service name="ssh"/></zone>"#,
                ),
            ]),
            &|p| p == "/etc/nftables.conf",
        );
        assert_eq!(r.rules.len(), 1);
        assert!(r.tools.contains(&Tool::Firewalld {
            default_zone: Some("home".to_owned())
        }));
        assert!(r.tools.contains(&Tool::Nftables {
            config: true,
            starts_with_system: false
        }));
        assert_eq!(
            r.summary().state,
            State::Unknown,
            "firewalld's running state is not read"
        );
    }

    /// A registry stand-in: `(key, name, value)` numbers, `(key, texts)` rule lists, denied keys.
    struct Fake {
        numbers: Vec<(String, &'static str, u32)>,
        texts: Vec<(String, Vec<String>)>,
        denied: Vec<String>,
    }

    impl Registry for Fake {
        fn number(&self, key: &str, name: &str) -> Read<u32> {
            if self.denied.iter().any(|d| d == key) {
                return Read::Denied;
            }
            self.numbers
                .iter()
                .find(|(k, n, _)| k == key && *n == name)
                .map_or(Read::Missing, |(_, _, v)| Read::Value(*v))
        }
        fn texts(&self, key: &str) -> Read<Vec<String>> {
            if self.denied.iter().any(|d| d == key) {
                return Read::Denied;
            }
            self.texts
                .iter()
                .find(|(k, _)| k == key)
                .map_or(Read::Missing, |(_, t)| Read::Value(t.clone()))
        }
    }

    fn local(profile: &str) -> String {
        format!(r"{LOCAL}\{profile}")
    }

    #[test]
    fn windows_profiles_rules_and_policy() {
        use vestige_core::firewall::NetworkType;
        let reg = Fake {
            numbers: vec![
                (local("DomainProfile"), "EnableFirewall", 1),
                (local("StandardProfile"), "EnableFirewall", 1),
                (local("PublicProfile"), "EnableFirewall", 1),
                // Group policy turns the public network off and blocks outgoing there.
                (format!(r"{POLICY}\PublicProfile"), "EnableFirewall", 0),
                (format!(r"{POLICY}\PublicProfile"), "DefaultOutboundAction", 1),
            ],
            texts: vec![(
                format!(r"{LOCAL}\FirewallRules"),
                vec![
                    r"v2.30|Action=Allow|Active=TRUE|Dir=In|Protocol=6|LPort=8080|App=D:\Profiles\Sample\Apps\demo.exe|Name=Demo server|".to_owned(),
                    r"v2.30|Action=Allow|Active=TRUE|Dir=Out|Name=@FirewallAPI.dll,-28502|".to_owned(),
                    "not a rule".to_owned(),
                ],
            )],
            denied: Vec::new(),
        };
        let r = windows(&reg, Some(r"D:\Profiles\Sample"));
        assert!(!r.rules_need_admin);
        let public = r
            .profiles
            .iter()
            .find(|p| p.network == NetworkType::Public)
            .unwrap();
        assert_eq!(public.enabled, Some(false), "policy wins");
        assert_eq!(public.blocks_outbound, Some(true));
        let private = r
            .profiles
            .iter()
            .find(|p| p.network == NetworkType::Private)
            .unwrap();
        assert_eq!(
            (private.blocks_inbound, private.blocks_outbound),
            (Some(true), Some(false)),
            "Windows defaults"
        );
        assert_eq!(r.rules.len(), 2);
        assert_eq!(
            r.rules[0].program.as_deref(),
            Some(r"%USERPROFILE%\Apps\demo.exe"),
            "home folder masked"
        );
        assert!(
            r.rules[1].name.is_empty(),
            "resource pointers are not shown as names"
        );
        let s = r.summary();
        assert_eq!(
            (s.state, s.off_on_public, s.inbound_allowed),
            (State::Partly, true, 1)
        );
    }

    #[test]
    fn windows_denied_keys_are_said_never_guessed() {
        let reg = Fake {
            numbers: Vec::new(),
            texts: Vec::new(),
            denied: vec![local("DomainProfile"), format!(r"{LOCAL}\FirewallRules")],
        };
        let r = windows(&reg, None);
        assert!(r.rules_need_admin);
        assert!(r.profiles.iter().all(|p| p.enabled.is_none()));
        assert_eq!(r.summary().state, State::Unknown);
    }

    #[test]
    fn nothing_found_and_odd_zone_names() {
        let r = linux(&|_| None, &|_| false);
        assert!(r.tools.is_empty() && !r.rules_need_admin);
        // A zone name that is not a plain name is never used in a path.
        let r = linux(
            &files(&[("/etc/firewalld/firewalld.conf", "DefaultZone=../../x\n")]),
            &|_| false,
        );
        assert!(r.rules.is_empty());
    }
}

/// Live check on the machine running the tests. Ignored by default (CI never runs it): reads
/// the firewall and prints **counts only**, never a rule, program or setting name.
#[cfg(test)]
mod live {
    #[test]
    #[ignore = "reads this computer's real firewall settings; run by hand"]
    fn read_counts_only() {
        let r = super::read().expect("a supported system");
        let s = r.summary();
        println!(
            "profiles {}, rules {}, unnamed {}, inbound allowed {}, needs admin {}, state known {}",
            r.profiles.len(),
            r.rules.len(),
            r.rules.iter().filter(|x| x.name.is_empty()).count(),
            s.inbound_allowed,
            s.rules_need_admin,
            s.state != vestige_core::firewall::State::Unknown,
        );
    }
}

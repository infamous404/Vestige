//! Firewall view (`docs/design/traffic.md`, section 12): reads the firewall's settings, never
//! changes them. One platform interface, [`read`]:
//! - **Windows**: the Windows Firewall settings are in the registry, readable without admin
//!   rights; reading them needs the `windows-registry` crate (waiting for the owner's approval),
//!   so this build says it cannot read them yet.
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
        Some(FirewallReport {
            os: Os::Windows,
            demo: false,
            tools: vec![vestige_core::firewall::Tool::WindowsFirewall],
            profiles: Vec::new(),
            rules: Vec::new(),
            rules_need_admin: false,
            reader_missing: true,
        })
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
        reader_missing: false,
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

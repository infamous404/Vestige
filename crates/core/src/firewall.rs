//! Firewall view on My computer (`docs/design/traffic.md`, section 12): the firewall's state and
//! rules in plain words, read-only. Pure: parsers for what each system writes (Windows Firewall
//! rule strings, ufw, firewalld), and the counts the summary needs. Nothing here reads or
//! changes anything; Vestige never changes a firewall rule.

use serde::{Deserialize, Serialize};

use crate::connections::Os;

/// Windows network types (the firewall has one profile per type).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum NetworkType {
    Domain,
    Private,
    Public,
}

impl NetworkType {
    pub const ALL: [Self; 3] = [Self::Domain, Self::Private, Self::Public];
}

/// One Windows Firewall profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub network: NetworkType,
    pub enabled: Option<bool>,
    /// Incoming connections that no rule allows are blocked (the default).
    pub blocks_inbound: Option<bool>,
    /// Outgoing connections that no rule allows are blocked (rare; the default allows them).
    pub blocks_outbound: Option<bool>,
}

/// One rule, as plain facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub name: String,
    pub active: bool,
    pub allow: bool,
    pub inbound: bool,
    /// "TCP", "UDP", "ICMPv4"... or `None` for any.
    pub protocol: Option<String>,
    /// Local ports as written ("80", "5000-5010", "RPC"); `None` for any.
    pub ports: Option<String>,
    /// The program the rule is for (home folder masked); `None` for any program.
    pub program: Option<String>,
    /// The network types it applies to; empty means all.
    pub networks: Vec<NetworkType>,
}

/// Which firewall tool was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tool {
    WindowsFirewall,
    Ufw {
        enabled: Option<bool>,
    },
    Firewalld {
        default_zone: Option<String>,
    },
    Nftables {
        config: bool,
        starts_with_system: bool,
    },
}

/// What the Firewall tab shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirewallReport {
    pub os: Os,
    pub demo: bool,
    pub tools: Vec<Tool>,
    /// Windows only.
    pub profiles: Vec<Profile>,
    pub rules: Vec<Rule>,
    /// Some rules exist that only an administrator can read (ufw's rules, nftables' live rules).
    pub rules_need_admin: bool,
    /// Windows: the firewall cannot be read yet in this build (the registry reader waits for
    /// the owner's approval of one more part).
    pub reader_missing: bool,
}

/// The overall state, for the summary sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    /// On for every network type (Windows) or an active tool (Linux).
    On,
    /// Off for some network types.
    Partly,
    Off,
    /// Could not tell.
    Unknown,
}

/// Counts for the summary (no name, port or program).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    pub os: Os,
    pub state: State,
    /// Network types where the firewall is off (Windows).
    pub off_on_public: bool,
    /// Active rules that let other devices connect to a program or port.
    pub inbound_allowed: u32,
    pub rules_need_admin: bool,
    pub reader_missing: bool,
}

impl FirewallReport {
    #[must_use]
    pub fn summary(&self) -> Summary {
        let state = if self.reader_missing {
            State::Unknown
        } else if self.os == Os::Windows {
            let on: Vec<Option<bool>> = self.profiles.iter().map(|p| p.enabled).collect();
            if on.is_empty() || on.iter().any(Option::is_none) {
                State::Unknown
            } else if on.iter().all(|&e| e == Some(true)) {
                State::On
            } else if on.iter().all(|&e| e == Some(false)) {
                State::Off
            } else {
                State::Partly
            }
        } else {
            linux_state(&self.tools)
        };
        Summary {
            os: self.os,
            state,
            off_on_public: self
                .profiles
                .iter()
                .any(|p| p.network == NetworkType::Public && p.enabled == Some(false)),
            inbound_allowed: u32::try_from(
                self.rules
                    .iter()
                    .filter(|r| r.active && r.allow && r.inbound)
                    .count(),
            )
            .unwrap_or(u32::MAX),
            rules_need_admin: self.rules_need_admin,
            reader_missing: self.reader_missing,
        }
    }
}

fn linux_state(tools: &[Tool]) -> State {
    let mut known_off = false;
    for t in tools {
        match t {
            Tool::Ufw {
                enabled: Some(true),
            } => return State::On,
            Tool::Nftables {
                config: true,
                starts_with_system: true,
            } => return State::On,
            Tool::Ufw {
                enabled: Some(false),
            } => known_off = true,
            _ => {}
        }
    }
    // firewalld's on/off state needs its running service, which is not read here.
    if known_off && !tools.iter().any(|t| matches!(t, Tool::Firewalld { .. })) {
        State::Off
    } else {
        State::Unknown
    }
}

/// One Windows Firewall rule string, as Windows stores it
/// (`v2.30|Action=Allow|Active=TRUE|Dir=In|Protocol=6|LPort=80|App=...|Name=...|`).
/// `None` if it is not a rule string.
#[must_use]
pub fn parse_windows_rule(text: &str) -> Option<Rule> {
    let mut parts = text.split('|');
    if !parts.next()?.starts_with('v') {
        return None;
    }
    let mut rule = Rule {
        name: String::new(),
        active: false,
        allow: false,
        inbound: false,
        protocol: None,
        ports: None,
        program: None,
        networks: Vec::new(),
    };
    let mut ports: Vec<&str> = Vec::new();
    let mut seen_action = false;
    for part in parts {
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };
        match key {
            "Action" => {
                seen_action = true;
                rule.allow = value.eq_ignore_ascii_case("Allow");
            }
            "Active" => rule.active = value.eq_ignore_ascii_case("TRUE"),
            "Dir" => rule.inbound = value.eq_ignore_ascii_case("In"),
            "Protocol" => {
                rule.protocol = Some(match value {
                    "6" => "TCP".to_owned(),
                    "17" => "UDP".to_owned(),
                    "1" => "ICMPv4".to_owned(),
                    "58" => "ICMPv6".to_owned(),
                    other => other.to_owned(),
                });
            }
            "LPort" | "LPort2_10" => ports.push(value),
            "App" => rule.program = Some(value.to_owned()),
            "Name" => rule.name = value.to_owned(),
            "Profile" => {
                let network = match value {
                    "Domain" => NetworkType::Domain,
                    "Private" => NetworkType::Private,
                    "Public" => NetworkType::Public,
                    _ => continue,
                };
                if !rule.networks.contains(&network) {
                    rule.networks.push(network);
                }
            }
            _ => {}
        }
    }
    if !seen_action {
        return None;
    }
    if !ports.is_empty() {
        rule.ports = Some(ports.join(", "));
    }
    rule.networks.sort();
    Some(rule)
}

/// ufw's own on/off setting (`/etc/ufw/ufw.conf`: `ENABLED=yes`).
#[must_use]
pub fn parse_ufw_conf(text: &str) -> Option<bool> {
    text.lines().find_map(|line| {
        let value = line.trim().strip_prefix("ENABLED=")?;
        match value
            .trim_matches(['"', '\''])
            .to_ascii_lowercase()
            .as_str()
        {
            "yes" => Some(true),
            "no" => Some(false),
            _ => None,
        }
    })
}

/// firewalld's default zone (`/etc/firewalld/firewalld.conf`: `DefaultZone=public`).
#[must_use]
pub fn parse_firewalld_conf(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let value = line.trim().strip_prefix("DefaultZone=")?.trim();
        (!value.is_empty()).then(|| value.to_owned())
    })
}

/// The services and ports a firewalld zone file allows in (`<service name="ssh"/>`,
/// `<port port="8080" protocol="tcp"/>`), as inbound allow rules.
#[must_use]
pub fn parse_firewalld_zone(xml: &str) -> Vec<Rule> {
    let attr = |tag: &str, name: &str| -> Option<String> {
        let start = tag.find(&format!("{name}=\""))? + name.len() + 2;
        let end = tag[start..].find('"')? + start;
        Some(tag[start..end].to_owned())
    };
    xml.split('<')
        .filter_map(|tag| {
            let rule = |name: String, protocol: Option<String>, ports: Option<String>| Rule {
                name,
                active: true,
                allow: true,
                inbound: true,
                protocol,
                ports,
                program: None,
                networks: Vec::new(),
            };
            if tag.starts_with("service ") {
                attr(tag, "name").map(|n| rule(n, None, None))
            } else if tag.starts_with("port ") {
                let port = attr(tag, "port")?;
                let protocol = attr(tag, "protocol").map(|p| p.to_uppercase());
                Some(rule(port.clone(), protocol, Some(port)))
            } else {
                None
            }
        })
        .collect()
}

/// A made-up report for demo mode and screenshots (fake programs, documentation data only).
#[must_use]
pub fn demo_report(os: Os) -> FirewallReport {
    let rule =
        |name: &str, inbound: bool, protocol: &str, ports: Option<&str>, program: Option<&str>| {
            Rule {
                name: name.to_owned(),
                active: true,
                allow: true,
                inbound,
                protocol: Some(protocol.to_owned()),
                ports: ports.map(str::to_owned),
                program: program.map(str::to_owned),
                networks: vec![NetworkType::Private],
            }
        };
    match os {
        Os::Windows => FirewallReport {
            os,
            demo: true,
            tools: vec![Tool::WindowsFirewall],
            profiles: NetworkType::ALL
                .iter()
                .map(|&network| Profile {
                    network,
                    enabled: Some(true),
                    blocks_inbound: Some(true),
                    blocks_outbound: Some(false),
                })
                .collect(),
            rules: vec![
                rule(
                    "Example Game",
                    true,
                    "UDP",
                    Some("27015"),
                    Some(r"C:\Program Files\Example Game\game.exe"),
                ),
                rule(
                    "Example Chat",
                    true,
                    "TCP",
                    None,
                    Some(r"%USERPROFILE%\AppData\Local\Example Chat\chat.exe"),
                ),
                Rule {
                    active: false,
                    ..rule("Example File Sharing", true, "TCP", Some("445"), None)
                },
                rule(
                    "Example Updater",
                    false,
                    "TCP",
                    Some("443"),
                    Some(r"C:\Program Files\Example\updater.exe"),
                ),
            ],
            rules_need_admin: false,
            reader_missing: false,
        },
        Os::Linux => FirewallReport {
            os,
            demo: true,
            tools: vec![
                Tool::Ufw {
                    enabled: Some(true),
                },
                Tool::Nftables {
                    config: true,
                    starts_with_system: false,
                },
            ],
            profiles: Vec::new(),
            rules: Vec::new(),
            rules_need_admin: true,
            reader_missing: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_rule_strings_become_plain_facts() {
        // Made-up rule in Windows' own format.
        let r = parse_windows_rule(
            r"v2.30|Action=Allow|Active=TRUE|Dir=In|Protocol=17|Profile=Private|Profile=Public|LPort=27015|App=C:\Program Files\Example\game.exe|Name=Example Game|",
        )
        .unwrap_or_else(|| panic!("a rule"));
        assert!(r.allow && r.active && r.inbound);
        assert_eq!(r.protocol.as_deref(), Some("UDP"));
        assert_eq!(r.ports.as_deref(), Some("27015"));
        assert_eq!(r.name, "Example Game");
        assert_eq!(r.networks, vec![NetworkType::Private, NetworkType::Public]);
        let block = parse_windows_rule("v2.10|Action=Block|Active=FALSE|Dir=Out|Name=X|")
            .unwrap_or_else(|| panic!("a rule"));
        assert!(!block.allow && !block.active && !block.inbound);
        assert!(block.networks.is_empty() && block.protocol.is_none());
        assert_eq!(parse_windows_rule("not a rule"), None);
        assert_eq!(parse_windows_rule("v2.30|Name=no action|"), None);
    }

    #[test]
    fn ufw_and_firewalld_settings() {
        assert_eq!(
            parse_ufw_conf("# comment\nENABLED=yes\nLOGLEVEL=low\n"),
            Some(true)
        );
        assert_eq!(parse_ufw_conf("ENABLED=\"no\""), Some(false));
        assert_eq!(parse_ufw_conf("LOGLEVEL=low"), None);
        assert_eq!(
            parse_firewalld_conf("# x\nDefaultZone=public\n").as_deref(),
            Some("public")
        );
        let zone = r#"<?xml version="1.0"?><zone><short>Public</short>
  <service name="ssh"/>
  <port port="8080" protocol="tcp"/>
</zone>"#;
        let rules = parse_firewalld_zone(zone);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].name, "ssh");
        assert_eq!(rules[1].ports.as_deref(), Some("8080"));
        assert_eq!(rules[1].protocol.as_deref(), Some("TCP"));
    }

    #[test]
    fn summary_states() {
        let mut w = demo_report(Os::Windows);
        let s = w.summary();
        assert_eq!(s.state, State::On);
        assert_eq!(
            s.inbound_allowed, 2,
            "inactive and outbound rules are not counted"
        );
        w.profiles[2].enabled = Some(false);
        let s = w.summary();
        assert_eq!(s.state, State::Partly);
        assert!(s.off_on_public);
        w.reader_missing = true;
        assert_eq!(w.summary().state, State::Unknown);
        let l = demo_report(Os::Linux);
        assert_eq!(l.summary().state, State::On);
        assert_eq!(
            linux_state(&[Tool::Ufw {
                enabled: Some(false)
            }]),
            State::Off
        );
        assert_eq!(linux_state(&[]), State::Unknown);
    }
}

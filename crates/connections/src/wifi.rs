//! The minimal Wi-Fi card: protection type, encryption, signal bars. Nothing else.
//!
//! One platform interface, [`status`]:
//! - **Windows**: WinRT `NetworkInformation`. The internet connection profile first; if it is
//!   not Wi-Fi (a VPN or a cable carries the internet), the Wi-Fi adapter's own connected
//!   profile from `GetConnectionProfiles`. Of a profile only `IsWlanConnectionProfile`,
//!   `GetNetworkConnectivityLevel` (connected or not), `NetworkSecuritySettings`
//!   (authentication and encryption type) and `GetSignalBars` are read. Safe calls in the
//!   `windows` crate (no `unsafe`), no location consent.
//! - **Linux**: signal only, from `/proc/net/wireless` (standard library). The protection type
//!   would need NetworkManager over D-Bus, a new dependency the owner has not approved.
//!
//! Never read: the network name (SSID), the access point's hardware address (BSSID), the
//! channel, or a location. `ProfileName`, `WlanConnectionProfileDetails` and anything named
//! "Ssid" are not called; a test checks this file for them.

use vestige_core::connections::WifiStatus;

/// The Wi-Fi state now.
#[must_use]
pub fn status() -> WifiStatus {
    #[cfg(windows)]
    {
        windows_impl::status()
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/net/wireless").unwrap_or_default();
        linux_status(&text)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        WifiStatus::Unavailable
    }
}

/// Signal from `/proc/net/wireless` (link quality out of 70, the usual maximum) as 0-5 bars.
/// The interface name in that file is not kept.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn linux_status(text: &str) -> WifiStatus {
    let best = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let (_iface, rest) = line.split_once(':')?;
            let quality: f32 = rest
                .split_whitespace()
                .nth(1)?
                .trim_end_matches('.')
                .parse()
                .ok()?;
            Some(quality)
        })
        .fold(None::<f32>, |acc, q| Some(acc.map_or(q, |a| a.max(q))));
    match best {
        Some(q) if q > 0.0 => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let bars = ((q.min(70.0) * 5.0 / 70.0).round()) as u8;
            WifiStatus::Connected {
                protection: None,
                encryption: None,
                bars: Some(bars),
                internet_elsewhere: false,
            }
        }
        _ => WifiStatus::NotWifi,
    }
}

#[cfg(windows)]
mod windows_impl {
    use vestige_core::connections::{Encryption, Protection, WifiStatus};
    use windows::Networking::Connectivity::{
        ConnectionProfile, NetworkAuthenticationType as Auth, NetworkConnectivityLevel as Level,
        NetworkEncryptionType as Enc, NetworkInformation,
    };

    fn protection(a: Auth) -> Option<Protection> {
        Some(match a {
            Auth::Open80211 => Protection::Open,
            Auth::SharedKey80211 => Protection::Wep,
            Auth::Wpa => Protection::WpaEnterprise,
            Auth::WpaPsk => Protection::WpaPersonal,
            Auth::Rsna => Protection::Wpa2Enterprise,
            Auth::RsnaPsk => Protection::Wpa2Personal,
            Auth::Wpa3 | Auth::Wpa3Enterprise => Protection::Wpa3Enterprise,
            Auth::Wpa3Sae => Protection::Wpa3Personal,
            Auth::Owe => Protection::EnhancedOpen,
            Auth::None | Auth::Unknown => return None,
            _ => Protection::Other,
        })
    }

    fn encryption(e: Enc) -> Option<Encryption> {
        Some(match e {
            Enc::None => Encryption::None,
            Enc::Wep | Enc::Wep40 | Enc::Wep104 => Encryption::Wep,
            Enc::Tkip => Encryption::Tkip,
            Enc::Ccmp => Encryption::Ccmp,
            Enc::Gcmp | Enc::Gcmp256 => Encryption::Gcmp,
            Enc::Unknown => return None,
            _ => Encryption::Other,
        })
    }

    /// A connection profile of a Wi-Fi adapter that is connected now (saved networks that are
    /// not connected report no connectivity at all).
    fn connected_wlan(profile: &ConnectionProfile) -> bool {
        profile.IsWlanConnectionProfile().unwrap_or(false)
            && profile
                .GetNetworkConnectivityLevel()
                .is_ok_and(|level| level != Level::None)
    }

    pub(super) fn status() -> WifiStatus {
        let internet = NetworkInformation::GetInternetConnectionProfile().ok();
        if let Some(profile) = internet.as_ref().filter(|p| connected_wlan(p)) {
            return read(profile, false);
        }
        // The internet may go through another connection (a VPN reports itself as the
        // internet connection; so does a cable): look at the Wi-Fi adapter's own connection.
        let Ok(profiles) = NetworkInformation::GetConnectionProfiles() else {
            return WifiStatus::Unavailable;
        };
        let wifi = profiles.into_iter().find(connected_wlan);
        match wifi {
            Some(profile) => read(&profile, internet.is_some()),
            None => WifiStatus::NotWifi,
        }
    }

    fn read(profile: &ConnectionProfile, internet_elsewhere: bool) -> WifiStatus {
        let security = profile.NetworkSecuritySettings().ok();
        WifiStatus::Connected {
            protection: security
                .as_ref()
                .and_then(|s| s.NetworkAuthenticationType().ok())
                .and_then(protection),
            encryption: security
                .as_ref()
                .and_then(|s| s.NetworkEncryptionType().ok())
                .and_then(encryption),
            bars: profile
                .GetSignalBars()
                .ok()
                .and_then(|r| r.Value().ok())
                .map(|b| b.min(5)),
            internet_elsewhere,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_signal_only() {
        let text =
            "Inter-| sta-|   Quality        |   Discarded packets               | Missed | WE
 face | tus | link level noise |  nwid  crypt   frag  retry   misc | beacon | 22
 wlan0: 0000   56.  -54.  -256        0      0      0      0      0        0
";
        assert_eq!(
            linux_status(text),
            WifiStatus::Connected {
                protection: None,
                encryption: None,
                bars: Some(4),
                internet_elsewhere: false,
            }
        );
        let header_only = text.lines().take(2).collect::<Vec<_>>().join("\n");
        assert_eq!(linux_status(&header_only), WifiStatus::NotWifi);
        assert_eq!(linux_status(""), WifiStatus::NotWifi);
    }

    /// The network name, hardware address, channel and location are never read.
    #[test]
    fn never_reads_name_address_channel_or_location() {
        let source = include_str!("wifi.rs");
        let code: String = source
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        let banned = [
            concat!("Profile", "Name"),
            concat!("WlanConnection", "ProfileDetails"),
            concat!("Ss", "id"),
            concat!("Bss", "id"),
            concat!("Channel", "CenterFrequency"),
            concat!("Geo", "locator"),
            concat!("Geo", "location"),
        ];
        for word in banned {
            assert!(!code.contains(word), "{word} must not be used");
        }
    }
}

/// Live check on the machine running the tests. Ignored by default (CI never runs it): it
/// prints only whether each field could be read, never the values.
#[cfg(test)]
mod live {
    use vestige_core::connections::WifiStatus;

    #[test]
    #[ignore = "reads this computer's Wi-Fi state; run by hand"]
    fn live_wifi_fields_readable_only() {
        match super::status() {
            WifiStatus::Connected {
                protection,
                encryption,
                bars,
                internet_elsewhere,
            } => println!(
                "wifi: connected; protection readable {}, encryption readable {}, bars readable {}, internet through another connection {internet_elsewhere}",
                protection.is_some(),
                encryption.is_some(),
                bars.is_some()
            ),
            WifiStatus::NotWifi => println!("wifi: internet not through Wi-Fi"),
            WifiStatus::Unavailable => println!("wifi: unavailable"),
        }
    }
}

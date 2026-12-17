use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub name: String,
    pub ssid: String,
    pub connection_type: String,
    pub icon: String,
    pub ip_address: String,
    pub mac_address: String,
    pub signal_strength: u8,
    pub security_type: WiFiSecurityType,
    pub is_connected: bool,
}

impl Default for NetworkInfo {
    fn default() -> Self {
        Self {
            name: String::from("Unknown"),
            ssid: String::from("Unknown"),
            connection_type: String::from("Unknown"),
            icon: String::from("network-offline-symbolic"), // icono por defecto
            ip_address: String::from("0.0.0.0"),
            mac_address: String::from("00:00:00:00:00:00"),
            signal_strength: 0,
            security_type: WiFiSecurityType::None,
            is_connected: false,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "kebab-case")]
pub enum WiFiSecurityType {
    None,
    Wep,
    WpaPsk,
    WpaEap,
    Wpa2Psk,
    Wpa3Psk,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct WiFiNetwork {
    pub ssid: String,
    pub signal_strength: u8,
    pub icon: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct WiFiConnectionConfig {
    pub ssid: String,
    #[serde(default)]
    pub password: Option<String>,
    pub security_type: WiFiSecurityType,
    #[serde(default)]
    pub username: Option<String>,
    /// Marca la red como oculta (`802-11-wireless.hidden`). Sin esto,
    /// NetworkManager no sondea un SSID que no se difunde, así que una red
    /// oculta ausente del escaneo falla al conectar. Ausente o `false` = red
    /// que difunde su SSID (el comportamiento de siempre).
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "kebab-case")]
pub enum VpnType {
    OpenVpn,
    WireGuard,
    L2tp,
    Pptp,
    Sstp,
    Ikev2,
    Fortisslvpn,
    OpenConnect,
    Generic,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VpnProfile {
    pub id: String,
    pub uuid: String,
    pub vpn_type: VpnType,
    pub interface_name: Option<String>,
    pub autoconnect: bool,
    pub editable: bool,
    pub last_error: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum VpnConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
    Failed,
    Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct VpnStatus {
    pub state: VpnConnectionState,
    pub active_profile_id: Option<String>,
    pub active_profile_uuid: Option<String>,
    pub active_profile_name: Option<String>,
    pub ip_address: Option<String>,
    pub gateway: Option<String>,
    pub since_unix_ms: Option<u64>,
    /// La interfaz por donde sale el túnel: sdwan0, tailscale0, wg0…
    pub interface: Option<String>,
    /// La levantó su propia aplicación y no NetworkManager, así que se puede
    /// mostrar pero no conectar ni desconectar desde acá: hacerlo pelearía con
    /// el programa que la administra.
    pub managed_externally: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VpnEventPayload {
    pub status: VpnStatus,
    pub profile: Option<VpnProfile>,
    pub reason: Option<String>,
}

impl Default for VpnStatus {
    fn default() -> Self {
        Self {
            state: VpnConnectionState::Disconnected,
            active_profile_id: None,
            active_profile_uuid: None,
            active_profile_name: None,
            ip_address: None,
            gateway: None,
            since_unix_ms: None,
            interface: None,
            managed_externally: false,
        }
    }
}

#[derive(Deserialize, Clone)]
pub struct VpnCreateConfig {
    pub id: String,
    pub vpn_type: VpnType,
    #[serde(default)]
    pub autoconnect: Option<bool>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub gateway: Option<String>,
    #[serde(default)]
    pub ca_cert_path: Option<String>,
    #[serde(default)]
    pub user_cert_path: Option<String>,
    #[serde(default)]
    pub private_key_path: Option<String>,
    #[serde(default)]
    pub private_key_password: Option<String>,
    #[serde(default)]
    pub settings: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub secrets: Option<std::collections::HashMap<String, String>>,
}

#[derive(Deserialize, Clone)]
pub struct VpnUpdateConfig {
    pub uuid: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub autoconnect: Option<bool>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub gateway: Option<String>,
    #[serde(default)]
    pub ca_cert_path: Option<String>,
    #[serde(default)]
    pub user_cert_path: Option<String>,
    #[serde(default)]
    pub private_key_path: Option<String>,
    #[serde(default)]
    pub private_key_password: Option<String>,
    #[serde(default)]
    pub settings: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub secrets: Option<std::collections::HashMap<String, String>>,
}

/// Network statistics for bandwidth monitoring
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NetworkStats {
    /// Current download speed in bytes per second
    pub download_speed: u64,
    /// Current upload speed in bytes per second
    pub upload_speed: u64,
    /// Total bytes downloaded since connection
    pub total_downloaded: u64,
    /// Total bytes uploaded since connection
    pub total_uploaded: u64,
    /// Connection duration in seconds
    pub connection_duration: u64,
    /// Network interface name
    pub interface: String,
}

/// Bandwidth data point for historical tracking
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BandwidthPoint {
    /// Timestamp in seconds since epoch
    pub timestamp: u64,
    /// Download speed in bytes per second
    pub download_speed: u64,
    /// Upload speed in bytes per second
    pub upload_speed: u64,
}

// Removed duplicate init function

#[derive(Clone, Debug)]
pub struct VSKNetworkManager<'a, R: Runtime> {
    pub connection: zbus::blocking::Connection,
    pub proxy: zbus::blocking::fdo::PropertiesProxy<'a>,
    pub app: AppHandle<R>,
}

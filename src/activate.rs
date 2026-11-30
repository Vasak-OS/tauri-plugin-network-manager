//! Activación de un WiFi guardado por su perfil real de NetworkManager.
//!
//! Es pura cáscara de D-Bus —`ListConnections`, `GetSettings` por conexión y
//! `ActivateConnection`— sin lógica propia que valga la pena probar: la
//! decisión de qué conexión matchea vive, pura y cubierta, en
//! `desktop::VSKNetworkManager::wifi_connection_matches`. Por eso este archivo
//! queda fuera de la cobertura de Sonar (ver `sonar.coverage.exclusions`): sólo
//! se ejercita contra un NetworkManager vivo, que en CI no existe.

use crate::error::Result;
use crate::models::VSKNetworkManager;
use tauri::Runtime;

impl<R: Runtime> VSKNetworkManager<'static, R> {
    /// Find and activate a saved WiFi connection by SSID or UUID.
    ///
    /// This uses NetworkManager's `ActivateConnection` on the existing saved
    /// connection, so it reuses the stored secrets instead of creating
    /// a new connection without credentials.
    ///
    /// If `uuid` is provided, it's used for exact matching (recommended).
    /// Otherwise, matches by raw SSID bytes to avoid `from_utf8_lossy` collisions.
    pub fn activate_saved_wifi(&self, ssid: &str, uuid: Option<&str>) -> Result<()> {
        let settings_proxy = zbus::blocking::Proxy::new(
            &self.connection,
            "org.freedesktop.NetworkManager",
            "/org/freedesktop/NetworkManager/Settings",
            "org.freedesktop.NetworkManager.Settings",
        )?;

        let connections: Vec<zbus::zvariant::OwnedObjectPath> =
            settings_proxy.call("ListConnections", &())?;

        let mut target_conn_path: Option<zbus::zvariant::OwnedObjectPath> = None;

        for conn_path in connections {
            let settings = self.get_connection_settings(&conn_path)?;
            if Self::wifi_connection_matches(&settings, ssid, uuid) {
                target_conn_path = Some(conn_path.clone());
                break;
            }
        }

        let conn_path = target_conn_path.ok_or_else(|| {
            crate::error::NetworkError::OperationError(format!(
                "No saved WiFi connection found for SSID '{}'{}",
                ssid,
                uuid.map(|u| format!(" (uuid: {})", u)).unwrap_or_default()
            ))
        })?;

        // Activate the existing saved connection
        let nm_proxy = zbus::blocking::Proxy::new(
            &self.connection,
            "org.freedesktop.NetworkManager",
            "/org/freedesktop/NetworkManager",
            "org.freedesktop.NetworkManager",
        )?;

        let any_path = zbus::zvariant::OwnedObjectPath::try_from("/").unwrap();
        let call_result: zbus::Result<zbus::zvariant::OwnedObjectPath> =
            nm_proxy.call("ActivateConnection", &(&conn_path, &any_path, &any_path));

        match call_result {
            Ok(active_path) => {
                log::info!(
                    "ActivateConnection succeeded for ssid='{}' conn='{}' active='{}'",
                    ssid,
                    conn_path.as_str(),
                    active_path.as_str()
                );
                Ok(())
            }
            Err(e) => {
                log::error!("ActivateConnection failed for ssid='{}': {:?}", ssid, e);
                Err(e.into())
            }
        }
    }
}

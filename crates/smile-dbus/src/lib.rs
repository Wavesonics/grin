//! D-Bus integration with the Smile GNOME Shell extension. No UI dependencies.
//!
//! The bus name, object path, interface, and signal names are the contract with
//! the extension and must not change.

use std::collections::HashMap;
use zbus::zvariant::OwnedValue;
use zbus::{Connection, Proxy, connection, interface, object_server::SignalEmitter};

/// Application ID, also used as the D-Bus bus name and interface name.
pub const APP_ID: &str = "com.darkrockstudios.apps.smile";
pub const DBUS_SERVICE_NAME: &str = APP_ID;
pub const DBUS_SERVICE_PATH: &str = "/com/darkrockstudios/apps/smile/actions";

/// UUID of the Smile GNOME Shell extension that performs the paste.
pub const GNOME_EXTENSION_UUID: &str = "smile-extension@mijorus.it";

type Result<T> = zbus::Result<T>;

/// Exports the signal definitions on the bus. Signals are emitted by
/// [`Session::notify_copied`].
struct SmileInterface;

#[interface(name = "com.darkrockstudios.apps.smile")]
impl SmileInterface {
    #[zbus(signal)]
    async fn copied_emoji(emitter: &SignalEmitter<'_>, msg: &str) -> Result<()>;

    #[zbus(signal)]
    async fn copied_emoji_broadcast(emitter: &SignalEmitter<'_>, msg: &str) -> Result<()>;
}

/// A session-bus connection used to tell the extension about copied emojis.
#[derive(Debug, Clone)]
pub struct Session {
    connection: Connection,
    extension_installed: bool,
}

impl Session {
    /// Connect to the session bus, owning [`DBUS_SERVICE_NAME`] and exporting
    /// the Smile interface so the extension sees signals from the well-known
    /// name.
    ///
    /// If the name is already taken (another Smile instance), falls back to a
    /// plain session connection, which can still emit signals.
    pub async fn open() -> Result<Self> {
        let owned = connection::Builder::session()?
            .name(DBUS_SERVICE_NAME)?
            .serve_at(DBUS_SERVICE_PATH, SmileInterface)?
            .build()
            .await;

        let connection = match owned {
            Ok(connection) => connection,
            Err(e) => {
                eprintln!("could not own {DBUS_SERVICE_NAME} on the session bus: {e}");
                Connection::session().await?
            }
        };
        let extension_installed = extension_installed(&connection).await;

        Ok(Self {
            connection,
            extension_installed,
        })
    }

    /// Tell the extension (or, without it, any listener) that `emoji` was
    /// copied and should be pasted.
    pub async fn notify_copied(&self, emoji: &str) -> Result<()> {
        let signal = if self.extension_installed {
            "CopiedEmoji"
        } else {
            "CopiedEmojiBroadcast"
        };
        self.connection
            .emit_signal(
                None::<&str>,
                DBUS_SERVICE_PATH,
                DBUS_SERVICE_NAME,
                signal,
                &(emoji,),
            )
            .await
    }
}

/// Whether the Smile GNOME Shell extension is installed.
///
/// `false` when GNOME Shell's extension API is unreachable (non-GNOME desktop,
/// or a sandbox that does not allow it).
async fn extension_installed(connection: &Connection) -> bool {
    async fn list(connection: &Connection) -> Result<HashMap<String, HashMap<String, OwnedValue>>> {
        let proxy = Proxy::new(
            connection,
            "org.gnome.Shell.Extensions",
            "/org/gnome/Shell/Extensions",
            "org.gnome.Shell.Extensions",
        )
        .await?;
        // Reply signature: a{sa{sv}} (extension UUID -> metadata)
        proxy.call("ListExtensions", &()).await
    }

    match list(connection).await {
        Ok(extensions) => extensions.contains_key(GNOME_EXTENSION_UUID),
        Err(e) => {
            eprintln!("could not list GNOME Shell extensions: {e}");
            false
        }
    }
}

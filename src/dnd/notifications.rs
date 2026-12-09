use std::{
    env, fs,
    path::PathBuf,
    process::Command,
    time::{Duration, SystemTime},
};

use futures_util::StreamExt;
use zbus::{
    Connection, MatchRule, MessageStream, connection,
    fdo::{DBusProxy, PropertiesProxy},
    message::Type as MessageType,
    names::OwnedUniqueName,
    proxy::CacheProperties,
};

use crate::service_owner::{ServiceOwner, watch_properties};

use super::{DndAdapter, DndSnapshot, format_until_iso8601, parse_plasmanotifyrc_until};

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const INTERFACE: &str = "org.freedesktop.Notifications";

pub(crate) struct PlasmaNotifications {
    connection: Connection,
    owner_changes: ServiceOwner,
    property_changes: MessageStream,
    config_changes: MessageStream,
}

impl PlasmaNotifications {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        let connection = connection::Builder::session()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;

        // Subscribe before the first snapshot to catch service and property changes during startup.
        let owner_changes = ServiceOwner::watch(&connection, SERVICE).await?;
        let property_changes = watch_properties(&connection, SERVICE, PATH, INTERFACE).await?;
        let config_rule = MatchRule::builder()
            .msg_type(MessageType::Signal)
            .interface("org.kde.kconfig.notify")?
            .member("ConfigChanged")?
            .path("/plasmanotifyrc")?
            .build();
        let config_changes =
            MessageStream::for_match_rule(config_rule, &connection, Some(16)).await?;

        Ok(Self {
            connection,
            owner_changes,
            property_changes,
            config_changes,
        })
    }

    async fn owner(&self) -> zbus::Result<Option<OwnedUniqueName>> {
        let bus = DBusProxy::new(&self.connection).await?;
        match bus.get_name_owner(SERVICE.try_into()?).await {
            Ok(owner) => Ok(Some(owner)),
            Err(zbus::fdo::Error::NameHasNoOwner(_)) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

fn plasmanotifyrc_path() -> Option<PathBuf> {
    if let Some(xdg) = env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(xdg).join("plasmanotifyrc"));
    }
    env::var_os("HOME").map(|home| PathBuf::from(home).join(".config/plasmanotifyrc"))
}

fn read_manual_until() -> Option<SystemTime> {
    let path = plasmanotifyrc_path()?;
    let contents = fs::read_to_string(path).ok()?;
    parse_plasmanotifyrc_until(&contents)
}

impl DndAdapter for PlasmaNotifications {
    type Owner = OwnedUniqueName;

    async fn snapshot(&mut self) -> zbus::Result<Option<(Self::Owner, DndSnapshot)>> {
        let Some(owner) = self.owner().await? else {
            return Ok(None);
        };
        let proxy = PropertiesProxy::builder(&self.connection)
            .destination(owner.clone())?
            .path(PATH)?
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        let Some(value) = self
            .owner_changes
            .while_owned(
                owner.as_str(),
                proxy.get(INTERFACE.try_into()?, "Inhibited"),
            )
            .await
        else {
            return Ok(None);
        };
        let inhibited = match value {
            Ok(owned) => bool::try_from(owned).unwrap_or(false),
            Err(zbus::fdo::Error::InvalidArgs(_)) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let manual_until = read_manual_until();
        Ok(Some((
            owner,
            DndSnapshot {
                inhibited,
                manual_until,
            },
        )))
    }

    async fn changed(&mut self) -> bool {
        tokio::select! {
            changed = self.owner_changes.changed() => changed,
            change = self.property_changes.next() => matches!(change, Some(Ok(_))),
            change = self.config_changes.next() => matches!(change, Some(Ok(_))),
        }
    }

    async fn set_manual_until(&mut self, until: Option<SystemTime>) -> bool {
        let formatted = until.map(format_until_iso8601);
        tokio::task::spawn_blocking(move || {
            let mut cmd = Command::new("kwriteconfig6");
            cmd.args([
                "--file",
                "plasmanotifyrc",
                "--group",
                "DoNotDisturb",
                "--key",
                "Until",
            ]);
            if let Some(ref ts) = formatted {
                cmd.arg(ts);
            } else {
                cmd.arg("--delete");
            }
            cmd.arg("--notify");
            cmd.status().is_ok_and(|s| s.success())
        })
        .await
        .unwrap_or(false)
    }
}

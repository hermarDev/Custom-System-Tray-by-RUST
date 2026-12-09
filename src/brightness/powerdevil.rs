use std::time::Duration;

use futures_util::StreamExt;
use zbus::{
    Connection, MatchRule, MessageStream, Proxy, connection,
    fdo::{DBusProxy, PropertiesProxy},
    message::Type,
    names::UniqueName,
    proxy::CacheProperties,
};

use crate::service_owner::ServiceOwner;

use super::{Display, ScreenBrightness};

const SERVICE: &str = "org.kde.ScreenBrightness";
const MANAGER_PATH: &str = "/org/kde/ScreenBrightness";
const DISPLAY_INTERFACE: &str = "org.kde.ScreenBrightness.Display";
const SUPPRESS_INDICATOR: u32 = 1;

pub(crate) struct PowerDevil {
    connection: Connection,
    owner_changes: ServiceOwner,
    manager_signals: MessageStream,
}

impl PowerDevil {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        let connection = connection::Builder::session()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;

        // Subscribe before reading the first snapshot, including when PowerDevil is absent.
        let owner_changes = ServiceOwner::watch(&connection, SERVICE).await?;
        let manager_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SERVICE)?
            .path(MANAGER_PATH)?
            .build();
        let manager_signals =
            MessageStream::for_match_rule(manager_rule, &connection, None).await?;
        Ok(Self {
            connection,
            owner_changes,
            manager_signals,
        })
    }

    async fn properties(
        connection: &Connection,
        owner: &UniqueName<'_>,
        path: String,
    ) -> Option<PropertiesProxy<'static>> {
        PropertiesProxy::builder(connection)
            .destination(owner.to_owned())
            .ok()?
            .path(path)
            .ok()?
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .ok()
    }

    async fn read_display(
        connection: &Connection,
        owner: &UniqueName<'_>,
        name: &str,
    ) -> Option<Display> {
        let proxy = Self::properties(connection, owner, display_path(name)?).await?;
        let properties = proxy
            .get_all(DISPLAY_INTERFACE.try_into().ok()?)
            .await
            .ok()?;
        Some(Display {
            // PowerDevil can reuse a display name after a restart.
            id: format!("{owner}/{name}"),
            label: <&str>::try_from(properties.get("Label")?).ok()?.to_owned(),
            is_internal: bool::try_from(properties.get("IsInternal")?).ok()?,
            brightness: i32::try_from(properties.get("Brightness")?).ok()?,
            maximum: i32::try_from(properties.get("MaxBrightness")?).ok()?,
        })
    }

    async fn owner(&self) -> Option<UniqueName<'static>> {
        let bus = DBusProxy::new(&self.connection).await.ok()?;
        let owner = bus
            .get_name_owner(SERVICE.try_into().ok()?)
            .await
            .ok()?
            .into_inner();
        Some(owner)
    }

    async fn read_displays(
        connection: &Connection,
        owner: &UniqueName<'_>,
    ) -> Option<Vec<Display>> {
        let manager = Self::properties(connection, owner, MANAGER_PATH.into()).await?;
        let names = manager
            .get(SERVICE.try_into().ok()?, "DisplaysDBusNames")
            .await
            .ok()?;
        let mut displays = Vec::new();
        for name in Vec::<String>::try_from(names).ok()? {
            displays.extend(Self::read_display(connection, owner, &name).await);
        }
        Some(displays)
    }

    async fn write_display(
        connection: &Connection,
        owner: UniqueName<'_>,
        name: &str,
        brightness: i32,
        flags: u32,
    ) -> Option<()> {
        let proxy = Proxy::new(connection, owner, display_path(name)?, DISPLAY_INTERFACE)
            .await
            .ok()?;
        proxy.call("SetBrightness", &(brightness, flags)).await.ok()
    }
}

impl ScreenBrightness for PowerDevil {
    async fn snapshot(&mut self) -> Vec<Display> {
        let Some(owner) = self.owner().await else {
            return Vec::new();
        };
        self.owner_changes
            .while_owned(
                owner.as_str(),
                Self::read_displays(&self.connection, &owner),
            )
            .await
            .flatten()
            .unwrap_or_default()
    }

    async fn changed(&mut self) -> bool {
        loop {
            tokio::select! {
                biased;
                changed = self.owner_changes.changed() => return changed,
                signal = self.manager_signals.next() => {
                    let Some(Ok(signal)) = signal else { return false };
                    let header = signal.header();
                    if matches!(
                        (header.interface().map(|interface| interface.as_str()),
                         header.member().map(|member| member.as_str())),
                        (Some(SERVICE), Some("DisplayAdded" | "DisplayRemoved" | "BrightnessChanged" | "BrightnessRangeChanged"))
                        | (Some("org.freedesktop.DBus.Properties"), Some("PropertiesChanged"))
                    ) {
                        return true;
                    }
                }
            }
        }
    }

    async fn set_brightness(&mut self, id: &str, brightness: i32, show_indicator: bool) -> bool {
        let flags = if show_indicator {
            0
        } else {
            SUPPRESS_INDICATOR
        };
        let Some((owner, name)) = id.split_once('/') else {
            return false;
        };
        let Ok(owner) = UniqueName::try_from(owner) else {
            return false;
        };
        self.owner_changes
            .while_owned(
                owner.as_str(),
                Self::write_display(&self.connection, owner.clone(), name, brightness, flags),
            )
            .await
            .flatten()
            .is_some()
    }
}

fn display_path(name: &str) -> Option<String> {
    (!name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'))
    .then(|| format!("{MANAGER_PATH}/{name}"))
}

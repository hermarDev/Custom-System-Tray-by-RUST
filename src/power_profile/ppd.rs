use std::time::Duration;

use futures_util::StreamExt;
use zbus::{
    Connection, MatchRule, MessageStream, connection,
    fdo::{DBusProxy, PropertiesProxy},
    message::Type,
    proxy::CacheProperties,
    zvariant::Value,
};

use super::{PowerProfiles, Profile, Properties};

const SERVICE: &str = "org.freedesktop.UPower.PowerProfiles";
const PATH: &str = "/org/freedesktop/UPower/PowerProfiles";

pub(crate) struct PowerProfilesDaemon {
    connection: Connection,
    owner_changes: MessageStream,
    property_changes: MessageStream,
    properties: Option<PropertiesProxy<'static>>,
}

impl PowerProfilesDaemon {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        let connection = connection::Builder::system()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;

        let owner_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.DBus")?
            .path("/org/freedesktop/DBus")?
            .interface("org.freedesktop.DBus")?
            .member("NameOwnerChanged")?
            .add_arg(SERVICE)?
            .build();
        let property_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SERVICE)?
            .path(PATH)?
            .interface("org.freedesktop.DBus.Properties")?
            .member("PropertiesChanged")?
            .add_arg(SERVICE)?
            .build();

        // Subscribe before GetAll so a daemon appearing during startup is observed.
        let owner_changes = MessageStream::for_match_rule(owner_rule, &connection, None).await?;
        let property_changes =
            MessageStream::for_match_rule(property_rule, &connection, None).await?;
        Ok(Self {
            connection,
            owner_changes,
            property_changes,
            properties: None,
        })
    }
}

impl PowerProfiles for PowerProfilesDaemon {
    async fn snapshot(&mut self) -> Option<Properties> {
        self.properties = None;
        let bus = DBusProxy::new(&self.connection).await.ok()?;
        let owner = bus.get_name_owner(SERVICE.try_into().ok()?).await.ok()?;
        let proxy = PropertiesProxy::builder(&self.connection)
            .destination(owner)
            .ok()?
            .path(PATH)
            .ok()?
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .ok()?;

        // Refresh invalidated properties, and pin commands to the daemon we read.
        let properties = proxy.get_all(SERVICE.try_into().ok()?).await.ok()?;
        self.properties = Some(proxy);
        Some(properties)
    }

    async fn changed(&mut self) -> bool {
        tokio::select! {
            change = self.owner_changes.next() => matches!(change, Some(Ok(_))),
            change = self.property_changes.next() => matches!(change, Some(Ok(_))),
        }
    }

    async fn set_active_profile(&mut self, profile: Profile) {
        if let Some(proxy) = &self.properties {
            let _ = proxy
                .set(
                    SERVICE.try_into().expect("valid Power Profiles interface"),
                    "ActiveProfile",
                    Value::from(profile.name()),
                )
                .await;
        }
    }
}

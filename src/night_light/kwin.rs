use std::time::Duration;

use futures_util::StreamExt;
use zbus::{
    Connection, MatchRule, MessageStream, connection,
    fdo::{DBusProxy, PropertiesProxy},
    message::Type,
    names::OwnedUniqueName,
    proxy::CacheProperties,
};

use crate::service_owner::ServiceOwner;

use super::{NightLightAdapter, Properties};

const SERVICE: &str = "org.kde.KWin.NightLight";
const PATH: &str = "/org/kde/KWin/NightLight";

pub(crate) struct KWinNightLight {
    connection: Connection,
    owner_changes: ServiceOwner,
    property_changes: MessageStream,
}

impl KWinNightLight {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        // A separate D-Bus sender lets KWin release any remaining cookies on disconnect.
        let connection = connection::Builder::session()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;

        // Subscribe before the first snapshot to catch service and property changes during startup.
        let owner_changes = ServiceOwner::watch(&connection, SERVICE).await?;
        let property_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SERVICE)?
            .path(PATH)?
            .interface("org.freedesktop.DBus.Properties")?
            .member("PropertiesChanged")?
            .add_arg(SERVICE)?
            .build();
        let property_changes =
            MessageStream::for_match_rule(property_rule, &connection, None).await?;

        Ok(Self {
            connection,
            owner_changes,
            property_changes,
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

impl NightLightAdapter for KWinNightLight {
    type Owner = OwnedUniqueName;

    async fn snapshot(&mut self) -> zbus::Result<Option<(Self::Owner, Properties)>> {
        let Some(owner) = self.owner().await? else {
            return Ok(None);
        };
        let proxy = PropertiesProxy::builder(&self.connection)
            .destination(owner.clone())?
            .path(PATH)?
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        let properties = self
            .owner_changes
            .while_owned(owner.as_str(), proxy.get_all(SERVICE.try_into()?))
            .await
            .transpose()?;
        Ok(properties.map(|properties| (owner, properties)))
    }

    async fn changed(&mut self) -> bool {
        tokio::select! {
            changed = self.owner_changes.changed() => changed,
            change = self.property_changes.next() => matches!(change, Some(Ok(_))),
        }
    }

    async fn inhibit(&mut self, owner: &Self::Owner) -> Option<u32> {
        // On loss, disconnect and let KWin release any cookie it granted mid-call.
        self.owner_changes
            .while_owned(
                owner.as_str(),
                self.connection.call_method(
                    Some(owner.clone()),
                    PATH,
                    Some(SERVICE),
                    "inhibit",
                    &(),
                ),
            )
            .await?
            .ok()?
            .body()
            .deserialize()
            .ok()
    }

    async fn uninhibit(&mut self, owner: &Self::Owner, cookie: u32) -> bool {
        if self.owner().await.ok().flatten().as_ref() != Some(owner) {
            // Disconnect so the former owner drops any remaining cookie for this sender.
            return false;
        }
        let arguments = (cookie,);
        matches!(
            self.owner_changes
                .while_owned(
                    owner.as_str(),
                    self.connection.call_method(
                        Some(owner.clone()),
                        PATH,
                        Some(SERVICE),
                        "uninhibit",
                        &arguments,
                    ),
                )
                .await,
            Some(Ok(_))
        )
    }
}

use std::time::Duration;

use futures_util::StreamExt;
use zbus::{
    Connection, MatchRule, MessageStream, connection,
    fdo::{DBusProxy, PropertiesProxy},
    message::Type,
    names::OwnedUniqueName,
    proxy::CacheProperties,
};

use super::{NightLightAdapter, Properties};

const SERVICE: &str = "org.kde.KWin.NightLight";
const PATH: &str = "/org/kde/KWin/NightLight";

pub(crate) struct KWinNightLight {
    connection: Connection,
    owner_changes: MessageStream,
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
        let owner_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.DBus")?
            .path("/org/freedesktop/DBus")?
            .interface("org.freedesktop.DBus")?
            .member("NameOwnerChanged")?
            .add_arg(SERVICE)?
            .build();
        let owner_changes = MessageStream::for_match_rule(owner_rule, &connection, None).await?;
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
}

impl NightLightAdapter for KWinNightLight {
    type Owner = OwnedUniqueName;

    async fn snapshot(&mut self) -> zbus::Result<Option<(Self::Owner, Properties)>> {
        let bus = DBusProxy::new(&self.connection).await?;
        let owner = match bus.get_name_owner(SERVICE.try_into()?).await {
            Ok(owner) => owner,
            Err(zbus::fdo::Error::NameHasNoOwner(_)) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let properties = PropertiesProxy::builder(&self.connection)
            .destination(owner.clone())?
            .path(PATH)?
            .cache_properties(CacheProperties::No)
            .build()
            .await?
            .get_all(SERVICE.try_into()?)
            .await?;
        Ok(Some((owner, properties)))
    }

    async fn changed(&mut self) -> bool {
        tokio::select! {
            change = self.owner_changes.next() => matches!(change, Some(Ok(_))),
            change = self.property_changes.next() => matches!(change, Some(Ok(_))),
        }
    }

    async fn inhibit(&mut self, owner: &Self::Owner) -> Option<u32> {
        self.connection
            .call_method(Some(owner.clone()), PATH, Some(SERVICE), "inhibit", &())
            .await
            .ok()?
            .body()
            .deserialize()
            .ok()
    }

    async fn uninhibit(&mut self, owner: &Self::Owner, cookie: u32) -> bool {
        let reply = self
            .connection
            .call_method(
                Some(owner.clone()),
                PATH,
                Some(SERVICE),
                "uninhibit",
                &(cookie,),
            )
            .await;
        match reply {
            Ok(_) => true,
            Err(zbus::Error::MethodError(name, _, _)) => matches!(
                name.as_str(),
                "org.freedesktop.DBus.Error.NameHasNoOwner"
                    | "org.freedesktop.DBus.Error.ServiceUnknown"
            ),
            Err(_) => false,
        }
    }
}

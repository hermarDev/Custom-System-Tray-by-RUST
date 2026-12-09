use std::time::Duration;

use futures_util::StreamExt;
use zbus::{
    Connection, MessageStream, connection,
    fdo::{DBusProxy, PropertiesProxy},
    proxy::CacheProperties,
};

use crate::service_owner::{ServiceOwner, watch_properties};

use super::{DisplayDevice, Properties};

const SERVICE: &str = "org.freedesktop.UPower";
const DEVICE_PATH: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const DEVICE_INTERFACE: &str = "org.freedesktop.UPower.Device";

pub(crate) struct UPower {
    connection: Connection,
    owner_changes: ServiceOwner,
    property_changes: MessageStream,
}

impl UPower {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        let connection = connection::Builder::system()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;

        // Subscribe before the first snapshot so startup cannot miss a change.
        let owner_changes = ServiceOwner::watch(&connection, SERVICE).await?;
        let property_changes =
            watch_properties(&connection, SERVICE, DEVICE_PATH, DEVICE_INTERFACE).await?;

        Ok(Self {
            connection,
            owner_changes,
            property_changes,
        })
    }
}

impl DisplayDevice for UPower {
    async fn snapshot(&mut self) -> Option<Properties> {
        let bus = DBusProxy::new(&self.connection).await.ok()?;
        let owner = bus.get_name_owner(SERVICE.try_into().ok()?).await.ok()?;
        let device = PropertiesProxy::builder(&self.connection)
            .destination(owner.clone())
            .ok()?
            .path(DEVICE_PATH)
            .ok()?
            .cache_properties(CacheProperties::No)
            .build()
            .await
            .ok()?;

        // An uncached GetAll also resolves invalidated properties as one snapshot.
        self.owner_changes
            .while_owned(
                owner.as_str(),
                device.get_all(DEVICE_INTERFACE.try_into().ok()?),
            )
            .await?
            .ok()
    }

    async fn changed(&mut self) -> bool {
        tokio::select! {
            changed = self.owner_changes.changed() => changed,
            change = self.property_changes.next() => matches!(change, Some(Ok(_))),
        }
    }
}

use std::time::Duration;

use futures_util::StreamExt;
use zbus::{
    Connection, MatchRule, MessageStream, Proxy, connection, fdo::DBusProxy, message::Type,
};

use crate::service_owner::ServiceOwner;

use super::{Vault, VaultAction, VaultRequest, VaultService, VaultState, Vaults};

const SERVICE: &str = "org.kde.kded6";
const PATH: &str = "/modules/plasmavault";
const INTERFACE: &str = "org.kde.plasmavault";

// KDE's common/vaultinfo.h writes name, device, mount point, status, message,
// activities and offline-only in that order. The struct signature is (sssqsasb).
type VaultInfo = (String, String, String, u16, String, Vec<String>, bool);

pub(crate) struct PlasmaVault {
    connection: Connection,
    owner_changes: ServiceOwner,
    vault_changes: MessageStream,
    vault: Option<Proxy<'static>>,
}

impl PlasmaVault {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        let connection = connection::Builder::session()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;

        // Subscribe before fetching state so a change during hydration triggers another snapshot.
        let owner_changes = ServiceOwner::watch(&connection, SERVICE).await?;
        let vault_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SERVICE)?
            .path(PATH)?
            .interface(INTERFACE)?
            .build();
        let vault_changes = MessageStream::for_match_rule(vault_rule, &connection, None).await?;

        Ok(Self {
            connection,
            owner_changes,
            vault_changes,
            vault: None,
        })
    }
}

impl VaultService for PlasmaVault {
    async fn snapshot(&mut self) -> Option<Vaults> {
        self.vault = None;
        let bus = DBusProxy::new(&self.connection).await.ok()?;
        let owner = bus.get_name_owner(SERVICE.try_into().ok()?).await.ok()?;
        // Read and act on a single KDED owner, even if it is replaced mid-call.
        let proxy = Proxy::new_owned(self.connection.clone(), owner.clone(), PATH, INTERFACE)
            .await
            .ok()?;
        let (devices, has_open_vaults) = self
            .owner_changes
            .while_owned(owner.as_str(), async {
                let devices: Vec<VaultInfo> = proxy.call("availableDevices", &()).await.ok()?;
                let has_open_vaults = proxy.call("hasOpenVaults", &()).await.ok()?;
                Some((devices, has_open_vaults))
            })
            .await??;
        self.vault = Some(proxy);

        let entries = devices
            .into_iter()
            .map(|(name, device, _, status, _, _, _)| Vault {
                name,
                device,
                state: match status {
                    1 => VaultState::Opened,
                    2 => VaultState::Closed,
                    _ => VaultState::Unavailable,
                },
            })
            .collect();
        Some(Vaults {
            has_open_vaults,
            entries,
        })
    }

    async fn changed(&mut self) -> bool {
        // The interface exports vaultAdded, vaultChanged, vaultRemoved and hasOpenVaultsChanged.
        tokio::select! {
            changed = self.owner_changes.changed() => changed,
            change = self.vault_changes.next() => matches!(change, Some(Ok(_))),
        }
    }

    async fn perform(&mut self, request: VaultRequest) {
        let Some(vault) = &self.vault else {
            return;
        };
        let method = match request.action {
            VaultAction::Open => "openVault",
            VaultAction::Close => "closeVault",
            VaultAction::OpenInFileManager => "openVaultInFileManager",
        };
        let arguments = (request.device,);
        let _: Option<zbus::Result<()>> = self
            .owner_changes
            .while_owned(vault.destination().as_str(), vault.call(method, &arguments))
            .await;
    }
}

use std::time::Duration;

use zbus::{Connection, connection, fdo::DBusProxy, names::OwnedUniqueName};

use crate::service_owner::ServiceOwner;

use super::{Capability, PowerActionBackend, PowerActionCapabilities};

const LOGIN1_SERVICE: &str = "org.freedesktop.login1";
const LOGIN1_PATH: &str = "/org/freedesktop/login1";
const LOGIN1_INTERFACE: &str = "org.freedesktop.login1.Manager";

const SCREENSAVER_SERVICE: &str = "org.freedesktop.ScreenSaver";
const SCREENSAVER_PATH: &str = "/ScreenSaver";
const SCREENSAVER_INTERFACE: &str = "org.freedesktop.ScreenSaver";

const POWERDEVIL_SERVICE: &str = "org.kde.Solid.PowerManagement";
const POWERDEVIL_SUSPEND_PATH: &str = "/org/kde/Solid/PowerManagement/Actions/SuspendSession";
const POWERDEVIL_SUSPEND_INTERFACE: &str = "org.kde.Solid.PowerManagement.Actions.SuspendSession";

const LOGOUT_PROMPT_SERVICE: &str = "org.kde.LogoutPrompt";
const LOGOUT_PROMPT_PATH: &str = "/LogoutPrompt";
const LOGOUT_PROMPT_INTERFACE: &str = "org.kde.LogoutPrompt";

pub(crate) struct SystemPowerActions {
    system: Connection,
    session: Connection,
    login1_owner_changes: ServiceOwner,
    screensaver_owner_changes: ServiceOwner,
    powerdevil_owner_changes: ServiceOwner,
    logout_prompt_owner_changes: ServiceOwner,
}

impl SystemPowerActions {
    pub(crate) async fn connect() -> zbus::Result<Self> {
        let system = connection::Builder::system()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;
        let session = connection::Builder::session()?
            .method_timeout(Duration::from_secs(5))
            .build()
            .await?;

        // Subscribe before the first snapshot so owner transitions during startup are observed.
        let login1_owner_changes = ServiceOwner::watch(&system, LOGIN1_SERVICE).await?;
        let screensaver_owner_changes = ServiceOwner::watch(&session, SCREENSAVER_SERVICE).await?;
        let powerdevil_owner_changes = ServiceOwner::watch(&session, POWERDEVIL_SERVICE).await?;
        let logout_prompt_owner_changes =
            ServiceOwner::watch(&session, LOGOUT_PROMPT_SERVICE).await?;

        Ok(Self {
            system,
            session,
            login1_owner_changes,
            screensaver_owner_changes,
            powerdevil_owner_changes,
            logout_prompt_owner_changes,
        })
    }
}

async fn name_owner(
    connection: &Connection,
    service: &str,
) -> zbus::Result<Option<OwnedUniqueName>> {
    let bus = DBusProxy::new(connection).await?;
    match bus.get_name_owner(service.try_into()?).await {
        Ok(owner) => Ok(Some(owner)),
        Err(zbus::fdo::Error::NameHasNoOwner(_)) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

async fn call_capability(
    connection: &Connection,
    owner: &OwnedUniqueName,
    method: &str,
) -> zbus::Result<String> {
    connection
        .call_method(
            Some(owner.clone()),
            LOGIN1_PATH,
            Some(LOGIN1_INTERFACE),
            method,
            &(),
        )
        .await?
        .body()
        .deserialize()
}

async fn read_login1_capabilities(
    system: &Connection,
    owner: &OwnedUniqueName,
) -> zbus::Result<(Capability, Capability, Capability)> {
    let (suspend, hibernate, power_off) = tokio::try_join!(
        call_capability(system, owner, "CanSuspend"),
        call_capability(system, owner, "CanHibernate"),
        call_capability(system, owner, "CanPowerOff"),
    )?;
    Ok((
        Capability::parse(&suspend),
        Capability::parse(&hibernate),
        Capability::parse(&power_off),
    ))
}

impl PowerActionBackend for SystemPowerActions {
    async fn snapshot(&mut self) -> zbus::Result<Option<PowerActionCapabilities>> {
        let screen_saver_available = name_owner(&self.session, SCREENSAVER_SERVICE)
            .await?
            .is_some();

        let (can_suspend, can_hibernate, can_power_off, login1_present) =
            if let Some(owner) = name_owner(&self.system, LOGIN1_SERVICE).await? {
                match self
                    .login1_owner_changes
                    .while_owned(
                        owner.as_str(),
                        read_login1_capabilities(&self.system, &owner),
                    )
                    .await
                {
                    Some(result) => {
                        let (s, h, p) = result?;
                        (s, h, p, true)
                    }
                    None => (Capability::Na, Capability::Na, Capability::Na, false),
                }
            } else {
                (Capability::Na, Capability::Na, Capability::Na, false)
            };

        if !screen_saver_available && !login1_present {
            return Ok(None);
        }

        Ok(Some(PowerActionCapabilities {
            screen_saver_available,
            can_suspend,
            can_hibernate,
            can_power_off,
        }))
    }

    async fn changed(&mut self) -> bool {
        tokio::select! {
            changed = self.login1_owner_changes.changed() => changed,
            changed = self.screensaver_owner_changes.changed() => changed,
            changed = self.powerdevil_owner_changes.changed() => changed,
            changed = self.logout_prompt_owner_changes.changed() => changed,
        }
    }

    async fn lock(&mut self) {
        let Ok(Some(owner)) = name_owner(&self.session, SCREENSAVER_SERVICE).await else {
            return;
        };
        let _ = self
            .screensaver_owner_changes
            .while_owned(
                owner.as_str(),
                self.session.call_method(
                    Some(owner.clone()),
                    SCREENSAVER_PATH,
                    Some(SCREENSAVER_INTERFACE),
                    "Lock",
                    &(),
                ),
            )
            .await;
    }

    async fn suspend_powerdevil(&mut self) -> bool {
        self.call_powerdevil("suspendToRam").await
    }

    async fn suspend_login1(&mut self) {
        self.call_login1_interactive("Suspend").await;
    }

    async fn hibernate_powerdevil(&mut self) -> bool {
        self.call_powerdevil("suspendToDisk").await
    }

    async fn hibernate_login1(&mut self) {
        self.call_login1_interactive("Hibernate").await;
    }

    async fn power_off(&mut self) {
        if let Ok(Some(owner)) = name_owner(&self.session, LOGOUT_PROMPT_SERVICE).await {
            let _ = self
                .logout_prompt_owner_changes
                .while_owned(
                    owner.as_str(),
                    self.session.call_method(
                        Some(owner.clone()),
                        LOGOUT_PROMPT_PATH,
                        Some(LOGOUT_PROMPT_INTERFACE),
                        "promptShutDown",
                        &(),
                    ),
                )
                .await;
            return;
        }
        // LogoutPrompt is D-Bus activatable on Plasma desktops, so call the well-known name.
        let _ = self
            .session
            .call_method(
                Some(LOGOUT_PROMPT_SERVICE),
                LOGOUT_PROMPT_PATH,
                Some(LOGOUT_PROMPT_INTERFACE),
                "promptShutDown",
                &(),
            )
            .await;
    }
}

impl SystemPowerActions {
    async fn call_powerdevil(&mut self, method: &str) -> bool {
        let Ok(Some(owner)) = name_owner(&self.session, POWERDEVIL_SERVICE).await else {
            return false;
        };
        matches!(
            self.powerdevil_owner_changes
                .while_owned(
                    owner.as_str(),
                    self.session.call_method(
                        Some(owner.clone()),
                        POWERDEVIL_SUSPEND_PATH,
                        Some(POWERDEVIL_SUSPEND_INTERFACE),
                        method,
                        &(),
                    ),
                )
                .await,
            Some(Ok(_))
        )
    }

    async fn call_login1_interactive(&mut self, method: &str) {
        let Ok(Some(owner)) = name_owner(&self.system, LOGIN1_SERVICE).await else {
            return;
        };
        let _ = self
            .login1_owner_changes
            .while_owned(
                owner.as_str(),
                self.system.call_method(
                    Some(owner.clone()),
                    LOGIN1_PATH,
                    Some(LOGIN1_INTERFACE),
                    method,
                    &(true,),
                ),
            )
            .await;
    }
}

use std::{future::Future, pin::Pin};

use futures_util::{StreamExt, stream::Peekable};
use zbus::{Connection, MatchRule, MessageStream, message::Type};

pub(crate) struct ServiceOwner(Peekable<MessageStream>);

impl ServiceOwner {
    pub(crate) async fn watch(connection: &Connection, service: &str) -> zbus::Result<Self> {
        let rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.DBus")?
            .path("/org/freedesktop/DBus")?
            .interface("org.freedesktop.DBus")?
            .member("NameOwnerChanged")?
            .add_arg(service)?
            .build();
        let changes = MessageStream::for_match_rule(rule, connection, None).await?;
        Ok(Self(changes.peekable()))
    }
}

pub(crate) async fn watch_properties(
    connection: &Connection,
    service: &str,
    path: &str,
    interface: &str,
) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(service)?
        .path(path)?
        .interface("org.freedesktop.DBus.Properties")?
        .member("PropertiesChanged")?
        .add_arg(interface)?
        .build();
    MessageStream::for_match_rule(rule, connection, None).await
}

impl ServiceOwner {
    pub(crate) async fn changed(&mut self) -> bool {
        matches!(self.0.next().await, Some(Ok(_)))
    }

    pub(crate) async fn while_owned<F: Future>(
        &mut self,
        owner: &str,
        operation: F,
    ) -> Option<F::Output> {
        tokio::select! {
            biased;
            () = self.wait_for_loss(owner) => None,
            result = operation => Some(result),
        }
    }

    async fn wait_for_loss(&mut self, owner: &str) {
        while let Some(Ok(message)) = Pin::new(&mut self.0).peek().await {
            let Ok((_, old_owner, _)) = message.body().deserialize::<(String, String, String)>()
            else {
                return;
            };
            if old_owner == owner {
                // Leave this signal queued so the watcher can take a fresh snapshot.
                return;
            }
            // The snapshot already resolved the owner. Skip earlier transitions.
            self.0.next().await;
        }
    }
}

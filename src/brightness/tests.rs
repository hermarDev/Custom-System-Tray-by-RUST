use super::*;
use tokio::sync::{mpsc, watch};

struct FakeScreenBrightness {
    displays: Vec<Display>,
    changes: mpsc::Receiver<Vec<Display>>,
}

impl ScreenBrightness for FakeScreenBrightness {
    async fn snapshot(&mut self) -> Vec<Display> {
        self.displays.clone()
    }

    async fn changed(&mut self) -> bool {
        let Some(displays) = self.changes.recv().await else {
            return false;
        };
        self.displays = displays;
        true
    }

    async fn set_brightness(&mut self, id: &str, brightness: i32, _show_indicator: bool) -> bool {
        let display = self
            .displays
            .iter_mut()
            .find(|display| display.id == id)
            .unwrap();
        assert!((0..=display.maximum).contains(&brightness));
        display.brightness = brightness;
        true
    }
}

#[tokio::test]
async fn hydrates_controllable_displays_in_service_order() {
    let external = display("display0", "External monitor", false, 32, 80);
    let internal = display("display1", "Built-in display", true, 120, 200);
    let unsupported = display("display2", "Fixed brightness", false, 0, 0);
    let (_changes, _commands, mut observed) =
        watch_displays(vec![external.clone(), internal.clone(), unsupported]);

    wait_for_update(&mut observed).await;
    assert_eq!(*observed.borrow(), vec![external, internal]);
}

#[tokio::test]
async fn follows_hotplug_range_changes_and_service_loss() {
    let external = display("display0", "External monitor", false, 10, 100);
    let internal = display("display1", "Built-in display", true, 75, 100);
    let (changes, _commands, mut observed) = watch_displays(Vec::new());

    changes.send(vec![external.clone()]).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(*observed.borrow(), vec![external.clone()]);

    changes
        .send(vec![external.clone(), internal.clone()])
        .await
        .unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(*observed.borrow(), vec![external, internal.clone()]);

    let internal = Display {
        maximum: 50,
        brightness: 40,
        ..internal
    };
    changes.send(vec![internal.clone()]).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(*observed.borrow(), vec![internal.clone()]);

    changes.send(Vec::new()).await.unwrap();
    wait_for_update(&mut observed).await;
    assert!(observed.borrow().is_empty());

    changes.send(vec![internal.clone()]).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(*observed.borrow(), vec![internal]);

    drop(changes);
    wait_for_update(&mut observed).await;
    assert!(observed.borrow().is_empty());
}

#[tokio::test]
async fn sets_individual_displays_and_clamps_primary_steps() {
    let external = display("display0", "External monitor", false, 32, 80);
    let internal = display("display1", "Built-in display", true, 120, 200);
    let (changes, commands, mut observed) = watch_displays(vec![external.clone(), internal]);
    wait_for_update(&mut observed).await;

    commands.send(Command::StepPrimary(1)).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(observed.borrow()[0].brightness, 32);
    assert_eq!(observed.borrow()[1].brightness, 130);

    commands.send(Command::StepPrimary(i32::MAX)).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(observed.borrow()[1].brightness, 200);

    commands
        .send(Command::Set {
            id: external.id.clone(),
            brightness: -1,
        })
        .await
        .unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(observed.borrow()[0].brightness, 0);
    assert_eq!(observed.borrow()[1].brightness, 200);

    changes
        .send(vec![
            external,
            display("display2", "Second external monitor", false, 12, 100),
        ])
        .await
        .unwrap();
    wait_for_update(&mut observed).await;
    commands.send(Command::StepPrimary(-2)).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(observed.borrow()[0].brightness, 24);
    assert_eq!(observed.borrow()[1].brightness, 12);

    commands.send(Command::StepPrimary(i32::MIN)).await.unwrap();
    wait_for_update(&mut observed).await;
    assert_eq!(observed.borrow()[0].brightness, 0);
}

fn watch_displays(
    displays: Vec<Display>,
) -> (
    mpsc::Sender<Vec<Display>>,
    mpsc::Sender<Command>,
    watch::Receiver<Vec<Display>>,
) {
    let (changes, rx) = mpsc::channel(1);
    let (commands, mut command_rx) = mpsc::channel(1);
    let (status, observed) = watch::channel(Vec::new());
    tokio::spawn(async move {
        watch_brightness(
            FakeScreenBrightness {
                displays,
                changes: rx,
            },
            status,
            &mut command_rx,
        )
        .await;
    });
    (changes, commands, observed)
}

async fn wait_for_update(observed: &mut watch::Receiver<Vec<Display>>) {
    tokio::time::timeout(std::time::Duration::from_secs(2), observed.changed())
        .await
        .expect("timed out waiting for Screen Brightness")
        .expect("Screen Brightness watcher stopped");
}

fn display(id: &str, label: &str, is_internal: bool, brightness: i32, maximum: i32) -> Display {
    Display {
        id: id.into(),
        label: label.into(),
        is_internal,
        brightness,
        maximum,
    }
}

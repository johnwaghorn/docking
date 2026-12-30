use crate::dock::CommandError;
use std::cell::RefCell;

pub struct SavedSettings {
    pub position: &'static str,
    pub auto_hide: &'static str,
    pub speed: &'static str,
    pub delay: &'static str,
}

struct MockDock {
    saved: SavedSettings,
    fails_once: Option<&'static str>,
    changes: Vec<String>,
}

thread_local! {
    static DOCK: RefCell<Option<MockDock>> = const { RefCell::new(None) };
}

pub fn start_with(saved: SavedSettings) {
    DOCK.set(Some(MockDock {
        saved,
        fails_once: None,
        changes: Vec::new(),
    }));
}

pub fn fail_once(command: &'static str) {
    DOCK.with_borrow_mut(|dock| {
        if let Some(dock) = dock {
            dock.fails_once = Some(command);
        }
    });
}

pub fn changes_made() -> Vec<String> {
    DOCK.with_borrow(|dock| dock.as_ref().map_or_default(|dock| dock.changes.clone()))
}

pub fn execute_command(program: &str, args: &[&str]) -> Result<String, CommandError> {
    let command = format!("{program} {}", args.join(" "));
    DOCK.with_borrow_mut(|dock| match dock {
        Some(dock) => dock.run(command),
        None => Err(CommandError::NotStarted("call start_with first".into())),
    })
}

impl MockDock {
    fn run(&mut self, command: String) -> Result<String, CommandError> {
        match command.as_str() {
            "defaults read com.apple.dock orientation" => Ok(self.saved.position.into()),
            "defaults read com.apple.dock autohide" => Ok(self.saved.auto_hide.into()),
            "defaults read com.apple.dock autohide-time-modifier" => Ok(self.saved.speed.into()),
            "defaults read com.apple.dock autohide-delay" => Ok(self.saved.delay.into()),
            _ => self.change(command),
        }
    }

    fn change(&mut self, command: String) -> Result<String, CommandError> {
        let should_fail = self.fails_once == Some(command.as_str());
        self.changes.push(command);
        if should_fail {
            self.fails_once = None;
            return Err(CommandError::Failed {
                code: Some(1),
                stderr: "mock failure".into(),
            });
        }
        Ok(String::new())
    }
}

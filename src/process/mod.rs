pub mod network;

use std::process::Command;
use std::thread::spawn;

pub type ActionCallback = Box<dyn Fn() + 'static + Send>;

pub struct Action {
    label: String,
    callback: ActionCallback,
}

#[derive(Default)]
pub struct Notification {
    summary: String,
    body: String,
    actions: Vec<Action>,
    expire_time: Option<u32>,
    app_name: Option<String>,
}

impl Notification {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    pub fn expire_time(mut self, expire_time: u32) -> Self {
        self.expire_time = expire_time.into();
        self
    }

    pub fn app_name(mut self, app_name: impl Into<String>) -> Self {
        self.app_name = Some(app_name.into());
        self
    }

    pub fn action(
        mut self,
        label: impl Into<String>,
        callback: impl Fn() + 'static + Send,
    ) -> Self {
        self.actions.push(Action {
            label: label.into(),
            callback: Box::new(callback),
        });
        self
    }

    pub fn notify(self) {
        spawn(move || {
            let mut cmd = Command::new("notify-send");
            cmd.arg(self.summary).arg(self.body).arg(format!(
                "--expire-time={}",
                self.expire_time.unwrap_or(5000)
            ));

            if let Some(name) = self.app_name {
                cmd.arg(format!("--app-name={}", name));
            }

            if !self.actions.is_empty() {
                cmd.arg("--wait");
                for (index, action) in self.actions.iter().enumerate() {
                    cmd.arg(format!("--action={}={}", index, action.label));
                }
            }

            let output = match cmd.output() {
                Ok(o) => o,
                Err(e) => {
                    log::warn!("Couldn't send the notification: {}", e);
                    return;
                }
            };

            if !self.actions.is_empty() {
                let text = String::from_utf8_lossy(&output.stdout);
                let Ok(selected) = text
                    .trim()
                    .parse::<usize>()
                    .inspect_err(|e| log::warn!("Couldn't parse action: {}", e))
                else {
                    return;
                };

                let Some(action) = self.actions.get(selected) else {
                    log::warn!("Unknown action: {}", selected);
                    return;
                };

                let cb = &action.callback;
                cb();
            }
        });
    }
}

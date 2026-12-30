//! **Publishes in the background, for the window**: a desktop program, the page of a web project
//! or the package of one for phones. The window goes on, shows the card of the work and may stop it.

use std::path::Path;

use crawrad_os::tasks::{TaskEvent, TaskManager};

use crate::background_card::{BackgroundCard, Card, write_card};
use crate::build_progress::BuildProgress;
use crate::platforms::{PlatformFamily, families_of_member};
use crate::web_run::{Step, WEB_TARGET, publish_watched};

/// What the status bar says when there is nothing open.
const NO_PROJECT: &str = "no Cargo project open — nothing to publish";
const NOT_A_PAGE: &str =
    "this project does not build for the browser — add Web to its platforms first";

const NOT_A_PHONE: &str =
    "this project does not build for phones — add Mobile to its platforms first";

/// The publish that goes on, if one does.
#[derive(Default)]
pub struct Publishing {
    tasks: TaskManager<Result<String, String>>,
    card: BackgroundCard,
}

/// The task's own steps, on its card.
pub(crate) fn told_on(card: &Card) -> impl FnMut(Step<'_>) {
    |step| match step {
        Step::Stage { action, what } => write_card(card, |c| c.stage(action, what)),
        Step::Cargo { pipe, line } => write_card(card, |c| c.feed(pipe, line)),
    }
}

impl Publishing {
    /// Begins to publish the desktop program of `member`; returns what the status bar says.
    pub fn start_program(&mut self, root: Option<&Path>, member: Option<&Path>) -> String {
        let (Some(root), Some(member)) = (root, member) else {
            return NO_PROJECT.into();
        };
        let package = crate::generator::package_name_in(member);
        let command = format!("cargo build --release -p {package}");
        let (root, member, name) = (root.to_path_buf(), member.to_path_buf(), package.clone());
        self.begin(&package, &command, move |card| {
            let (mut watch, stopped) = (told_on(card), || card.stopped());
            let publish = crate::desktop_publish::publish;
            Ok(publish(&root, &member, &name, &mut watch, &stopped)?.told())
        })
    }

    /// Begins to publish the page of `member` into `<member>/publish`; returns what the
    /// status bar says.
    pub fn start_page(&mut self, root: Option<&Path>, member: Option<&Path>) -> String {
        let (Some(root), Some(member)) = (root, member) else {
            return NO_PROJECT.into();
        };
        if !families_of_member(member).contains(&PlatformFamily::Web) {
            return NOT_A_PAGE.into();
        }
        let package = crate::generator::package_name_in(member);
        let command = format!("cargo build --target {WEB_TARGET} --release -p {package}");
        let (root, into, name) = (root.to_path_buf(), member.join("publish"), package.clone());
        self.begin(&package, &command, move |card| {
            let (mut watch, stopped) = (told_on(card), || card.stopped());
            let folder = publish_watched(&root, &name, &into, &mut watch, &stopped)?;
            Ok(format!("published — {}", folder.display()))
        })
    }

    /// Begins to make the package of `member` for phones; returns what the status bar says.
    pub fn start_phone(&mut self, root: Option<&Path>, member: Option<&Path>) -> String {
        let (Some(root), Some(member)) = (root, member) else {
            return NO_PROJECT.into();
        };
        if !families_of_member(member).contains(&PlatformFamily::Mobile) {
            return NOT_A_PHONE.into();
        }
        let package = crate::generator::package_name_in(member);
        let command = format!("cargo makepad android build -p {package} --release");
        let (root, member, name) = (root.to_path_buf(), member.to_path_buf(), package.clone());
        self.begin(&package, &command, move |card| {
            let (mut watch, stopped) = (told_on(card), || card.stopped());
            let publish = crate::android_package::publish;
            let apk = publish(&root, &member, &name, &mut watch, &stopped)?;
            Ok(format!("published — {}", apk.display()))
        })
    }

    fn begin(
        &mut self,
        package: &str,
        command: &str,
        work: impl FnOnce(&Card) -> Result<String, String> + Send + 'static,
    ) -> String {
        if !self.tasks.is_idle() {
            return "already publishing".into();
        }
        let card = self.card.begin("Publishing", package, command);
        self.tasks
            .spawn("publish", move |reporter| reporter.done(work(&card)));
        format!("publishing {package}…")
    }

    /// How it goes, for the window to draw.
    pub fn card(&mut self) -> Option<BuildProgress> {
        self.card.news()
    }

    /// Stops the build of the publish that began.
    pub fn cancel(&self) {
        self.card.stop();
    }

    /// What became of it, once, when it ends.
    pub fn pump(&mut self) -> Option<String> {
        let mut said = None;
        for (_, event) in self.tasks.drain() {
            let ended = match event {
                TaskEvent::Done(ended) => ended,
                TaskEvent::Failed(why) => Err(why),
                TaskEvent::Progress(_) => continue,
            };
            let success = ended.is_ok();
            let last = ended.unwrap_or_else(|why| why);
            self.card.end(success, &last);
            said = Some(last);
        }
        said
    }
}

#[cfg(test)]
#[path = "test/publishing/test.rs"]
mod test;

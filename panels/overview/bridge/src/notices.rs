//! The notices of Windows. They are sent to Windows directly and not through the plugin of
//! Tauri, because that one cannot take a notice back.

use std::collections::BTreeMap;
use std::sync::Arc;
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    ToastNotification, ToastNotificationHistory, ToastNotificationManager, ToastNotifier,
};
use windows::core::{HSTRING, IInspectable, Result, h};

/// Hears the number of the session whose notice was pressed.
pub type Pressed = Arc<dyn Fn(i64) + Send + Sync>;

/// Where the notices go: [`WindowsNotices`], or a stand-in that writes them down. There is one
/// at most for a session; a new one takes the place of the earlier. All calls come from one
/// thread, one after another.
pub trait Notices: Send {
    /// The first line of `text` is the heading, and what is after it stands under it.
    fn show(
        &mut self,
        session: i64,
        text: &str,
        pressed: Pressed,
    ) -> std::result::Result<(), String>;
    /// It is no longer true, or the user is there already.
    fn take_back(&mut self, session: i64);
    /// All of this program, also those that a sudden end has left.
    fn clear(&mut self);
}

/// Our notices among those of the same name.
const GROUP: &HSTRING = h!("project-desk");

/// Windows PowerShell, which every Windows has in its Start menu.
const POWERSHELL: &str =
    r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe";

pub struct WindowsNotices {
    /// The name of a program that Windows knows (its AppUserModelID).
    program: HSTRING,
    /// Kept, so that a press on one is heard.
    shown: BTreeMap<i64, ToastNotification>,
}

impl WindowsNotices {
    /// `program` is the AppUserModelID of a shortcut in the Start menu. Without such a
    /// shortcut Windows does not promise to show anything.
    pub fn of(program: &str) -> Self {
        Self { program: program.into(), shown: BTreeMap::new() }
    }

    /// Under the name of Windows PowerShell: for a program that has no shortcut of its own.
    pub fn as_powershell() -> Self {
        Self::of(POWERSHELL)
    }

    fn notifier(&self) -> Result<ToastNotifier> {
        ToastNotificationManager::CreateToastNotifierWithId(&self.program)
    }

    /// How many of ours Windows has now, on the screen or in its centre of notices.
    pub fn held(&self) -> std::result::Result<usize, String> {
        let count = || -> Result<usize> {
            let all = ToastNotificationManager::History()?.GetHistoryWithId(&self.program)?;
            Ok(all.into_iter().filter(|one| one.Group().is_ok_and(|g| g == *GROUP)).count())
        };
        count().map_err(said)
    }

    fn make(session: i64, text: &str, pressed: Pressed) -> Result<ToastNotification> {
        let toast = ToastNotification::CreateToastNotification(&form(text)?)?;
        toast.SetTag(&tag(session))?;
        toast.SetGroup(GROUP)?;
        toast.Activated(&TypedEventHandler::<_, IInspectable>::new(move |_, _| {
            pressed(session);
            Ok(())
        }))?;
        Ok(toast)
    }

    fn history(&self, what: impl FnOnce(&ToastNotificationHistory, &HSTRING) -> Result<()>) {
        // An error here means that there was nothing to remove.
        let _ = ToastNotificationManager::History().and_then(|all| what(&all, &self.program));
    }
}

/// Windows writes the first text in thick letters and the second one under it.
fn form(text: &str) -> Result<XmlDocument> {
    let (heading, under) = text.split_once('\n').unwrap_or((text, ""));
    let form = XmlDocument::new()?;
    form.LoadXml(h!(
        r#"<toast><visual><binding template="ToastGeneric"><text/><text/></binding></visual></toast>"#
    ))?;
    // As text and not as part of the form, whatever the name of the project holds.
    form.SelectSingleNode(h!("//text[1]"))?.SetInnerText(&HSTRING::from(heading))?;
    form.SelectSingleNode(h!("//text[2]"))?.SetInnerText(&HSTRING::from(under))?;
    Ok(form)
}

fn tag(session: i64) -> HSTRING {
    format!("s{session}").into()
}

fn said(error: windows::core::Error) -> String {
    desk_words::say!(
        "Windows не прие известието: {error}",
        "Windows did not accept the notice: {error}"
    )
}

impl Notices for WindowsNotices {
    fn show(
        &mut self,
        session: i64,
        text: &str,
        pressed: Pressed,
    ) -> std::result::Result<(), String> {
        let toast = Self::make(session, text, pressed).map_err(said)?;
        self.notifier().and_then(|to| to.Show(&toast)).map_err(said)?;
        self.shown.insert(session, toast);
        Ok(())
    }

    fn take_back(&mut self, session: i64) {
        self.shown.remove(&session);
        self.history(|all, program| all.RemoveGroupedTagWithId(&tag(session), GROUP, program));
    }

    fn clear(&mut self) {
        self.shown.clear();
        self.history(|all, program| all.RemoveGroupWithId(GROUP, program));
    }
}

#[cfg(test)]
mod tests {
    use super::form;

    #[test]
    fn the_project_is_the_heading_and_the_rest_stands_under_it() {
        let written = |text| form(text).unwrap().GetXml().unwrap().to_string();
        let both = written("Мебели <b> & сие\nЦени: Готово");
        assert!(
            both.contains("<text>Мебели &lt;b&gt; &amp; сие</text><text>Цени: Готово</text>"),
            "{both}"
        );
        assert!(written("Една сесия иска тайна.").contains("<text>Една сесия иска тайна.</text>"));
    }
}

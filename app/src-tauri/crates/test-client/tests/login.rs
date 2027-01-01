//! The question about the login, asked of the program that plays Claude Code. What is kept
//! about an answer is tested in `desk_core::accounts`.

use desk_accounts::{Difference, Finding, Gap, Now, read_codex};
use desk_core::accounts::{Heard, Say, Seen, ask_claude};
use desk_core::profile::{Client, Profile, four_logins};
use desk_core::programs::{Installed, find};
use desk_core::projects::Projects;
use desk_core::sessions::prepare;
use desk_core::start::{Start, Way};
use desk_core::store::Store;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

const CLIENT: &str = env!("CARGO_BIN_EXE_desk-test-client");
const AT: i64 = 1_798_329_600_000;

struct Place {
    _all: tempfile::TempDir,
    store: Store,
    programs: PathBuf,
    projects: Projects,
    project: i64,
}

impl Place {
    fn new() -> Self {
        let all = tempfile::tempdir().unwrap();
        let [root, programs, project] =
            ["данни", "програми", "Проект А"].map(|n| all.path().join(n));
        for folder in [&root, &programs, &project] {
            std::fs::create_dir(folder).unwrap();
        }
        for name in ["claude.exe", "codex.exe"] {
            std::fs::copy(CLIENT, programs.join(name)).unwrap();
        }
        let store = Store { root };
        store.prepare(&four_logins()).unwrap();
        let projects = Projects::open(&store.root).unwrap();
        let project = projects.add(&project).unwrap();
        Self {
            _all: all,
            store,
            programs,
            projects,
            project,
        }
    }

    fn installed(&self, client: Client) -> Installed {
        find(client, self.programs.as_os_str()).unwrap()
    }

    fn make(&mut self, profile: &str) -> i64 {
        let one = self.profile(profile);
        let installed = self.installed(one.client);
        let made = self
            .projects
            .add_session(self.project, profile, Way::Terminal, &installed);
        made.unwrap().chosen.unwrap()
    }

    fn profile(&self, id: &str) -> Profile {
        four_logins().into_iter().find(|p| p.id == id).unwrap()
    }

    fn folder(&self, profile: &str) -> PathBuf {
        self.store.profiles().join(profile)
    }

    fn log_in(&self, profile: &str, who: &str) {
        let variable = self.profile(profile).client.folder_variable();
        let done = Command::new(CLIENT)
            .args(["--log-in", who])
            .env_remove("CODEX_HOME")
            .env_remove("CLAUDE_CONFIG_DIR")
            .env(variable, self.folder(profile))
            .status();
        assert!(done.unwrap().success());
    }

    fn start(&self, session: i64) -> Start {
        let what = self.projects.to_start(session).unwrap();
        let mut parent: Vec<(OsString, OsString)> = std::env::vars_os().collect();
        parent.push(("ANTHROPIC_API_KEY".into(), "made-up".into()));
        prepare(&self.store, &what, self.programs.as_os_str(), parent).unwrap()
    }

    fn names(&self, session: i64) -> Vec<String> {
        let names = self.start(session).variables.into_iter();
        names.map(|(n, _)| n.into_string().unwrap()).collect()
    }

    fn ask(&self, session: i64) -> Heard {
        let profile = self.projects.profile_of(session).unwrap();
        match self.profile(&profile).client {
            Client::ClaudeCode => {
                let installed = self.installed(Client::ClaudeCode);
                ask_claude(&installed, &self.start(session), &self.folder(&profile))
            }
            // As its server answers it; that way is tried in the window.
            Client::Codex => Heard::codex(
                &std::fs::read_to_string(self.folder(&profile).join("account.json"))
                    .unwrap_or(r#"{"account":null,"requiresOpenaiAuth":true}"#.into()),
            ),
            // Nobody logs in there, and no session of these tests has it.
            Client::OpenCode => unreachable!(),
        }
    }

    fn check(&self, session: i64) -> Seen {
        let (heard, names) = (self.ask(session), self.names(session));
        self.projects.weigh(session, &heard, &names, AT).unwrap()
    }

    fn says(&self, session: i64) -> (Say, &'static str) {
        let seen = self.check(session);
        (seen.say, seen.code)
    }

    /// The user has looked, and it is the right one.
    fn confirm_and_start(&self, session: i64) {
        let now = self.ask(session).now;
        let profile = self.projects.profile_of(session).unwrap();
        self.projects.confirm(&profile, &now, AT).unwrap();
        self.projects.began_with(session, &now, AT).unwrap();
    }
}

#[test]
fn a_first_account_is_asked_about_once_and_then_only_what_differs_is_told() {
    for (profile, client) in [("claude-work", "Claude"), ("codex-work", "Codex")] {
        let mut p = Place::new();
        let session = p.make(profile);
        assert_eq!(p.says(session), (Say::Hold, "logged-out"), "{client}");
        p.log_in(profile, "ana");
        let seen = p.check(session);
        assert_eq!((seen.say, seen.code), (Say::Ask, "never-confirmed"));
        let now = seen.now.unwrap();
        assert_eq!(now.email.as_deref(), Some("ana@example.com"));
        assert_eq!(now.organisation.as_deref(), Some("Example Lab"));
        assert!(now.plan.is_some() && seen.confirmed.is_none() && seen.first.is_none());
        assert_eq!(
            p.says(session),
            (Say::Ask, "never-confirmed"),
            "nothing was confirmed"
        );

        p.confirm_and_start(session);
        for (who, expected) in [
            ("ana", (Say::GoOn, "same")),
            ("ana-plan", (Say::GoOn, "same-new-plan")),
            ("ana-part", (Say::Ask, "not-enough")),
            ("ana-org", (Say::Hold, "other")),
            ("boris", (Say::Hold, "other")),
            ("damaged", (Say::Ask, "not-enough")),
            ("out", (Say::Hold, "logged-out")),
            ("ana", (Say::GoOn, "same")),
        ] {
            if (client, who) == ("Codex", "damaged") {
                continue; // The library of the client refuses it before.
            }
            p.log_in(profile, who);
            assert_eq!(p.says(session), expected, "{client}: {who}");
        }
        // A new session has no first account, so the confirmed one is what differs.
        let new = p.make(profile);
        p.log_in(profile, "boris");
        let seen = p.check(new);
        assert_eq!((seen.say, seen.code), (Say::Hold, "other"));
        assert_eq!(
            seen.confirmed.unwrap().email.as_deref(),
            Some("ana@example.com")
        );
        assert_eq!(
            seen.now.unwrap().email.as_deref(),
            Some("boris@example.com")
        );
        // A record is never replaced by a second "yes".
        p.confirm_and_start(new);
        assert_eq!(p.says(new), (Say::Hold, "other"));
    }
}

#[test]
fn claude_is_asked_as_the_session_is_started_and_another_folder_is_a_hold() {
    let mut p = Place::new();
    let session = p.make("claude-work");
    p.log_in("claude-work", "ana");
    assert!(!p.ask(session).elsewhere);
    // What was inherited did not reach it.
    let asked = std::fs::read_to_string(p.folder("claude-work").join("asked.txt")).unwrap();
    assert_eq!(asked.trim(), "ANTHROPIC_CONFIG_DIR CLAUDE_CONFIG_DIR");
    p.confirm_and_start(session);

    p.log_in("claude-work", "ana-folder");
    assert_eq!(p.says(session), (Say::Hold, "other-folder"));
    p.log_in("claude-work", "ana");
    assert_eq!(p.says(session), (Say::GoOn, "same"));
    // The program is gone, or does not answer as it should.
    let mut broken = p.installed(Client::ClaudeCode);
    broken.first_arguments = vec!["--version".into()];
    let folder = p.folder("claude-work");
    let heard = ask_claude(&broken, &p.start(session), &folder);
    assert_eq!(heard.now, Now::Unread(Gap::Damaged));
    broken.program = folder.join("няма.exe");
    assert_eq!(
        ask_claude(&broken, &p.start(session), &folder),
        Heard::nothing()
    );
}

#[test]
fn a_variable_by_which_somebody_else_pays_is_a_hold_that_names_it() {
    let mut p = Place::new();
    let session = p.make("claude-work");
    p.log_in("claude-work", "ana");
    p.confirm_and_start(session);
    let heard = p.ask(session);
    let mut names = p.names(session);
    names.push("ANTHROPIC_AUTH_TOKEN".into());
    let seen = p.projects.weigh(session, &heard, &names, AT).unwrap();
    assert_eq!((seen.say, seen.code), (Say::Hold, "payer"));
    assert_eq!(seen.payers, ["ANTHROPIC_AUTH_TOKEN"]);
    // Claude Code itself says that it has a key, whatever the names are.
    p.log_in("claude-work", "ana-key");
    let seen = p.check(session);
    assert_eq!(
        (seen.say, seen.payers),
        (Say::Hold, vec!["ANTHROPIC_API_KEY"])
    );
}

#[test]
fn the_accounts_of_one_client_do_not_mix_and_are_there_after_a_restart() {
    let mut p = Place::new();
    let [one, two] = ["claude-personal", "claude-work"].map(|profile| p.make(profile));
    p.log_in("claude-personal", "ana");
    p.log_in("claude-work", "boris");
    p.confirm_and_start(one);
    assert_eq!(p.says(one), (Say::GoOn, "same"));
    assert_eq!(
        p.says(two),
        (Say::Ask, "never-confirmed"),
        "the other is not confirmed by it"
    );
    p.confirm_and_start(two);
    p.log_in("claude-work", "ana");
    assert_eq!(p.says(two), (Say::Hold, "other"));

    drop(std::mem::replace(&mut p.projects, {
        let other = tempfile::tempdir().unwrap();
        Projects::open(other.path()).unwrap()
    }));
    p.projects = Projects::open(&p.store.root).unwrap();
    assert_eq!(p.says(one), (Say::GoOn, "same"));
    let kept = p.projects.accounts().unwrap();
    let emails: Vec<_> = kept
        .iter()
        .map(|a| a.confirmed.as_ref().and_then(|c| c.email.as_deref()))
        .collect();
    let [ana, boris] = ["ana@example.com", "boris@example.com"].map(Some);
    assert_eq!(emails, [ana, boris, None, None]);
    assert_eq!(kept[0].last_check, Some(AT));
    assert_eq!((kept[0].confirmed_at, kept[2].last_check), (Some(AT), None));
}

#[test]
fn a_session_stays_with_its_first_account_also_when_another_one_is_confirmed() {
    let mut p = Place::new();
    let session = p.make("claude-work");
    p.log_in("claude-work", "ana");
    p.confirm_and_start(session);
    p.projects.started(session, None).unwrap();

    p.log_in("claude-work", "boris");
    p.projects.forget_account("claude-work").unwrap();
    let new = p.make("claude-work");
    assert_eq!(p.says(new), (Say::Ask, "never-confirmed"));
    p.confirm_and_start(new);
    assert_eq!(p.says(new), (Say::GoOn, "same"));
    let seen = p.check(session);
    assert_eq!((seen.say, seen.code), (Say::Hold, "new-session"));
    assert_eq!(
        seen.first.unwrap().email.as_deref(),
        Some("ana@example.com")
    );
    assert_eq!(
        seen.confirmed.unwrap().email.as_deref(),
        Some("boris@example.com")
    );
    // With somebody who is not the confirmed one a new session is no way out.
    p.log_in("claude-work", "ana");
    assert_eq!(p.says(session), (Say::Hold, "other"));
    p.log_in("claude-work", "boris");
    // A new conversation in it is a new beginning.
    p.projects.forget_conversation(session).unwrap();
    assert_eq!(p.says(session), (Say::GoOn, "same"));
}

#[test]
fn a_session_older_than_the_check_is_asked_about_once() {
    let mut p = Place::new();
    let [old, new] = [(); 2].map(|()| p.make("claude-work"));
    p.projects.started(old, None).unwrap();
    p.log_in("claude-work", "ana");
    p.confirm_and_start(new);
    let seen = p.check(old);
    assert_eq!(
        (seen.say, seen.code, seen.first_unknown),
        (Say::Ask, "not-enough", true)
    );
    p.confirm_and_start(old);
    assert_eq!(p.says(old), (Say::GoOn, "same"));
}

#[test]
fn a_refusal_holds_and_nothing_heard_is_no_yes() {
    let mut p = Place::new();
    let session = p.make("codex-work");
    p.log_in("codex-work", "ana");
    p.confirm_and_start(session);
    let names = p.names(session);
    let of = |heard: Heard| {
        let seen = p.projects.weigh(session, &heard, &names, AT).unwrap();
        (seen.say, seen.code)
    };
    assert_eq!(of(Now::Refused.into()), (Say::Hold, "refused"));
    assert_eq!(of(Heard::nothing()), (Say::Ask, "not-enough"));
    // Without a login there is nothing to keep.
    let other = p.make("codex-personal");
    let profile = p.projects.profile_of(other).unwrap();
    p.projects.confirm(&profile, &Now::Refused, AT).unwrap();
    p.projects.began_with(other, &Now::LoggedOut, AT).unwrap();
    assert!(p.projects.accounts().unwrap()[2].confirmed.is_none());
    assert!(p.projects.weigh(99, &Heard::nothing(), &[], AT).is_err());
}

#[test]
fn a_login_that_does_not_say_its_folder_is_not_enough() {
    let folder = tempfile::tempdir().unwrap();
    let text = |more: &str| {
        format!(
            r#"{{"loggedIn":true,"authMethod":"claude.ai","apiProvider":"firstParty",
            "email":"ana@example.com","orgId":"1","orgName":"L","subscriptionType":"max"{more}}}"#
        )
    };
    let heard = Heard::claude(&text(""), folder.path());
    assert_eq!(heard.now, Now::Unread(Gap::Field("configDirectory")));
    let with = |path: &Path| {
        let path = serde_json::to_string(path.to_str().unwrap()).unwrap();
        Heard::claude(
            &text(&format!(r#","configDirectory":{path}"#)),
            folder.path(),
        )
    };
    assert!(matches!(
        with(folder.path()),
        Heard {
            now: Now::Login(_),
            elsewhere: false
        }
    ));
    let upper = folder.path().to_str().unwrap().to_uppercase();
    assert!(
        !with(Path::new(&upper)).elsewhere,
        "Windows does not tell the case"
    );
    assert!(with(&folder.path().join("няма")).elsewhere);
    assert!(with(folder.path().parent().unwrap()).elsewhere);
}

/// The made-up logins of Codex mean for the library what their names say.
#[test]
fn the_people_of_the_stand_in_differ_as_they_are_called() {
    let p = Place::new();
    let read = |who: &str| {
        p.log_in("codex-work", who);
        read_codex(&std::fs::read_to_string(p.folder("codex-work").join("account.json")).unwrap())
    };
    let first = desk_accounts::Confirmed::new(&read("ana"), AT).unwrap();
    let finding = |who: &str| {
        let answer = desk_accounts::check(&desk_accounts::Question {
            client: desk_accounts::Client::Codex,
            confirmed: Some(&first),
            now: &read(who),
            variables: &[],
            session: desk_accounts::Session::New,
        });
        answer.finding
    };
    let other = |all: &[Difference]| Finding::Other(all.to_vec());
    assert_eq!(finding("ana-org"), other(&[Difference::Organisation]));
    assert_eq!(
        finding("boris"),
        other(&[Difference::Person, Difference::Organisation])
    );
    assert_eq!(finding("ana-plan"), Finding::Same { plan_changed: true });
}

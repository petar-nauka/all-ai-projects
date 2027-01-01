//! Who is logged in, played with people who do not exist. Claude Code is asked by
//! `auth status --json`; the stand-in of Codex reads `account.json` by itself. Both files
//! are in the folder of the account and nobody but a test, a trial or the person who tries
//! the window by hand changes them: `--log-in <who>` or, in a terminal, `login <who>`.

use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Everybody that can log in, with what is different.
pub const WHO: [&str; 9] = [
    "ana",        // Example Lab
    "boris",      // another person, in Example Studio
    "ana-org",    // the same email in another organisation
    "ana-plan",   // the same account with another plan
    "ana-part",   // the organisation is not shown
    "ana-key",    // a key from a variable of the environment pays (Claude Code)
    "ana-folder", // the login of another folder (Claude Code)
    "damaged",    // an answer that cannot be read
    "out",        // nobody
];

fn folder() -> Option<(bool, PathBuf)> {
    let of = |name| std::env::var_os(name).map(PathBuf::from);
    of("CODEX_HOME")
        .map(|f| (true, f))
        .or_else(|| of("CLAUDE_CONFIG_DIR").map(|f| (false, f)))
}

fn file(codex: bool, home: &Path) -> PathBuf {
    home.join(if codex { "account.json" } else { "login.json" })
}

fn claude(who: &str) -> Option<Value> {
    let (email, id, organisation) = match who {
        "boris" => ("boris@example.com", "22222222", "Example Studio"),
        "ana-org" => ("ana@example.com", "33333333", "Example Press"),
        _ => ("ana@example.com", "11111111", "Example Lab"),
    };
    let mut login = json!({
        "loggedIn": true,
        "authMethod": "claude.ai",
        "apiProvider": "firstParty",
        "analyticsDisabled": false,
        "email": email,
        "orgId": format!("{id}-aaaa-4aaa-8aaa-{id}1111"),
        "orgName": organisation,
        "subscriptionType": if who == "ana-plan" { "max" } else { "team" },
    });
    let fields = login.as_object_mut()?;
    match who {
        "ana-part" => {
            fields.remove("orgId");
            fields.remove("orgName");
        }
        "ana-key" => {
            fields.insert("apiKeySource".into(), "ANTHROPIC_API_KEY".into());
        }
        "ana-folder" => {
            let other = std::env::var_os("SystemRoot")?.into_string().ok()?;
            fields.insert("configDirectory".into(), other.into());
        }
        "damaged" => return Some("not what was asked for".into()),
        _ => {}
    }
    Some(login)
}

fn codex(who: &str) -> Option<Value> {
    let (email, organisation) = match who {
        "boris" => ("boris@example.com", "Example Studio"),
        "ana-org" => ("ana@example.com", "Example Press"),
        _ => ("ana@example.com", "Example Lab"),
    };
    let id = organisation.replace(' ', "-").to_lowercase();
    let name = email.split('@').next()?;
    let mut answer = json!({
        "account": {
            "type": "chatgpt",
            "email": email,
            "planType": if who == "ana-plan" { "pro" } else { "business" },
            "workspaceName": organisation,
        },
        "requiresOpenaiAuth": true,
        "userId": format!("user-{name}"),
        "workspaceRouting": {
            "accountRoutingOverride": "NO_CONSTRAINT",
            "backendOrigin": "https://example.com",
            "chatgptAccountId": id,
        },
    });
    if who == "ana-part" {
        answer.as_object_mut()?.remove("workspaceRouting");
        answer["account"].as_object_mut()?.remove("workspaceName");
    }
    Some(answer)
}

/// Changes who is logged in, in the folder that the environment names.
pub fn log_in(who: &str) -> Result<String, String> {
    if !WHO.contains(&who) {
        return Err(format!("nobody is called so; one of: {}", WHO.join(", ")));
    }
    let (is_codex, home) = folder().ok_or("the folder of the account is not given")?;
    let file = file(is_codex, &home);
    if who == "out" {
        return match fs::remove_file(file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok("out".into()),
        };
    }
    let login = if is_codex { codex(who) } else { claude(who) }.ok_or("no such login")?;
    fs::write(file, login.to_string()).map_err(|e| e.to_string())?;
    Ok(who.into())
}

/// `claude auth status --json`: the answer, and the code with which Claude Code ends. Each
/// question leaves a line with the names of the variables it came with, never a value.
pub fn status(names: &[String]) -> (String, i32) {
    let Some((_, home)) = folder() else {
        return (String::new(), 2);
    };
    if let Ok(mut asked) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join("asked.txt"))
    {
        let _ = writeln!(asked, "{}", names.join(" "));
    }
    let kept = fs::read(home.join("login.json")).ok();
    let mut answer = match kept.map(|text| serde_json::from_slice(&text)) {
        None => json!({
            "loggedIn": false, "authMethod": "none", "apiProvider": "firstParty",
            "analyticsDisabled": false,
        }),
        Some(Ok(login)) => login,
        Some(Err(_)) => Value::Null,
    };
    let Some(fields) = answer.as_object_mut() else {
        return ("the settings cannot be read".into(), 0);
    };
    fields
        .entry("configDirectory")
        .or_insert_with(|| home.to_string_lossy().into());
    let code = i32::from(answer["loggedIn"] != true);
    (format!("{answer:#}"), code)
}

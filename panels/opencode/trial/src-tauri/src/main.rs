//! A window for trying the OpenCode panel, apart from the program and its data. OpenCode is played by
//! `desk-opencode-play`, and the model by a service on this computer. Or, when a variable says where it
//! is, the real `opencode.exe` runs against that same made-up service: nothing here can lead elsewhere.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "../../../bridge/tests/common/service.rs"]
mod service;

use desk_opencode_talk::{Goal, Keep, Let, Model, Patience, Price, Service, Setup, To, What};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

/// Another place for the data, for the tests.
const DATA_FOLDER_VARIABLE: &str = "DESK_OPENCODE_TRIAL_DIR";
/// For the tests: a file for the addresses of links, in place of the browser.
const LINKS_VARIABLE: &str = "DESK_OPENCODE_TRIAL_LINKS";
/// The real program, in place of the one that plays it. Only for a start under a watch.
const PROGRAM_VARIABLE: &str = "DESK_OPENCODE_TRIAL_PROGRAM";
/// What OpenCode sees of ours. No key and no login is among them.
const LET: [&str; 6] = ["SystemRoot", "SystemDrive", "ComSpec", "PATHEXT", "windir", "Path"];

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let given = std::env::var_os(DATA_FOLDER_VARIABLE).filter(|place| !place.is_empty());
            let root = match given {
                Some(place) => std::path::absolute(PathBuf::from(place))?,
                None => app.path().local_data_dir()?.join("Project Desk OpenCode Trial"),
            };
            let port = service::begin()?;
            let beside = std::env::current_exe()?;
            let beside = beside.parent().ok_or("the program has no folder")?;
            let program = std::env::var_os(PROGRAM_VARIABLE)
                .map_or_else(|| beside.join("desk-opencode-play.exe"), PathBuf::from);
            let (project, data) = (root.join("Пробна градина"), root.join("opencode"));
            for folder in [&project, &data, &root.join("home"), &root.join("temp")] {
                std::fs::create_dir_all(folder)?;
            }
            let plan = "# План\n\n1. Купи семена\n2. Полей\n3. Окопай\n4. Чакай\n5. Бери\n";
            for (name, text) in [("план.md", plan), ("списък.md", "- семена\n- лейка\n")]
            {
                if !project.join(name).exists() {
                    std::fs::write(project.join(name), text)?;
                }
            }
            let mut variables: Vec<_> = LET
                .iter()
                .filter_map(|name| Some(((*name).into(), std::env::var_os(name)?)))
                .collect();
            for (name, place) in [
                ("USERPROFILE", "home"),
                ("APPDATA", "home"),
                ("LOCALAPPDATA", "home"),
                ("TEMP", "temp"),
                ("TMP", "temp"),
            ] {
                variables.push((name.into(), root.join(place).into()));
            }
            // Slow enough to be seen, as the real one is.
            variables.push(("PLAY_SLOW".into(), "3000".into()));
            let list = move |name: &str| {
                let missing = name.starts_with("missing");
                let mut variables = variables.clone();
                if name.starts_with("version") {
                    variables.push(("PLAY_VERSION".into(), "2.7.0".into()));
                }
                let has_key = !name.starts_with("nokey");
                Some(What {
                    program: if missing { PathBuf::new() } else { program.clone() },
                    project: project.clone(),
                    data: data.clone(),
                    variables,
                    to: Service::new(
                        "Ollama",
                        Goal::Known(To::Here(port), "/v1/chat/completions".into()),
                    ),
                    here: false,
                    servers: Default::default(),
                    model: Model {
                        id: "glm-5.3-flash".into(),
                        price: Some(Price { input: 150, output: 500 }),
                        context: 200_000,
                        output: 32_000,
                    },
                    priced: "31.12".into(),
                    key: Arc::new(move || {
                        let key = has_key.then(|| "sk-made-up-KEY-444".into())?;
                        Some(Let { key: Some(key), until_over: Box::new(()) })
                    }),
                    before: None,
                    search: None,
                    may_send: Arc::new(|| Ok(())),
                    answer: Patience {
                        step: Duration::from_secs(60),
                        all: Duration::from_secs(600),
                    },
                    patience: Duration::from_secs(60),
                    conversation: None,
                })
            };
            let links = std::env::var_os(LINKS_VARIABLE);
            let open = move |address: &str| {
                let Some(file) = &links else {
                    return Err("в пробата не се отваря браузър".into());
                };
                let file = OpenOptions::new().create(true).append(true).open(file);
                file.and_then(|mut f| writeln!(f, "{address}")).map_err(|e| e.to_string())
            };
            let folder = root.join("kept");
            let setup = Setup::new(list, open).keeping(move |_, _, _| {
                Some(Keep {
                    folder: folder.clone(),
                    account: "ollama".into(),
                    account_name: "Ollama".into(),
                })
            });
            app.handle().plugin(setup.build())?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Проба на разговор с OpenCode")
                .inner_size(1000.0, 760.0)
                .min_inner_size(480.0, 420.0)
                .data_directory(root.join("webview"))
                .general_autofill_enabled(false)
                .browser_accelerator_keys(false)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the trial window could not start");
}

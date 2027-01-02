//! For the tests only. Four parts in one program:
//!
//! - `session`: plays Claude Code or Codex. It reads orders, one JSON in a line, runs programs and
//!   gives back what they printed.
//! - `window DATA PROJECT ANSWER -- arguments of desk-secret`: plays Project Desk with one session
//!   in it, and the user, who answers `once`, `session`, `no` or `nobody`. In a folder without
//!   secrets it puts one that is made up, „Проба“.
//! - with a program of its own name in the folder `real` beside it, for example `real\codex.exe`:
//!   stands before the stand-in for Codex in a trial of the main window. See [`before`].
//! - all others: a command that has a secret and does something with it.
#[path = "../../tests/common/job.rs"]
mod job;

use desk_secret_use::{
    Answer, HelperNews, HelperSetup, News, Question, Session, Setup, Uses, VARIABLE, Window,
};
use desk_secrets::{Hidden, Project, Store};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::Duration;
use std::{env, process, thread};

fn main() {
    let me = env::current_exe().unwrap();
    let real = me.with_file_name("real").join(me.file_name().unwrap());
    let arguments: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let code = match &arguments[..] {
        _ if real.is_file() => before(&real, &me.with_file_name("asks"), &arguments),
        ["session"] => session(),
        ["window", data, project, answer, "--", rest @ ..] => window(data, project, answer, rest),
        _ => command(&arguments),
    };
    process::exit(code.unwrap_or(99));
}

/// Starts the real one, gives it all that is its own and ends as it does. Meanwhile, if it has the
/// word of a session, it plays what that program would run by itself: `<its number>.json` in `asks`
/// says that it is here, `<number>-<n>.order` is an order, and `<number>-<n>.done` what came of it.
fn before(real: &Path, asks: &Path, arguments: &[&str]) -> io::Result<i32> {
    let mut real = Command::new(real).args(arguments).spawn()?;
    if env::var_os(VARIABLE).is_some() {
        let asks = asks.to_owned();
        let own = |name: &str| env::var(name).unwrap_or_default();
        let here = json!({
            "folder": env::current_dir()?,
            "account": own("CLAUDE_CONFIG_DIR") + &own("CODEX_HOME"),
            "arguments": arguments,
            "path": own("PATH"),
        });
        fs::create_dir_all(&asks)?;
        fs::write(asks.join(format!("{}.json", process::id())), here.to_string())?;
        thread::spawn(move || orders(&asks));
    }
    Ok(real.wait()?.code().unwrap_or(94))
}

fn orders(asks: &Path) -> io::Result<()> {
    for number in 1.. {
        let file = |what| asks.join(format!("{}-{number}.{what}", process::id()));
        let order = loop {
            match fs::read(file("order")) {
                Ok(order) => break order,
                Err(_) => thread::sleep(Duration::from_millis(50)),
            }
        };
        let order: Value = serde_json::from_slice(&order)?;
        let (done, half) = (file("done"), file("half"));
        thread::spawn(move || -> io::Result<()> {
            let mut one = ordered(&order);
            if order["open"] == true {
                one.stdin(Stdio::piped());
            }
            // With `open` its input stays open and silent until it ends by itself.
            let ends = |mut child: Child| {
                let _open = child.stdin.take();
                child.wait_with_output()
            };
            let said = match one.spawn().and_then(ends) {
                Ok(end) => ended(&end),
                Err(why) => json!({ "errors": why.to_string() }),
            };
            fs::write(&half, said.to_string())?;
            fs::rename(half, done)
        });
    }
    Ok(())
}

/// An order: `number`, `program`, `arguments`, and if wanted `folder`, `variables` and `input`, a file; with
/// `unread` nobody reads what it prints. Or `stop`: the number of one that runs.
fn session() -> io::Result<i32> {
    let running = Arc::new(Mutex::new(HashMap::new()));
    let talks = Arc::new(Mutex::new(HashMap::<u64, ChildStdin>::new()));
    for line in io::stdin().lines() {
        let order: Value = serde_json::from_str(&line?)?;
        if let Some(number) = order["stop"].as_u64() {
            if let Some(child) = running.lock().unwrap().remove(&number) {
                stop(child);
            }
            continue;
        }
        let number = order["number"].as_u64().unwrap_or_default();
        // To one that talks: a text, or nothing as the end of its input.
        if let Some(to) = order["to"].as_u64() {
            let mut talks = talks.lock().unwrap();
            match order["text"].as_str() {
                Some(text) => talks.get_mut(&to).unwrap().write_all(text.as_bytes())?,
                None => drop(talks.remove(&to)),
            }
            continue;
        }
        let mut order_of = ordered(&order);
        if order["talks"] == true {
            order_of.stdin(Stdio::piped());
        }
        let mut child = order_of.spawn()?;
        if order["talks"] == true {
            // Each line that it prints is told at once, and at its end the rest.
            talks.lock().unwrap().insert(number, child.stdin.take().unwrap());
            running.lock().unwrap().insert(number, child.id());
            let output = io::BufReader::new(child.stdout.take().unwrap());
            thread::spawn(move || {
                for line in output.lines().map_while(Result::ok) {
                    println!("{}", json!({ "number": number, "line": line }));
                }
                let mut said = ended(&child.wait_with_output().unwrap());
                said["number"] = json!(number);
                println!("{said}");
            });
            continue;
        }
        if order["unread"] == true {
            // Its output stays in it: a program that waits for a reader who does not come.
            thread::spawn(move || child.wait());
            continue;
        }
        running.lock().unwrap().insert(number, child.id());
        let running = running.clone();
        thread::spawn(move || {
            let done = child.wait_with_output().unwrap();
            running.lock().unwrap().remove(&number);
            let mut said = ended(&done);
            said["number"] = json!(number);
            println!("{said}");
        });
    }
    Ok(0)
}

fn ordered(order: &Value) -> Command {
    let words = |of: &Value| -> Vec<String> {
        of.as_array().into_iter().flatten().filter_map(|w| Some(w.as_str()?.into())).collect()
    };
    let mut command = Command::new(order["program"].as_str().unwrap_or_default());
    command.args(words(&order["arguments"])).stdin(Stdio::null());
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(file) = order["input"].as_str().and_then(|file| fs::File::open(file).ok()) {
        command.stdin(file);
    }
    if let Some(folder) = order["folder"].as_str() {
        command.current_dir(folder);
    }
    for (name, value) in order["variables"].as_object().into_iter().flatten() {
        command.env(name, value.as_str().unwrap_or_default());
    }
    command
}

fn ended(done: &Output) -> Value {
    json!({
        "code": done.status.code(),
        "length": done.stdout.len(),
        "output": String::from_utf8_lossy(&done.stdout),
        "errors": String::from_utf8_lossy(&done.stderr),
    })
}

fn stop(number: u32) {
    let killed = Command::new("taskkill").args(["/F", "/PID", &number.to_string()]).output();
    assert!(killed.is_ok_and(|k| k.status.success()));
}

struct Person {
    answer: Option<Answer>,
    uses: OnceLock<Weak<Uses>>,
}

impl Window for Person {
    fn ask(&self, question: Question) {
        println!("{}", json!({ "question": question }));
        if let (Some(answer), Some(uses)) = (self.answer, self.uses.get().and_then(Weak::upgrade)) {
            uses.answer(question.number, answer);
        }
    }

    fn tell(&self, news: News) {
        println!("{}", json!({ "news": news }));
    }

    fn helper(&self, news: HelperNews) {
        println!("{}", json!({ "helper": news }));
    }
}

fn window(data: &str, project: &str, answer: &str, arguments: &[&str]) -> io::Result<i32> {
    let answer = match answer {
        "once" => Some(Answer::Once),
        "session" => Some(Answer::UntilTheEnd),
        "no" => Some(Answer::No),
        _ => None,
    };
    let person = Arc::new(Person { answer, uses: OnceLock::new() });
    let project = std::path::absolute(project)?.to_string_lossy().into_owned();
    let own = Project { number: 1, folder: project.clone() };
    let store = Store::at(Path::new(data));
    // To try it by hand in an empty folder: the test brings secrets of its own.
    if !Path::new(data).join("secrets.desk").exists() {
        fs::create_dir_all(data)?;
        let value = Hidden::new("made-up-0123456789-abcdef".into());
        store.add("Проба", &value, vec![own.clone()], false).map_err(io::Error::other)?;
    }
    let setup = Setup {
        store,
        folder: data.into(),
        variables: Box::new(|| env::vars_os().collect()),
        patience: Duration::from_secs(20),
        helpers: HelperSetup::none(),
        servers: Box::new(|_| Ok(None)),
        client: PathBuf::new(),
    };
    let uses = Arc::new(Uses::start(setup, person.clone())?);
    let _ = person.uses.set(Arc::downgrade(&uses));

    let word = uses.word()?;
    let (name, content) = word.variable();
    let me = env::current_exe()?;
    let mut command = Command::new(&me);
    command.arg("session").env(name, content).current_dir(&project);
    let (mut child, job) = job::start(command.stdin(Stdio::piped()).stdout(Stdio::piped()))?;
    let session = Session {
        id: "1".into(),
        name: "Проба".into(),
        project: own,
        project_name: "Проба".into(),
        folder: project.into(),
        first: child.id(),
        group: Arc::new(job),
        helpers: true,
        names: false,
        codex: false,
        servers: vec![],
        marks: vec![],
        keys: vec![],
    };
    uses.begin(&word, session)?;
    let order = json!({
        "program": me.with_file_name("desk-secret.exe"),
        "arguments": arguments,
    });
    writeln!(child.stdin.as_mut().unwrap(), "{order}")?;
    let mut done = String::new();
    io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut done)?;
    let done: Value = serde_json::from_str(&done)?;
    println!("{}", json!({ "output": done["output"], "errors": done["errors"] }));
    Ok(done["code"].as_i64().unwrap_or(99) as i32)
}

fn command(arguments: &[&str]) -> io::Result<i32> {
    let value = |name: &str| env::var(name).unwrap_or_else(|_| "no value".into());
    let mut out = io::stdout();
    match arguments {
        // In each way in which a program could print it.
        ["say", name] => {
            let value = value(name);
            let digits: String = value.bytes().map(|b| format!("{b:02x}")).collect();
            println!("plain {value}\njson {}\ndigits {digits}", json!({ "key": value }));
            let (first, second) = value.split_at(value.len() / 2);
            println!("lines {first}\n  {second}\ncolour {first}\x1b[31m{second}\x1b[0m end");
            eprintln!("error {value}!");
        }
        ["slowly", name] => {
            for sign in format!("<{}>", value(name)).chars() {
                write!(out, "{sign}")?;
                out.flush()?;
                thread::sleep(Duration::from_millis(3));
            }
        }
        // Whether it is the right one, without printing it.
        ["is", name, sum] => {
            println!("{}", value(name).bytes().map(u64::from).sum::<u64>().to_string() == *sum)
        }
        ["arguments", rest @ ..] => println!("{}", json!(rest)),
        ["variables"] => {
            let mut names: Vec<String> = env::vars().map(|(name, _)| name.to_uppercase()).collect();
            names.sort();
            println!("{}", json!(names));
        }
        ["folder"] => println!("{}", env::current_dir()?.display()),
        ["exit", code] => return Ok(code.parse().unwrap_or(98)),
        ["reads"] => println!("{} bytes", io::stdin().read_to_end(&mut Vec::new())?),
        ["writes", file] => println!("written: {}", fs::write(file, "new").is_ok()),
        ["much", megabytes] => {
            let line = [b"0123456789 abcdefghi ".repeat(50), b"\n".to_vec()].concat();
            let count = megabytes.parse::<usize>().unwrap_or(1) * 1024 * 1024 / line.len();
            for _ in 0..count {
                out.write_all(&line)?;
            }
            return Ok(7);
        }
        // Another program goes on after this one, with the same output and the same secret.
        ["leaves", file] => {
            Command::new(env::current_exe()?).args(["beats", file]).spawn()?;
            while !Path::new(file).exists() {
                thread::sleep(Duration::from_millis(5));
            }
            println!("left");
        }
        ["serves", rest @ ..] => return serves(rest),
        // Takes a port of this computer and says of each request whether the made-up key was in it.
        ["listens", address, file] => {
            let port = std::net::TcpListener::bind(address)?;
            fs::write(file, "ready")?;
            for one in port.incoming() {
                let mut heard = vec![0; 4096];
                let length = one?.read(&mut heard)?;
                let has_key = String::from_utf8_lossy(&heard[..length]).contains("authorization");
                fs::write(file, format!("asked {has_key}"))?;
            }
        }
        // Asks for this server with the word of the session, as `desk-mcp` does and under another name.
        ["speaks", number] => {
            return Ok(desk_secret_use::desk_mcp([(*number).into()].into_iter()));
        }
        // Each beat says that a program with a secret still runs.
        ["beats", file] => beat(Path::new(file))?,
        // Starts something and is gone at once.
        ["starts", program, rest @ ..] => {
            Command::new(program).args(rest).stdin(Stdio::null()).spawn()?;
        }
        ["after", millis, program, rest @ ..] => {
            thread::sleep(Duration::from_millis(millis.parse().unwrap_or(0)));
            return Ok(Command::new(program).args(rest).status()?.code().unwrap_or(97));
        }
        _ => return Ok(96),
    }
    Ok(0)
}

/// Plays an MCP server: for each line a line. `file`: its number is written there. `stays`: it does not end
/// with its input.
fn serves(how: &[&str]) -> io::Result<i32> {
    if let Some(file) = how.iter().find_map(|word| word.strip_prefix("file=")) {
        fs::write(file, format!("{} .", process::id()))?;
    }
    eprintln!("the server begins with {}", env::var("SHOP_KEY").unwrap_or_default());
    let mut out = io::stdout();
    for line in io::stdin().lines() {
        let line = line?;
        let said = match line.as_str() {
            "key" => json!({ "key": env::var("SHOP_KEY").unwrap_or_default(), "after": "}" }),
            "variables" => json!(env::vars().map(|(name, _)| name).collect::<Vec<_>>()),
            "folder" => json!(env::current_dir()?),
            "arguments" => json!(how),
            "end" => return Ok(5),
            "half" => {
                write!(out, "half")?;
                out.flush()?;
                continue;
            }
            "silence" => continue,
            // As it came.
            _ => {
                writeln!(out, "{line}")?;
                out.flush()?;
                continue;
            }
        };
        writeln!(out, "{said}")?;
        out.flush()?;
    }
    while how.contains(&"stays") {
        thread::sleep(Duration::from_millis(20));
    }
    Ok(0)
}

fn beat(file: &Path) -> io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(file)?;
    // Its number first, so that a test can ask Windows about it.
    write!(file, "{} ", process::id())?;
    loop {
        file.write_all(b".")?;
        // It must not end only because nobody reads: that would hide a program that is left.
        let _ = writeln!(io::stdout(), "beat");
        thread::sleep(Duration::from_millis(20));
    }
}

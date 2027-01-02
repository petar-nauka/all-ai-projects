//! Against made-up services on this computer. No real one is asked here, and the keys are made up.
#![cfg(windows)]

use desk_models::{
    Fits, Goal, Included, Kept, List, Model, NotTyped, PLATFORMS, Place, Price, Servers, Tools,
    Trouble, Typed,
};
use desk_web::{Address, Server};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

const KEY: &str = "made-up-key-0123456789";
const OF_ROUTER: &str = "sk-or-v1-made-up";

struct Heard {
    /// `GET /api/tags`
    what: String,
    key: Option<String>,
    body: String,
    all: String,
}

/// The status and the body for what was asked and for its key.
fn service(answers: impl Fn(&Heard) -> (u16, String) + Send + 'static) -> (u16, Receiver<Heard>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let here = listener.local_addr().unwrap().port();
    let (tell, told) = channel();
    thread::spawn(move || {
        for one in listener.incoming() {
            let mut one = one.unwrap();
            let heard = request(&mut one);
            let (status, body) = answers(&heard);
            let _ = tell.send(heard);
            let more =
                if (300..400).contains(&status) { "Location: http://127.0.0.1:1/\r\n" } else { "" };
            let head = format!(
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n{more}Connection: close\r\n\r\n",
                body.len()
            );
            let _ = one.write_all(head.as_bytes());
            let _ = one.write_all(body.as_bytes());
        }
    });
    (here, told)
}

fn request(one: &mut TcpStream) -> Heard {
    one.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let (mut head, mut byte) = (Vec::new(), [0]);
    while !head.ends_with(b"\r\n\r\n") && matches!(one.read(&mut byte), Ok(1)) {
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    let line = |name: &str| head.lines().find_map(|l| l.strip_prefix(name)).map(str::to_owned);
    let length = line("Content-Length: ").map_or(0, |l| l.parse().unwrap());
    let mut body = vec![0; length];
    one.read_exact(&mut body).unwrap();
    let what = head.split(" HTTP/").next().unwrap().to_owned();
    let key = line("Authorization: Bearer ");
    Heard { what, key, body: String::from_utf8(body).unwrap(), all: head }
}

/// A trial in which these are made up, and nobody else can be reached.
fn only(all: &[(&str, u16)]) -> Servers {
    let text: Vec<_> = all.iter().map(|(id, port)| format!("{id}={port}")).collect();
    Servers::of(true, Some(text.join(", ").as_ref()))
}

fn of(id: &str) -> Place {
    Place::ready(id).unwrap()
}

fn go() -> bool {
    false
}

fn find<'a>(list: &'a List, name: &str) -> &'a Model {
    list.models.iter().find(|m| m.name == name).unwrap()
}

fn known(input: u32, output: u32) -> Price {
    Price::Known { input, output, input_most: input, output_most: output }
}

#[test]
fn the_two_lists_of_the_cloud_are_joined_and_no_key_goes_there() {
    let (ollama, told) = service(|heard| match heard.what.as_str() {
        "GET /api/tags" => (
            200,
            json!({"models": [
                {"name": "glm-5.3-flash", "capabilities": ["completion", "thinking", "tools"]},
                {"name": "clef:27b", "capabilities": ["decision", "vision"]},
                {"name": "brand-new", "capabilities": ["completion", "tools"]},
                {"name": "{file:C:/secret}", "capabilities": ["tools"]},
                {"name": 5},
            ]})
            .to_string(),
        ),
        "GET /v1/models" => (
            200,
            json!({"data": [], "models": [
                {"slug": "glm-5.3-flash", "context_window": 1_048_576},
                {"slug": "clef:27b", "context_window": 65_536},
                {"slug": "brand-new", "context_window": 0},
            ]})
            .to_string(),
        ),
        _ => (404, String::new()),
    });
    let servers = only(&[("ollama-cloud", ollama)]);
    let list = servers.list(&Place::OllamaCloud, Some(KEY), &go).unwrap();
    assert_eq!((list.models.len(), list.left_out), (3, 2));
    assert_eq!(list.prices_read_on.as_deref(), Some(desk_models::PRICES_READ_ON));
    let one = find(&list, "glm-5.3-flash");
    assert_eq!((one.context, one.tools, one.fits), (Some(1_048_576), Tools::Yes, Fits::Yes));
    assert_eq!(one.price, known(150, 500));
    assert_eq!(find(&list, "clef:27b").fits, Fits::NoTools);
    let new = find(&list, "brand-new");
    assert_eq!((new.price, new.context, new.fits), (Price::Unknown, None, Fits::Unknown));
    for heard in told.try_iter() {
        assert_eq!(heard.key, None, "{}", heard.what);
    }
}

#[test]
fn ollama_on_this_computer_tells_what_runs_here_and_what_does_not() {
    let (here, told) = service(|heard| {
        let asked: Value = serde_json::from_str(&heard.body).unwrap_or_default();
        let show = |context: u32, more: Value| {
            let mut said = json!({
                "capabilities": ["completion", "tools"],
                "model_info": {"general.architecture": "qwen9", "qwen9.context_length": context, "qwen9.vision.context_length": 1},
            });
            said.as_object_mut().unwrap().append(&mut more.as_object().unwrap().clone());
            (200, said.to_string())
        };
        match (heard.what.as_str(), asked["model"].as_str()) {
            ("GET /api/version", _) => (200, r#"{"version":"0.31.2"}"#.into()),
            ("GET /api/tags", _) => (
                200,
                json!({"models": [
                    {"name": "loaded:8b"}, {"name": "set:8b"}, {"name": "asleep:8b"}, {"name": "old:latest"}, {"name": "words"},
                    {"name": "glm-5.4:cloud"}, {"name": "renamed", "remote_host": "https://ollama.com", "remote_model": "glm-5.4"},
                    {"name": "tells-later"},
                ]})
                .to_string(),
            ),
            ("GET /api/ps", _) => {
                (200, json!({"models": [{"name": "loaded:8b", "context_length": 4_096}]}).to_string())
            }
            ("POST /api/show", Some("loaded:8b" | "asleep:8b")) => show(131_072, json!({})),
            ("POST /api/show", Some("set:8b")) => {
                show(131_072, json!({"parameters": "temperature 0.7\nnum_ctx                        65536\nstop \"<a>\""}))
            }
            ("POST /api/show", Some("old:latest")) => show(8_192, json!({})),
            ("POST /api/show", Some("words")) => (200, json!({"capabilities": ["embedding"]}).to_string()),
            ("POST /api/show", Some("tells-later")) => show(1, json!({"remote_model": "kimi-k3"})),
            _ => (404, String::new()),
        }
    });
    let servers = only(&[("ollama-here", here)]);
    let list = servers.list(&Place::OllamaHere, None, &go).unwrap();
    let all: Vec<_> =
        list.models.iter().map(|m| (m.name.as_str(), m.context, m.context_here, m.fits)).collect();
    assert_eq!(
        all,
        [
            ("asleep:8b", Some(131_072), None, Fits::Unknown),
            ("loaded:8b", Some(131_072), Some(4_096), Fits::SetShort),
            ("old:latest", Some(8_192), None, Fits::ShortContext),
            ("set:8b", Some(131_072), Some(65_536), Fits::Yes),
            ("words", None, None, Fits::NoTools),
        ]
    );
    assert_eq!((list.away, list.left_out, list.version.as_deref()), (3, 0, Some("0.31.2")));
    assert!(list.models.iter().all(|m| m.price == Price::Free));
    for heard in told.try_iter() {
        assert!(!heard.all.contains("Authorization"), "{}", heard.all);
        // Only these: no other page of it can load, pull or remove a model.
        let good = ["GET /api/version", "GET /api/tags", "GET /api/ps", "POST /api/show"];
        assert!(good.contains(&heard.what.as_str()), "{}", heard.what);
    }

    let runs = |name| servers.runs_here(name, &go);
    assert_eq!(runs("asleep:8b"), Ok(true));
    assert_eq!(runs("glm-5.4:cloud"), Ok(false));
    assert_eq!(runs("renamed"), Ok(false));
    assert_eq!(runs("tells-later"), Ok(false));
    assert_eq!(runs("gone"), Err(Trouble::NotFound));
}

#[test]
fn who_is_not_there_or_is_somebody_else_is_told() {
    let here = |port| only(&[("ollama-here", port)]).list(&Place::OllamaHere, None, &go);
    assert_eq!(here(1), Err(Trouble::NotRunning));
    let (other, _told) = service(|_| (200, r#"{"hello":"there"}"#.into()));
    assert_eq!(here(other), Err(Trouble::BadAnswer));
    assert_eq!(only(&[]).list(&Place::OllamaCloud, None, &go), Err(Trouble::NoNet));
    assert_eq!(only(&[]).list(&Place::OllamaCloud, None, &|| true), Err(Trouble::Stopped));
}

#[test]
fn of_openrouter_only_what_can_talk_at_a_price_that_is_known_before() {
    let talks = json!(["/api/v1/chat/completions"]);
    let (openrouter, told) = service(move |heard| {
        match heard.what.as_str() {
        "GET /api/v1/models" => (
            200,
            json!({"data": [
                {"id": "z-ai/glm-5.3", "name": "Z.ai: <b>GLM</b>\u{202e} 5.3", "context_length": 1_048_576,
                 "top_provider": {"context_length": 200_000, "max_completion_tokens": 943_718},
                 "pricing": {"prompt": "0.0000000774", "completion": "0.000001554"},
                 "supported_parameters": ["tools", "stop"], "endpoints": talks},
                {"id": "z-ai/glm-5.3:free", "context_length": 32_000, "pricing": {"prompt": "0", "completion": "0"},
                 "supported_parameters": ["tools"], "endpoints": talks},
                {"id": "z-ai/glm-5.3:batch", "pricing": {"prompt": "0", "completion": "0"}, "endpoints": ["/api/v1/batches"]},
                {"id": "z-ai/glm-5.3:online", "pricing": {"prompt": "0", "completion": "0"}, "endpoints": talks},
                {"id": "openrouter/auto", "pricing": {"prompt": "-1", "completion": "-1"}, "endpoints": talks},
                {"id": "~z-ai/glm-latest", "pricing": {"prompt": "0", "completion": "0"}, "endpoints": talks},
            ]})
            .to_string(),
        ),
        "GET /api/v1/endpoints/zdr" => (
            200,
            json!({"data": [
                {"model_id": "z-ai/glm-5.3", "safety_retention": false},
                {"model_id": "z-ai/glm-5.3:free", "safety_retention": true},
            ]})
            .to_string(),
        ),
        _ => (404, String::new()),
    }
    });
    let list =
        only(&[("openrouter", openrouter)]).list(&of("openrouter"), Some(OF_ROUTER), &go).unwrap();
    assert_eq!((list.models.len(), list.left_out, list.not_offered), (2, 1, 3));
    let one = find(&list, "z-ai/glm-5.3");
    assert_eq!(one.title.as_deref(), Some("Z.ai: <b>GLM</b> 5.3"));
    assert_eq!((one.price, one.fits, one.stores_nothing), (known(78, 1_554), Fits::Yes, true));
    // An answer is not longer than the whole conversation.
    assert_eq!((one.context, one.answer), (Some(200_000), Some(200_000)));
    let free = find(&list, "z-ai/glm-5.3:free");
    assert_eq!(
        (free.price, free.fits, free.stores_nothing),
        (Price::Free, Fits::ShortContext, false)
    );
    assert!(told.try_iter().all(|heard| heard.key.is_none()));
}

#[test]
fn a_key_is_checked_by_what_costs_nothing_and_a_wrong_one_is_told() {
    let (one, told) = service(|heard| {
        match (heard.what.as_str(), heard.key.as_deref()) {
        ("GET /api/balance", Some(KEY)) => (
            200,
            json!({"included": {"balance_usd": 1.5, "allowance_usd": 60, "period": {}}, "purchased": {"balance_usd": 0}}).to_string(),
        ),
        ("GET /api/v1/key", Some(OF_ROUTER)) => (
            200,
            json!({"data": {"label": "sk-or-v1-mad...e-up", "limit": null, "limit_remaining": null, "usage": 2}}).to_string(),
        ),
        _ => (401, r#"{"error":"no such key made-up-wrong"}"#.into()),
    }
    });
    let servers = only(&[("ollama-cloud", one), ("openrouter", one)]);
    let good = servers.check(&Place::OllamaCloud, &format!(" {KEY}\r\n"), &go).unwrap();
    let included = Some(Included::Sum { left: 150, of: 6_000, until: None });
    assert_eq!((good.sure, good.money.unwrap().included), (true, included));
    let good = servers.check(&of("openrouter"), OF_ROUTER, &go).unwrap();
    assert_eq!((good.sure, good.money.unwrap().used), (true, Some(200)));
    assert_eq!(servers.check(&Place::OllamaCloud, "made-up-wrong", &go), Err(Trouble::WrongKey));
    assert_eq!(told.try_iter().count(), 3);

    // These are never sent.
    for (place, key, why) in [
        (Place::OllamaCloud, OF_ROUTER, Trouble::KeyOfAnother),
        (Place::OllamaCloud, "sk-ant-made-up", Trouble::KeyOfAnother),
        (of("openrouter"), KEY, Trouble::KeyOfAnother),
        (Place::OllamaCloud, "", Trouble::BadKey),
        (Place::OllamaCloud, "two words", Trouble::BadKey),
        (Place::OllamaCloud, "one\r\nX-Two: 2", Trouble::BadKey),
        (Place::OllamaCloud, "ключ", Trouble::BadKey),
        (Place::OllamaHere, KEY, Trouble::BadKey),
    ] {
        assert_eq!(servers.check(&place, key, &go), Err(why), "{place:?} {key:?}");
    }
    assert_eq!(told.try_iter().count(), 0);
}

#[test]
fn another_platform_is_asked_at_its_address() {
    let (one, told) = service(|heard| {
        match heard.what.as_str() {
        "GET /v1/models" => (
            200,
            json!({"object": "list", "data": [
                {"id": "qwen9-coder", "max_model_len": 131_072, "pricing": {"prompt": "0"}}, {"id": "small", "object": "model"},
            ]})
            .to_string(),
        ),
        "GET /bare/models" => (200, r#"[{"id":"alone","context_length":70000}]"#.into()),
        _ => (404, String::new()),
    }
    });
    let typed = |path: &str| Typed::of(&format!("http://127.0.0.1:{}{path}", one)).unwrap();
    let servers = only(&[]);
    let list = servers.list(&Place::Other(typed("/v1/chat/completions")), None, &go).unwrap();
    let coder = find(&list, "qwen9-coder");
    assert_eq!(
        (coder.context, coder.tools, coder.fits),
        (Some(131_072), Tools::Unknown, Fits::Unknown)
    );
    // No other platform is believed about its price.
    assert_eq!(coder.price, Price::Unknown);
    let list = servers.list(&Place::Other(typed("/bare/")), None, &go).unwrap();
    assert_eq!(list.models.len(), 1);
    assert_eq!(servers.list(&Place::Other(typed("/v2")), None, &go), Err(Trouble::NotFound));
    assert_eq!(told.try_iter().count(), 3);
    // Without https a key would go to whoever listens there.
    let here = Place::Other(typed("/v1"));
    assert_eq!(servers.list(&here, Some(KEY), &go), Err(Trouble::BadKey));
    assert_eq!(servers.check(&here, KEY, &go), Err(Trouble::BadKey));
    assert_eq!(told.try_iter().count(), 0);

    let of = |text: &str| Typed::of(text).ok().map(|typed| typed.text().to_owned());
    let plain = Some("https://api.example.com/v1".to_owned());
    for text in ["", "/", "/models", "/chat/completions", "/chat/completions/"] {
        assert_eq!(of(&format!(" https://api.example.com/v1{text}\n")), plain, "{text}");
    }
    assert_eq!(of("HTTPS://Api.Example.com/v1"), plain);
    assert_eq!(of("https://api.example.com/V1").as_deref(), Some("https://api.example.com/V1"));
    for bad in [
        "api.example.com/v1",
        "http://api.example.com/v1",
        "http://192.168.1.5:1234/v1",
        "https://api.example.com/v1?key=1",
        "https://me:word@api.example.com/v1",
        "",
    ] {
        assert_eq!(of(bad), None, "{bad}");
    }
    let host = Typed::of("https://openrouter.ai.example.org:8443/api/v1").unwrap();
    assert_eq!(host.host(), "openrouter.ai.example.org:8443");
}

#[test]
fn every_refusal_is_a_word_of_ours_and_nobody_is_led_elsewhere() {
    for (status, why) in [
        (302, Trouble::BadAnswer),
        (400, Trouble::BadAnswer),
        (401, Trouble::WrongKey),
        (403, Trouble::Refused),
        (404, Trouble::NotFound),
        (429, Trouble::TooMany),
        (503, Trouble::ServiceDown),
    ] {
        let (ollama, told) = service(move |_| (status, r#"{"error":"<script>"}"#.into()));
        let servers = only(&[("ollama-cloud", ollama)]);
        assert_eq!(servers.list(&Place::OllamaCloud, None, &go), Err(why), "{status}");
        let checked = servers.check(&Place::OllamaCloud, KEY, &go);
        if why == Trouble::NotFound {
            // The page that tells is not there any more: that is no fault of the key.
            let checked = checked.unwrap();
            assert_eq!((checked.sure, checked.unread, checked.money), (false, true, None));
        } else {
            assert_eq!(checked, Err(why), "{status}");
        }
        assert!(told.try_iter().count() >= 2);
    }
    for body in ["", "<html>", "5", "{\"models\":5}", "{\"models\":[", "{}"] {
        let (ollama, _told) = service(move |_| (200, body.into()));
        let got = only(&[("ollama-cloud", ollama)]).list(&Place::OllamaCloud, None, &go);
        assert_eq!(got, Err(Trouble::BadAnswer), "{body}");
    }
}

/// Sends without end, or nothing.
fn bad_server(play: impl Fn(TcpStream) + Send + Clone + 'static) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let here = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for one in listener.incoming() {
            let (mut one, play) = (one.unwrap(), play.clone());
            thread::spawn(move || {
                request(&mut one);
                play(one);
            });
        }
    });
    here
}

#[test]
fn an_answer_without_end_is_left_and_one_that_waits_can_be_stopped() {
    let ollama = bad_server(|mut one| {
        let _ = one.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{\"models\":[\"");
        while one.write_all(&[b'a'; 65_536]).is_ok() {}
    });
    let got = only(&[("ollama-cloud", ollama)]).list(&Place::OllamaCloud, None, &go);
    assert_eq!(got, Err(Trouble::TooLong));

    let ollama = bad_server(|one| {
        thread::sleep(Duration::from_secs(20));
        drop(one);
    });
    let begun = Instant::now();
    let stop = || begun.elapsed() > Duration::from_millis(300);
    let got = only(&[("ollama-cloud", ollama)]).list(&Place::OllamaCloud, None, &stop);
    assert_eq!(got, Err(Trouble::Stopped));
    assert!(begun.elapsed() < Duration::from_secs(3));
}

#[test]
fn a_list_stays_on_the_disk_until_there_is_a_newer_whole_one() {
    let folder = tempfile::tempdir().unwrap();
    let kept = Kept::at(&folder.path().join("lists"));
    assert_eq!(kept.read("ollama-cloud"), None);
    let (ollama, _told) = service(|heard| match heard.what.as_str() {
        "GET /api/tags" => {
            (200, r#"{"models":[{"name":"glm-5.4","capabilities":["tools"]}]}"#.into())
        }
        _ => (200, r#"{"models":[]}"#.into()),
    });
    let list = only(&[("ollama-cloud", ollama)]).list(&Place::OllamaCloud, None, &go).unwrap();
    kept.write("ollama-cloud", &list).unwrap();
    kept.write("ollama-cloud", &list).unwrap();
    assert_eq!(kept.read("ollama-cloud"), Some(list.clone()));
    let names = || std::fs::read_dir(folder.path().join("lists")).unwrap().count();
    assert_eq!(names(), 1);
    for bad in ["", "..", "../a", "a/b", "a\\b", "A", "a.b", &"a".repeat(41)] {
        assert!(kept.write(bad, &list).is_err() && kept.read(bad).is_none(), "{bad}");
    }
    // Another program can have written there.
    let file = folder.path().join("lists/ollama-cloud.json");
    let text = std::fs::read_to_string(&file).unwrap();
    for bad in [
        text.replace("glm-5.4", "{env:KEY}"),
        text.replace("null", "\"a\\u202eb\""),
        text[..40].into(),
    ] {
        std::fs::write(&file, bad).unwrap();
        assert_eq!(kept.read("ollama-cloud"), None);
    }
    kept.forget("ollama-cloud").unwrap();
    kept.forget("ollama-cloud").unwrap();
    assert_eq!(names(), 0);
}

/// A service that has one key, a list and, when the list is for everybody, a page that only the key opens.
fn platform(list: &'static str, body: Value, open: bool) -> (u16, Receiver<Heard>) {
    service(move |heard| {
        let good = heard.key.as_deref().is_some_and(|key| key.ends_with("made-up"));
        match heard.what.strip_prefix("GET ").unwrap() {
            path if path == list && (open && heard.key.is_none() || good) => {
                (200, body.to_string())
            }
            "/api/whoami-v2" if good => (200, json!({"name": "somebody"}).to_string()),
            _ => (401, "Missing API key".into()),
        }
    })
}

#[test]
fn at_hugging_face_only_what_is_true_of_each_company_is_said() {
    let one = |context: u32, tools: bool, input: f64, output: f64| {
        json!({
            "provider": "x", "status": "live", "context_length": context, "supports_tools": tools, "is_free": false,
            "pricing": {"input": input, "output": output},
        })
    };
    let gone =
        json!({"provider": "y", "status": "error", "context_length": 1, "supports_tools": false});
    let body = json!({"object": "list", "data": [
        {"id": "a/both", "providers": [one(131_072, true, 0.1, 0.5), one(65_536, true, 0.3, 0.4), gone]},
        {"id": "a/one-cannot", "providers": [one(131_072, true, 0.1, 0.5), one(131_072, false, 0.1, 0.5)]},
        {"id": "a/nobody", "providers": [gone]},
    ]});
    let (port, told) = platform("/v1/models", body, true);
    let (servers, place) = (only(&[("huggingface", port)]), of("huggingface"));
    let list = servers.list(&place, Some("hf_made-up"), &go).unwrap();
    let both = find(&list, "a/both");
    assert_eq!((both.context, both.fits), (Some(65_536), Fits::Yes));
    let price = Price::Known { input: 100, output: 400, input_most: 300, output_most: 500 };
    assert_eq!(both.price, price);
    assert_eq!(find(&list, "a/one-cannot").tools, Tools::Unknown);
    let nobody = find(&list, "a/nobody");
    assert_eq!(
        (nobody.price, nobody.context, nobody.tools),
        (Price::Unknown, None, Tools::Unknown)
    );
    assert!(told.try_iter().all(|heard| heard.key.is_none()));

    let good = servers.check(&place, "hf_made-up", &go).unwrap();
    assert_eq!((good.sure, good.money, good.list), (true, None, None));
    assert_eq!(servers.check(&place, "hf_wrong", &go), Err(Trouble::WrongKey));
    let asked: Vec<_> = told.try_iter().map(|heard| heard.what).collect();
    assert_eq!(asked, ["GET /api/whoami-v2", "GET /api/whoami-v2"]);
    assert_eq!(servers.check(&place, KEY, &go), Err(Trouble::KeyOfAnother));
}

#[test]
fn a_platform_whose_list_needs_a_key_says_so_and_the_list_checks_it() {
    let body = json!([
        {"id": "a/talks", "type": "chat", "context_length": 131_072, "pricing": {"input": 0.3, "output": 1}},
        {"id": "a/draws", "type": "image", "pricing": {"input": 0, "output": 0}},
        {"id": "a/free", "type": "chat", "pricing": {"input": 0, "output": 0}},
    ]);
    let (port, told) = platform("/v1/models", body, false);
    let (servers, place) = (only(&[("together", port)]), of("together"));
    assert_eq!(servers.list(&place, None, &go), Err(Trouble::NeedsKey));
    assert_eq!(told.try_iter().count(), 0);
    let list = servers.check(&place, "made-up", &go).unwrap().list.unwrap();
    assert_eq!((list.models.len(), list.not_offered), (2, 1));
    assert_eq!(find(&list, "a/talks").price, known(300, 1_000));
    // A 0 is not taken for a gift.
    assert_eq!(find(&list, "a/free").price, Price::Unknown);
    assert_eq!(servers.check(&place, "wrong", &go), Err(Trouble::WrongKey));
    for other in ["sk-or-made-up", "hf_made-up", "fw_made-up", "sk-ant-made-up"] {
        assert_eq!(servers.check(&place, other, &go), Err(Trouble::KeyOfAnother), "{other}");
    }

    let body = json!({"data": [
        {"id": "accounts/fireworks/models/glm-5p3", "supports_chat": true, "supports_tools": true, "context_length": 1_048_576},
        {"id": "accounts/fireworks/models/new", "supports_chat": true},
        {"id": "accounts/fireworks/models/flux", "supports_chat": false},
    ]});
    let (port, _told) = platform("/inference/v1/models", body, false);
    let servers = only(&[("fireworks", port)]);
    let list = servers.list(&of("fireworks"), Some("made-up"), &go).unwrap();
    let one = find(&list, "accounts/fireworks/models/glm-5p3");
    assert_eq!((one.price, one.fits), (known(1_400, 4_400), Fits::Yes));
    assert_eq!(find(&list, "accounts/fireworks/models/new").price, Price::Unknown);
    assert_eq!((list.models.len(), list.prices_read_on.is_some()), (2, true));
}

#[test]
fn deepinfra_gives_its_list_to_all_and_refuses_a_wrong_key() {
    let body = json!({"object": "list", "data": [
        {"id": "a/talks", "metadata": {"context_length": 262_144, "max_tokens": 262_144, "tags": ["chat"],
            "pricing": {"input_tokens": 0.09, "output_tokens": 1.1}}},
        {"id": "a/draws", "metadata": {"tags": ["image-gen"], "pricing": {"per_image_unit": 0.1}}},
        {"id": "a/bare", "metadata": null},
    ]});
    let (port, told) = platform("/v1/openai/models", body, true);
    let (servers, place) = (only(&[("deepinfra", port)]), of("deepinfra"));
    let list = servers.list(&place, Some("made-up"), &go).unwrap();
    assert!(told.try_iter().all(|heard| heard.key.is_none()));
    assert_eq!((list.models.len(), list.not_offered), (2, 1));
    let one = find(&list, "a/talks");
    assert_eq!(
        (one.price, one.context, one.tools),
        (known(90, 1_100), Some(262_144), Tools::Unknown)
    );
    assert!(servers.check(&place, "made-up", &go).unwrap().sure);
    assert_eq!(servers.check(&place, "wrong", &go), Err(Trouble::WrongKey));
}

#[test]
fn a_trial_reaches_nobody_and_nothing_else_listens_to_its_variable() {
    let servers = only(&[("together", 51_001)]);
    let at = |servers: &Servers, id: &str| servers.goal(&of(id)).unwrap();
    let goal = |server, path: &str| Goal::Known(server, path.to_owned());
    assert_eq!(at(&servers, "together"), goal(Server::Here(51_001), "/v1/chat/completions"));
    for id in PLATFORMS.iter().map(|one| one.id).chain(["ollama-cloud", "ollama-here"]) {
        let others = servers.goal(&of(id)).unwrap();
        assert!(matches!(others, Goal::Known(Server::Here(1 | 51_001), _)), "{id}");
    }
    let typed = |text: &str| Place::Other(Typed::of(text).unwrap());
    let far = typed("https://api.example.com/v1");
    assert_eq!(servers.goal(&far), None);
    assert_eq!(servers.list(&far, None, &go), Err(Trouble::NoNet));
    assert!(servers.goal(&typed("http://127.0.0.1:5/v1")).is_some());
    assert_eq!(Servers::of(true, None), Servers::of(true, Some("rubbish=,=5,x".as_ref())));

    // Him at work: a variable of Windows leads no key elsewhere.
    let real = Servers::of(false, Some("openrouter=51001,ollama-cloud=51001".as_ref()));
    assert_eq!(real, Servers::default());
    let chat = |base: &str| format!("{base}/chat/completions");
    for (id, host, base) in [
        ("ollama-cloud", "ollama.com", "/v1"),
        ("openrouter", "openrouter.ai", "/api/v1"),
        ("huggingface", "router.huggingface.co", "/v1"),
        ("together", "api.together.ai", "/v1"),
        ("fireworks", "api.fireworks.ai", "/inference/v1"),
        ("deepinfra", "api.deepinfra.com", "/v1/openai"),
    ] {
        assert_eq!(at(&real, id), goal(Server::Web(host), &chat(base)), "{id}");
    }
    assert_eq!(at(&real, "ollama-here"), goal(Server::Here(11_434), "/v1/chat/completions"));
    let written = Address::of("https://api.example.com/v1/chat/completions").unwrap();
    assert_eq!(real.goal(&far), Some(Goal::Written(written)));
    assert!(Place::ready("other-7").is_none() && Place::ready("").is_none());
}

#[test]
fn the_address_of_a_ready_place_is_not_taken_as_another() {
    for (text, id) in [
        ("https://openrouter.ai/api/v1", "openrouter"),
        ("https://OpenRouter.ai:443/api/v1/chat/completions", "openrouter"),
        ("https://openrouter.ai./api/v1", "openrouter"),
        ("https://eu.openrouter.ai/api/v1", "openrouter"),
        ("https://ollama.com/v1", "ollama-cloud"),
        ("https://www.ollama.com/v1", "ollama-cloud"),
        ("https://router.huggingface.co/v1", "huggingface"),
        ("http://127.0.0.1:11434/v1", "ollama-here"),
        ("http://localhost:11434/v1", "ollama-here"),
        ("http://[::1]:11434/v1", "ollama-here"),
    ] {
        assert_eq!(Typed::of(text), Err(NotTyped::Ready(id)), "{text}");
    }
    for text in [
        "https://notollama.com/v1",
        "https://ollama.com.example.org/v1",
        "http://127.0.0.1:1234/v1",
    ] {
        assert!(Typed::of(text).is_ok(), "{text}");
    }
    // A key of a ready platform stays with its company.
    let other = |text: &str| Place::Other(Typed::of(text).unwrap());
    let (us, far) = (other("https://us-api.together.ai/v1"), other("https://api.example.com/v1"));
    let check = |place: &Place, key: &str| only(&[]).check(place, key, &go);
    assert_eq!(check(&us, "tgp_made-up"), Err(Trouble::NoNet));
    assert_eq!(check(&far, "sk-made-up"), Err(Trouble::NoNet));
    for key in ["tgp_made-up", "hf_made-up", "sk-or-made-up"] {
        assert_eq!(check(&far, key), Err(Trouble::KeyOfAnother), "{key}");
    }
    for id in ["together", "fireworks", "deepinfra"] {
        assert_eq!(check(&of(id), "sk-proj-made-up"), Err(Trouble::KeyOfAnother), "{id}");
    }
}

#[test]
fn a_typed_name_is_looked_at_for_what_it_does() {
    for bad in [
        "a/b:online",
        "a/b:free:online",
        "a/b:ONLINE",
        "a/b:batch",
        "openrouter/auto",
        "a b",
        "",
        "{env:X}",
    ] {
        assert_eq!(of("openrouter").model(bad), None, "{bad}");
    }
    for (id, name) in
        [("openrouter", "a/b:free"), ("huggingface", "a/b:cheapest"), ("ollama-cloud", " new:27b ")]
    {
        let model = of(id).model(name).unwrap();
        assert_eq!((model.name.as_str(), model.price), (name.trim(), Price::Unknown));
    }
}

/// As the page of Groq has it: a list for who has a key, the length under another word, and no price.
#[test]
fn groq_fits_as_another_platform() {
    let groq = Typed::of("https://api.groq.com/openai/v1").unwrap();
    assert_eq!((groq.host(), groq.takes_key()), ("api.groq.com", true));
    let Some(Goal::Written(goal)) = Servers::default().goal(&Place::Other(groq)) else { panic!() };
    assert_eq!(Some(goal), Address::of("https://api.groq.com/openai/v1/chat/completions"));
    let body = json!({"object": "list", "data": [
        {"id": "openai/gpt-oss-120b", "object": "model", "active": true, "context_window": 131_072, "public_apps": null},
    ]});
    let (port, _told) = platform("/openai/v1/models", body.clone(), false);
    let typed =
        |port| Place::Other(Typed::of(&format!("http://127.0.0.1:{port}/openai/v1")).unwrap());
    assert_eq!(only(&[]).list(&typed(port), None, &go), Err(Trouble::NeedsKey));
    // No key goes by http, so the form is read where none is asked for.
    let (port, _told) = platform("/openai/v1/models", body, true);
    let list = only(&[]).list(&typed(port), None, &go).unwrap();
    let one = find(&list, "openai/gpt-oss-120b");
    assert_eq!((one.context, one.price, one.fits), (Some(131_072), Price::Unknown, Fits::Unknown));
}

#[test]
fn a_good_key_is_taken_also_when_what_comes_with_it_has_another_form() {
    let other = || {
        service(|heard| match heard.key.as_deref() {
            Some(key) if key.ends_with("good") => (200, r#"{"credits":{"left":"5 USD"}}"#.into()),
            _ => (401, "{}".into()),
        })
    };
    for (id, good, wrong) in [
        ("ollama-cloud", "made-up-good", "made-up"),
        ("openrouter", "sk-or-good", "sk-or-made-up"),
        ("together", "made-up-good", "made-up"),
        ("huggingface", "hf_good", "hf_made-up"),
    ] {
        let (port, _told) = other();
        let servers = only(&[(id, port)]);
        let checked = servers.check(&of(id), good, &go).unwrap();
        // Of Hugging Face nothing is read there, so nothing can be read wrong.
        assert_eq!((checked.sure, checked.unread), (true, id != "huggingface"), "{id}");
        assert_eq!((checked.money, checked.list), (None, None));
        assert_eq!(servers.check(&of(id), wrong, &go), Err(Trouble::WrongKey), "{id}");
    }
    // What is no such answer at all, as the page of somebody between, is no yes.
    let (port, _told) = service(|_| (200, "<html>".into()));
    let got = only(&[("ollama-cloud", port)]).check(&Place::OllamaCloud, KEY, &go);
    assert_eq!(got, Err(Trouble::BadAnswer));
}

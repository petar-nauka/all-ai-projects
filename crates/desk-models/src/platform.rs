//! The platforms that are ready: one row for each, so that another is a row and no new code. All speak the form of OpenAI.
//! What stands in a row was read on the pages of the platform on 2027-01-01; what of it was only heard from a server
//! without a key, or is known from before, is said in the README.

use crate::asked::{PATIENCE, Question, Trouble, Who, count, json, list};
use crate::model::{List, Model, Tools, title};
use crate::price::{Price, for_one, in_thousandths};
use desk_web::Server;
use serde_json::Value;
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
pub struct Platform {
    pub id: &'static str,
    pub name: &'static str,
    /// Written on the card. The key goes here, and where `check` says.
    pub server: Server,
    /// Under it are `/models` and `/chat/completions`.
    pub base: &'static str,
    /// The list comes without a key.
    pub(crate) open_list: bool,
    pub(crate) check: Check,
    /// How its keys begin, when its pages say so.
    pub(crate) begins: Option<&'static str>,
    pub(crate) prices: Prices,
    /// Where a key is made. Of Hugging Face: one that may only ask models.
    pub keys_page: &'static str,
    /// What it says of the text that it gets.
    pub text_page: &'static str,
}

impl Platform {
    pub fn list_needs_key(&self) -> bool {
        !self.open_list
    }

    /// Each name on the web that gets the key, for the card.
    pub fn hosts(&self) -> Vec<String> {
        let more = if let Check::Page(server, _) = self.check { Some(server) } else { None };
        let all = [Some(self.server), more].into_iter().flatten().map(Server::start);
        all.map(|start| start.trim_start_matches("https://").to_owned()).collect()
    }

    /// Whether the name alone says that the place would choose another model, look on the web or answer hours later.
    pub(crate) fn chooses(&self, name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        let mut endings = name.split(':').skip(1);
        self.prices == Prices::Token
            && (name.starts_with("openrouter/")
                || endings.any(|one| ["online", "batch"].contains(&one)))
    }
}

/// How a key is checked at no cost.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Check {
    /// A wrong one gets no list.
    List,
    /// The list is for everybody. This page is not, and nothing of it is read.
    Page(Server, &'static str),
    /// By `/key` of OpenRouter.
    Money,
}

/// How the list says the prices.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Prices {
    /// Texts, dollars for one token. A 0 means free.
    Token,
    /// Numbers, dollars for a million. A 0 can be one that is not sold so, and is not known.
    Million,
    /// The same, for each company that answers for the model. Who it will be is not known before.
    Providers,
    /// Not in the list: name, input, output, as they stand on its page at [`crate::PRICES_READ_ON`].
    Page(&'static [(&'static str, u32, u32)]),
}

pub const PLATFORMS: &[Platform] = &[
    Platform {
        id: "openrouter",
        name: "OpenRouter",
        server: Server::Web("openrouter.ai"),
        base: "/api/v1",
        open_list: true,
        check: Check::Money,
        begins: Some("sk-or-"),
        prices: Prices::Token,
        keys_page: "https://openrouter.ai/settings/keys",
        text_page: "https://openrouter.ai/docs/guides/privacy/provider-logging",
    },
    Platform {
        id: "huggingface",
        name: "Hugging Face",
        server: Server::Web("router.huggingface.co"),
        base: "/v1",
        open_list: true,
        check: Check::Page(Server::Web("huggingface.co"), "/api/whoami-v2"),
        begins: Some("hf_"),
        prices: Prices::Providers,
        keys_page: "https://huggingface.co/settings/tokens/new?ownUserPermissions=inference.serverless.write&tokenType=fineGrained",
        text_page: "https://huggingface.co/docs/inference-providers/security",
    },
    Platform {
        id: "together",
        name: "Together AI",
        server: Server::Web("api.together.ai"),
        base: "/v1",
        open_list: false,
        check: Check::List,
        begins: None,
        prices: Prices::Million,
        keys_page: "https://api.together.ai/settings/api-keys",
        text_page: "https://docs.together.ai/docs/administration/privacy",
    },
    Platform {
        id: "fireworks",
        name: "Fireworks AI",
        server: Server::Web("api.fireworks.ai"),
        base: "/inference/v1",
        open_list: false,
        check: Check::List,
        begins: None,
        prices: Prices::Page(FIREWORKS),
        keys_page: "https://app.fireworks.ai/settings/users/api-keys",
        text_page: "https://docs.fireworks.ai/guides/security_compliance/data_handling",
    },
    Platform {
        id: "deepinfra",
        name: "DeepInfra",
        server: Server::Web("api.deepinfra.com"),
        base: "/v1/openai",
        open_list: true,
        check: Check::List,
        begins: None,
        prices: Prices::Million,
        keys_page: "https://deepinfra.com/dash/api_keys",
        text_page: "https://docs.deepinfra.com/account/data-privacy",
    },
];

/// The column „Standard“ of <https://docs.fireworks.ai/serverless/pricing>.
const FIREWORKS: &[(&str, u32, u32)] = &[
    ("accounts/fireworks/models/ember-1", 3_000, 15_000),
    ("accounts/fireworks/models/muse-spark-open", 1_250, 4_250),
    ("accounts/fireworks/models/inkling-2-small", 300, 1_000),
    ("accounts/fireworks/models/ultramarine-1p5-flash", 300, 1_000),
    ("accounts/fireworks/models/inkling-2-mini", 150, 500),
    ("accounts/fireworks/models/kimi-k3p1-pro", 2_000, 10_000),
    ("accounts/fireworks/models/kimi-k3p2-flash", 300, 1_200),
    ("accounts/fireworks/models/kimi-k3", 3_000, 15_000),
    ("accounts/fireworks/models/deepseek-v4p1-flash", 300, 1_200),
    ("accounts/fireworks/models/deepseek-v4p1-flash-1017", 300, 1_200),
    ("accounts/fireworks/models/deepseek-v4p1-flash-1214", 150, 600),
    ("accounts/fireworks/models/glm-5p3-flash", 150, 500),
    ("accounts/fireworks/models/ultramarine-1-flash", 150, 500),
    ("accounts/fireworks/models/glm-5p4", 1_400, 4_400),
    ("accounts/fireworks/models/glm-5p3", 1_400, 4_400),
    ("accounts/fireworks/models/hy4-flash", 70, 281),
    ("accounts/fireworks/models/qwen4-max", 1_500, 4_500),
    ("accounts/fireworks/models/qwen3p8-max", 2_000, 6_000),
    ("accounts/fireworks/models/minimax-m4", 800, 3_100),
    ("accounts/fireworks/models/minimax-m3", 300, 1_200),
    ("accounts/fireworks/models/minimax-m3p1-flash", 150, 600),
    ("accounts/fireworks/models/nemotron-3p5-super-vl", 200, 500),
    ("accounts/fireworks/models/nemotron-lightning-3p5-30b-a3b", 50, 200),
    ("accounts/fireworks/models/nemotron-3-ultra-nvfp4", 600, 2_400),
];

/// `server`: the one of the row, or a made-up one.
pub(crate) fn models(
    platform: &Platform,
    server: Server,
    key: Option<&str>,
    stop: &dyn Fn() -> bool,
) -> Result<List, Trouble> {
    if key.is_none() && !platform.open_list {
        return Err(Trouble::NeedsKey);
    }
    let all = said(platform, server, key, stop)?;
    // Who stores nothing. Only OpenRouter has such a list, and without it nothing is said.
    let strict = match platform.prices {
        Prices::Token => {
            ask(server, &format!("{}/endpoints/zdr", platform.base), None, stop).unwrap_or_default()
        }
        _ => Value::Null,
    };
    if stop() {
        return Err(Trouble::Stopped);
    }
    read(platform, &all, &strict)
}

fn ask(
    server: Server,
    path: &str,
    key: Option<&str>,
    stop: &dyn Fn() -> bool,
) -> Result<Value, Trouble> {
    let who = Who::Known(server);
    json(&Question { who, path, key, body: None, patience: PATIENCE }, stop)
}

/// The list as it came.
pub(crate) fn said(
    platform: &Platform,
    server: Server,
    key: Option<&str>,
    stop: &dyn Fn() -> bool,
) -> Result<Value, Trouble> {
    ask(server, &format!("{}/models", platform.base), key, stop)
}

/// `strict`: who stores nothing.
pub(crate) fn read(platform: &Platform, said: &Value, strict: &Value) -> Result<List, Trouble> {
    // Some give the list alone.
    let all = said.as_array().map_or_else(|| list(said, "data"), |all| Ok(all.as_slice()))?;
    let strict: HashSet<_> = list(strict, "data")
        .unwrap_or_default()
        .iter()
        .filter(|one| one["safety_retention"] == false)
        .filter_map(|one| one["model_id"].as_str())
        .collect();
    let offered = all
        .iter()
        .filter(|one| talks(one) && !unpriced(one) && !platform.chooses(name(one)))
        .map(|one| {
            let model = model(one, &platform.prices)?;
            Some(Model { stores_nothing: strict.contains(model.name.as_str()), ..model })
        });
    let offered = List::of(offered);
    let not_offered = all.len() - offered.models.len() - offered.left_out;
    let read_on = matches!(platform.prices, Prices::Page(_)).then(|| crate::PRICES_READ_ON.into());
    Ok(List { not_offered, prices_read_on: read_on, ..offered })
}

/// Whether it answers in a conversation, at once. What says nothing of it is taken for one that does.
fn talks(one: &Value) -> bool {
    let has = |said: &Value, word: &str| {
        said.as_array().is_none_or(|all| all.iter().any(|one| one == word))
    };
    let others = ["image", "embedding", "moderation", "rerank", "audio", "video", "transcribe"];
    // The others at OpenRouter are half as dear, for an answer some hours later.
    has(&one["endpoints"], "/api/v1/chat/completions")
        && has(&one["metadata"]["tags"], "chat")
        && has(&one["architecture"]["output_modalities"], "text")
        && one["supports_chat"] != false
        && !one["type"].as_str().is_some_and(|kind| others.contains(&kind))
}

fn name(one: &Value) -> &str {
    one["id"].as_str().unwrap_or_default()
}

/// Nobody knows its price before. Such a one is not offered.
fn unpriced(one: &Value) -> bool {
    let under_zero = |name: &str| one["pricing"][name].as_str().is_some_and(|p| p.starts_with('-'));
    under_zero("prompt") || under_zero("completion")
}

pub(crate) fn length(one: &Value) -> Option<u32> {
    let words = ["context_length", "context_window", "max_model_len"];
    let own = words.iter().find_map(|word| count(&one[*word]));
    let others = [&one["top_provider"]["context_length"], &one["metadata"]["context_length"]];
    own.into_iter().chain(others.into_iter().filter_map(count)).min()
}

fn can(one: &Value) -> Option<bool> {
    let said = one["supports_tools"].as_bool();
    let all = one["supported_parameters"].as_array();
    said.or_else(|| all.map(|all| all.iter().any(|one| one == "tools")))
}

fn model(one: &Value, prices: &Prices) -> Option<Model> {
    let model = Model::new(one["id"].as_str()?)?;
    let title = title(&one["name"]).or_else(|| title(&one["display_name"]));
    let live = |one: &&Value| one["status"].as_str().is_none_or(|status| status == "live");
    let providers: Vec<_> =
        one["providers"].as_array().into_iter().flatten().filter(live).collect();
    // Each of them may be the one that answers, so only what is true of all is said.
    let all_can = || {
        let all: Vec<_> = providers.iter().map(|one| can(one)).collect();
        all.first().copied().flatten().filter(|first| all.iter().all(|one| *one == Some(*first)))
    };
    let tools = match can(one).or_else(all_can) {
        Some(true) => Tools::Yes,
        Some(false) => Tools::No,
        None => Tools::Unknown,
    };
    let context = length(one).or_else(|| providers.iter().filter_map(|one| length(one)).min());
    let answers = [
        &one["top_provider"]["max_completion_tokens"],
        &one["max_completion_tokens"],
        &one["metadata"]["max_tokens"],
    ];
    let of_all = || providers.iter().filter_map(|one| count(&one["max_completion_tokens"])).min();
    let answer = answers.into_iter().find_map(count).or_else(of_all);
    let (price, cache_write, other_charges) = match prices {
        Prices::Token => for_tokens(&one["pricing"]),
        Prices::Million => {
            let said = if one["pricing"].is_null() { &one["metadata"] } else { one };
            (for_millions(&[&said["pricing"]]), None, false)
        }
        Prices::Providers => {
            let all: Vec<_> = providers.iter().map(|one| &one["pricing"]).collect();
            (for_millions(&all), None, false)
        }
        Prices::Page(all) => {
            let found = all.iter().find(|one| one.0 == model.name);
            (found.map_or(Price::Unknown, |one| Price::always(one.1, one.2)), None, false)
        }
    };
    let model = Model { title, context, answer, tools, price, cache_write, other_charges, ..model };
    Some(model.judged(false))
}

/// The lowest and the highest of these, when all are known.
fn for_millions(all: &[&Value]) -> Price {
    let each = |names: [&str; 2]| -> Option<Vec<u32>> {
        let one = |said: &&Value| names.iter().find_map(|name| in_thousandths(&said[*name]));
        all.iter().map(one).collect()
    };
    let (Some(input), Some(output)) =
        (each(["input", "input_tokens"]), each(["output", "output_tokens"]))
    else {
        return Price::Unknown;
    };
    match (input.iter().min(), input.iter().max(), output.iter().min(), output.iter().max()) {
        (Some(&input), Some(&input_most), Some(&output), Some(&output_most)) if output > 0 => {
            Price::Known { input, output, input_most, output_most }
        }
        _ => Price::Unknown,
    }
}

/// The price, that of writing to the memory of the service, and whether there is something beside the tokens. Dollars for
/// one token, as texts.
fn for_tokens(said: &Value) -> (Price, Option<u32>, bool) {
    // `overrides`: other prices by the hour or from some length on.
    let others = said["overrides"].as_array().map(Vec::as_slice).unwrap_or_default();
    let all = || std::iter::once(said).chain(others);
    // One that is written and cannot be read spoils all of them.
    let each = |name: &str| -> Option<Vec<u32>> {
        all().filter(|one| !one[name].is_null()).map(|one| for_one(&one[name])).collect()
    };
    let most = |name: &str| each(name).map(|all| all.into_iter().max().unwrap_or(0));
    let writes = ["input_cache_write", "input_cache_write_1h"].map(most);
    let cache_write = writes.iter().flatten().max().copied();
    let for_each = most("request").is_none_or(|request| request > 0);
    let unknown = (Price::Unknown, None, for_each);
    let (Some(input), Some(output), Some(thought)) =
        (each("prompt"), each("completion"), most("internal_reasoning"))
    else {
        return unknown;
    };
    let whole = for_one(&said["prompt"]).is_some() && for_one(&said["completion"]).is_some();
    let ends = |all: &[u32]| Some((*all.iter().min()?, *all.iter().max()?));
    let (true, Some(input), Some(output)) = (whole && !for_each, ends(&input), ends(&output))
    else {
        return unknown;
    };
    // What it thinks is a part of the answer.
    let output = (output.0, output.1.max(thought));
    let picture = most("image").is_none_or(|picture| picture > input.1);
    if writes.contains(&None) {
        return unknown;
    }
    let price = match (input.1, output.1) {
        (0, 0) => Price::Free,
        _ => Price::Known {
            input: input.0,
            output: output.0,
            input_most: input.1,
            output_most: output.1,
        },
    };
    let cache_write = cache_write.filter(|write| *write > input.1);
    // Free is only what has nothing else to pay for.
    let price = match price {
        Price::Free if picture || cache_write.is_some() => Price::Unknown,
        price => price,
    };
    (price, cache_write, picture)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn known(input: u32, output: u32, input_most: u32, output_most: u32) -> Price {
        Price::Known { input, output, input_most, output_most }
    }

    #[test]
    fn a_price_is_known_whole_or_not_at_all() {
        let of = |said: Value| for_tokens(&said);
        let (low, high) = ("0.0000001", "0.0000005");
        for (said, expected) in [
            (json!({"prompt": low, "completion": high}), (known(100, 500, 100, 500), None, false)),
            (json!({"prompt": "0", "completion": "0"}), (Price::Free, None, false)),
            // A picture or the memory is paid, so it is not free.
            (
                json!({"prompt": "0", "completion": "0", "image": high}),
                (Price::Unknown, None, true),
            ),
            (
                json!({"prompt": "0", "completion": "0", "input_cache_write": high}),
                (Price::Unknown, Some(500), false),
            ),
            // It changes with the length and with the hour.
            (
                json!({"prompt": low, "completion": high, "overrides": [
                    {"min_prompt_tokens": 100000, "prompt": high, "completion": "0.0000025"},
                    {"utc_start": 1500, "utc_end": 100, "prompt": "0.00000005"},
                ]}),
                (known(50, 500, 500, 2_500), None, false),
            ),
            // Free by day is not free.
            (
                json!({"prompt": "0", "completion": "0", "overrides": [{"prompt": low}]}),
                (known(0, 0, 100, 0), None, false),
            ),
            (
                json!({"prompt": low, "completion": low, "internal_reasoning": high,
                    "input_cache_write": "0.000000125", "input_cache_write_1h": "0.0000002"}),
                (known(100, 100, 100, 500), Some(200), false),
            ),
            (
                json!({"prompt": low, "completion": low, "input_cache_write": "0", "image": high}),
                (known(100, 100, 100, 100), None, true),
            ),
            // For each request something more: the tokens alone would call it cheap.
            (
                json!({"prompt": "0", "completion": "0", "request": "0.04"}),
                (Price::Unknown, None, true),
            ),
            (json!({"prompt": low}), (Price::Unknown, None, false)),
            (json!({"prompt": low, "completion": "x"}), (Price::Unknown, None, false)),
            (json!({"prompt": low, "completion": 0}), (Price::Unknown, None, false)),
            (
                json!({"prompt": low, "completion": low, "overrides": [{"prompt": "1e99"}]}),
                (Price::Unknown, None, false),
            ),
            (
                json!({"prompt": low, "completion": low, "input_cache_write": "?"}),
                (Price::Unknown, None, false),
            ),
            (json!({}), (Price::Unknown, None, false)),
            (json!(null), (Price::Unknown, None, false)),
        ] {
            assert_eq!(of(said.clone()), expected, "{said}");
        }
    }

    #[test]
    fn what_chooses_by_itself_is_not_offered() {
        let one = |id: &str, price: &str| {
            let said = json!({"id": id, "pricing": {"prompt": price}});
            unpriced(&said) || PLATFORMS[0].chooses(name(&said))
        };
        assert!(one("openrouter/auto", "0"));
        assert!(one("somebody/router", "-1"));
        assert!(one("z-ai/glm-5.3:online", "0.1"));
        assert!(!one("z-ai/glm-5.3:free", "0"));
    }

    #[test]
    fn a_price_for_a_million_is_known_from_all_who_may_answer() {
        let of = |said: Value| for_millions(&said.as_array().unwrap().iter().collect::<Vec<_>>());
        assert_eq!(of(json!([{"input": 0.06, "output": 0.36}])), Price::always(60, 360));
        // As the numbers come out of a computer.
        let odd =
            json!([{"input_tokens": 0.12000000000000001, "output_tokens": 0.28099999999999997}]);
        assert_eq!(of(odd), Price::always(120, 281));
        let two = json!([{"input": 0.06, "output": 0.1}, {"input": 0.03, "output": 0.36}]);
        assert_eq!(of(two), known(30, 100, 60, 360));
        for bad in [
            json!([]),
            json!([{"input": 0.06}]),
            json!([{"input": 0, "output": 0}]),
            json!([{"input": -1, "output": 1}]),
            json!([{"input": 1, "output": 1e12}]),
            json!([{"input": "0.06", "output": "0.36"}]),
            json!([{"input": 0.06, "output": 0.36}, {}]),
        ] {
            assert_eq!(of(bad.clone()), Price::Unknown, "{bad}");
        }
    }

    #[test]
    fn each_row_is_whole() {
        for (i, one) in PLATFORMS.iter().enumerate() {
            assert!(PLATFORMS.iter().skip(i + 1).all(|other| other.id != one.id), "{}", one.id);
            assert!(one.id.bytes().all(|b| b.is_ascii_lowercase()), "{}", one.id);
            assert!(one.base.starts_with('/') && !one.base.ends_with('/'), "{}", one.id);
            assert!(matches!(one.server, Server::Web(_)), "{}", one.id);
            assert!(!one.hosts().is_empty() && !one.hosts().concat().contains('/'), "{}", one.id);
            for page in [one.keys_page, one.text_page] {
                assert!(page.starts_with("https://"), "{page}");
            }
        }
    }
}

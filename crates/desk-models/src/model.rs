//! A model as a page shows it, and the list of a place.

use crate::price::Price;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What an agent wants at least, in tokens: <https://docs.ollama.com/context-length>, read on 2027-01-01.
pub const ENOUGH: u32 = 64_000;
/// The rule of `OtherModel::check`.
const LONGEST_NAME: usize = 80;
const LONGEST_TITLE: usize = 100;
/// More than this is no list. OpenRouter had 489 on 2027-01-01.
const MOST_MODELS: usize = 5_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tools {
    Yes,
    No,
    Unknown,
}

/// Whether it can work as an agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fits {
    Yes,
    NoTools,
    /// The model itself takes too little.
    ShortContext,
    /// The model can, and Ollama on this computer gives it too little. That the user can repair.
    SetShort,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub name: String,
    /// How the service calls it, when that is another text. To be shown, and never to be sent.
    pub title: Option<String>,
    /// The longest conversation that the model can take, in tokens.
    pub context: Option<u32>,
    /// How long a one Ollama on this computer gives it, when that is known.
    pub context_here: Option<u32>,
    /// The longest answer, in tokens.
    pub answer: Option<u32>,
    pub tools: Tools,
    pub price: Price,
    /// What it costs to put a part of the request into the memory of the service, when that is more than the input.
    pub cache_write: Option<u32>,
    /// It costs something beside the tokens: for each request, or for a picture.
    pub other_charges: bool,
    /// OpenRouter names somebody who answers for it and stores nothing. `false` is only that this is not known: one
    /// who does not train on the text can still be there.
    pub stores_nothing: bool,
    pub fits: Fits,
}

impl Model {
    /// One of which only the name is known, as the user typed it: nothing is known of its price, its length and its tools.
    /// `None` when it cannot be a name.
    pub(crate) fn new(name: &str) -> Option<Self> {
        good_name(name).then(|| Self {
            name: name.into(),
            title: None,
            context: None,
            context_here: None,
            answer: None,
            tools: Tools::Unknown,
            price: Price::Unknown,
            cache_write: None,
            other_charges: false,
            stores_nothing: false,
            fits: Fits::Unknown,
        })
    }

    /// The last step, when all the rest is known. `here`: Ollama on this computer runs it.
    pub(crate) fn judged(mut self, here: bool) -> Self {
        // An answer is a part of the conversation.
        self.answer = self.answer.map(|answer| answer.min(self.context.unwrap_or(answer)));
        let short = |context: Option<u32>| context.is_some_and(|n| n < ENOUGH);
        self.fits = if self.tools == Tools::No {
            Fits::NoTools
        } else if short(self.context) {
            Fits::ShortContext
        } else if here && short(self.context_here) {
            Fits::SetShort
        } else if self.tools == Tools::Unknown
            || self.context.is_none()
            || here && self.context_here.is_none()
        {
            Fits::Unknown
        } else {
            Fits::Yes
        };
        self
    }
}

/// It goes into a request and into the settings of a start.
pub(crate) fn good_name(name: &str) -> bool {
    (1..=LONGEST_NAME).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || ".:_/-".contains(c))
}

/// One short line without signs that are not seen or that turn the text round.
pub(crate) fn title(said: &Value) -> Option<String> {
    let text = said.as_str()?;
    let plain = |c: char| !c.is_control() && (c.is_alphanumeric() || c.is_ascii() || c == '’');
    let text: String = text.chars().filter(|c| plain(*c)).take(LONGEST_TITLE).collect();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct List {
    /// When it came, in milliseconds.
    pub at: u64,
    /// By name.
    pub models: Vec<Model>,
    /// So many are there under a name that we do not take.
    pub left_out: usize,
    /// So many are there that are not offered: what chooses a model by itself, and what does not answer at once.
    pub not_offered: usize,
    /// So many stand in the list of Ollama on this computer and run in the cloud. They are not among `models`.
    pub away: usize,
    /// When the prices were read by a person, for a place that does not say them itself.
    pub prices_read_on: Option<String>,
    /// The version of Ollama on this computer.
    pub version: Option<String>,
}

impl List {
    /// Out of what came; each is `None` when its name is not taken.
    pub(crate) fn of(came: impl Iterator<Item = Option<Model>>) -> Self {
        let (mut models, mut left_out) = (Vec::new(), 0);
        for one in came {
            match one {
                Some(one) if models.len() < MOST_MODELS => models.push(one),
                _ => left_out += 1,
            }
        }
        models.sort_by(|a: &Model, b: &Model| a.name.cmp(&b.name));
        let all = models.len();
        models.dedup_by(|again, first| {
            let same = again.name == first.name;
            // Which of the two it will be is not known, so neither is its price.
            if same && again != first {
                (first.price, first.cache_write) = (Price::Unknown, None);
            }
            same
        });
        left_out += all - models.len();
        Self {
            at: now(),
            models,
            left_out,
            not_offered: 0,
            away: 0,
            prices_read_on: None,
            version: None,
        }
    }

    /// For one that was on the disk, where another program can have written.
    pub(crate) fn is_good(&self) -> bool {
        self.models.len() <= MOST_MODELS
            && self.models.iter().all(|model| {
                good_name(&model.name)
                    && model.title.as_ref().is_none_or(|text| {
                        title(&Value::from(text.as_str())).as_ref() == Some(text)
                    })
            })
    }
}

pub(crate) fn now() -> u64 {
    let since = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_can_work_as_an_agent() {
        let one = |tools, context, context_here, here| {
            let model = Model { tools, context, context_here, ..Model::new("a").unwrap() };
            model.judged(here).fits
        };
        let (long, short) = (Some(ENOUGH), Some(ENOUGH - 1));
        assert_eq!(one(Tools::Yes, long, None, false), Fits::Yes);
        assert_eq!(one(Tools::No, long, None, false), Fits::NoTools);
        assert_eq!(one(Tools::Unknown, long, None, false), Fits::Unknown);
        assert_eq!(one(Tools::Yes, None, None, false), Fits::Unknown);
        assert_eq!(one(Tools::Unknown, short, None, false), Fits::ShortContext);
        // On this computer: what Ollama gives counts, and while it is not known, nothing is promised.
        assert_eq!(one(Tools::Yes, long, None, true), Fits::Unknown);
        assert_eq!(one(Tools::Yes, long, short, true), Fits::SetShort);
        assert_eq!(one(Tools::Yes, long, long, true), Fits::Yes);
        assert_eq!(one(Tools::Yes, short, short, true), Fits::ShortContext);
        assert_eq!(one(Tools::No, long, short, true), Fits::NoTools);
    }

    #[test]
    fn a_name_is_plain_and_a_title_cannot_deceive() {
        let long = "a".repeat(81);
        for bad in ["", "-a", "~z-ai/glm", "a b", "a\"b", "модел", "a[1m]", "a\n", &long] {
            assert!(Model::new(bad).is_none(), "{bad:?}");
        }
        assert!(Model::new("nvidia/nemotron-3-ultra-550b-a55b:free").is_some());
        let of = |text: &str| title(&Value::from(text));
        assert_eq!(of("Z.AI:  GLM\n5.3"), Some("Z.AI: GLM5.3".into()));
        assert_eq!(of("a\u{202e}b\u{200b}c\u{1b}[31m"), Some("abc[31m".into()));
        assert_eq!(of(" \u{200f} "), None);
        assert_eq!(of(&"я".repeat(300)).unwrap().chars().count(), 100);
        assert_eq!(title(&Value::from(5)), None);
    }

    #[test]
    fn a_list_is_by_name_and_counts_what_it_leaves() {
        let list = List::of(["b", "a", "b", "~c"].map(Model::new).into_iter());
        let names: Vec<_> = list.models.iter().map(|m| m.name.as_str()).collect();
        assert_eq!((names, list.left_out), (vec!["a", "b"], 2));
        assert!(list.is_good());

        let one = |price| Some(Model { price, ..Model::new("a").unwrap() });
        let list = List::of([one(Price::Free), one(Price::Free)].into_iter());
        assert_eq!(list.models[0].price, Price::Free);
        let list = List::of([one(Price::Free), one(Price::Unknown)].into_iter());
        assert_eq!((list.models.len(), list.models[0].price), (1, Price::Unknown));
    }
}

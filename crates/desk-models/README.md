# desk-models: which models a place has, what they cost and whether a key is good

The places: Ollama in the cloud, Ollama on this computer, the platforms that are ready (one row for each in `src/platform.rs`) and any other whose address the user typed.

```rust
let servers = Servers::of(trial, std::env::var_os(Servers::PORTS).as_deref());
let place = Place::ready("openrouter").unwrap();
let list = servers.list(&place, key, &|| stopped())?;      // names, context, tools, price, whether it fits
let checked = servers.check(&place, key, &|| stopped())?;  // costs nothing
let goal = servers.goal(&place);                           // where the relay sends the messages
```

- **What is asked, and with what:**

  | Place | The list | The key is checked by | Money |
  |---|---|---|---|
  | `ollama-cloud` | `/api/tags`, `/v1/models`, no key | `/api/balance` | the same |
  | `ollama-here` | `/api/version`, `/api/tags`, `/api/ps`, `/api/show`, no key | takes none | free |
  | `openrouter` | `/api/v1/models`, `/api/v1/endpoints/zdr`, no key | `/api/v1/key` | the same: of the key, not of the account |
  | `huggingface` | `/v1/models`, no key | `/api/whoami-v2` at huggingface.co | not told |
  | `together` | `/v1/models`, with the key | the list | not told |
  | `fireworks` | `/inference/v1/models`, with the key | the list | not told |
  | `deepinfra` | `/v1/openai/models`, no key | the list, which refuses a wrong key | not told |
  | `other-<n>` | `/models` under the address, with the key | the list, when it is refused without a key; else `sure` is `false` | not told |

- **Another platform is a row** and a line in `desk-web/tests/doors.rs`. New code is needed only when it says its prices in a way that is not in `Prices`.
- **The price** is in thousandths of a dollar for a million tokens, rounded up, with the most beside it when it changes by hour or by company. It is free only when the place itself says 0 and sells nothing at 0 for another reason. Ollama and Fireworks say their prices on a page alone: those stand in the source with their day, `PRICES_READ_ON`, and a new model has none.
- **A name is taken by one rule,** `good_name`, as `OtherModel::check` has it. What falls out is counted in `left_out`. What cannot talk, or chooses another model by itself, is counted in `not_offered`. `Place::model` is for a name that is typed by hand: nothing is known of it, and at OpenRouter one that chooses by itself is not taken.
- **Ollama on this computer is not started and nothing is loaded.** A name that leads to the cloud is not in its list, it is counted in `away`; `runs_here` asks again before a start.
- **A typed address is never that of a ready place:** `Typed::of` names the place instead. There it has rules that an address alone has not.
- **`sure` means that the place knows the key,** not that the key may ask models or that there is money. At Hugging Face a key without the right for models passes it too.
- **A good key is not refused for what comes with it.** When the balance or the list has another form than its page says, or that page is gone, the key is taken and `unread` tells it.
- **`stores_nothing`** is of one company among those that may answer. It holds only when the message asks for it.
- **A key goes only to its own place.** One that plainly is of another service is not sent. None goes by `http`, and none to this computer. It is in no `Trouble`.
- **An answer is data.** At most 8 MB and 30 seconds, no redirect, no word of an error given on, no sign that turns the text in a title.
- **In a trial only the ports of `PROJECT_DESK_MODEL_PORTS` are reached** (`ollama-cloud=51001,openrouter=51002`); a place that is not there cannot be reached. Outside a trial the variable is not read.

`Kept` keeps a list on the disk, whole or not at all.

**Seen for real, without a key, on 2027-01-01** (`cargo run --example lists`): the lists of OpenRouter, Hugging Face, DeepInfra and Ollama. **Not seen for real:** any answer that needs a key. The form of Together's list is from its own library, that of Fireworks from memory; the prices of Fireworks are found only if its names are as on its page.

Test: `cargo test` in this folder, against made-up services on this computer.

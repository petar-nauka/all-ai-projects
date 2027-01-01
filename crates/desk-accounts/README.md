# desk-accounts: the check of the account before work

Before a session works, this library decides whether the account behind it is still the one that the user confirmed. Its caller asks the client and hands over the text of the answer; the library answers go on, ask the user, or hold, and why. It starts no program, opens no file, reads no token or key, and never proposes another account. There is no window here, and nothing depends on `project-desk/app/`.

## Build and test

In PowerShell, in this folder. Rust 1.101 or newer and the C++ build tools are needed.

```powershell
cargo test
```

The tests start no program. `cargo` writes into `target/`, which can be deleted at any time.

## Use

```rust
// The text that the client printed. Claude Code: `claude auth status --json`, read also
// when it ends with code 1, which means logged out. Codex: the answer to `account/read`,
// as it came: `desk-codex` keeps only a part of it.
let now = read_claude(&text);

// A record that cannot be read is no record: the account was never confirmed.
let confirmed = profile.checked_identity.as_deref().and_then(|t| Confirmed::from_text(t).ok());

let answer = check(&Question {
    client: Client::ClaudeCode,
    confirmed: confirmed.as_ref(),
    now: &now,
    variables: &names,              // the names only, never the values
    session: Session::New,          // or Session::Open(first account of the session)
});
match answer.verdict() {
    Verdict::GoOn => {}
    Verdict::Ask => {}              // The user looks at the official screen of the client
    Verdict::Hold => {}             // the session does not work
}

// Only after the user said that the official screen shows the right account:
if let Some(record) = Confirmed::new(&now, milliseconds) {
    profile.checked_identity = Some(record.to_text());
}
```

## How it decides

| Compared | Rule |
|---|---|
| Way of login | Must be the same. A Console login of Claude Code also calls itself `claude.ai`; it is told apart by its key |
| Person | The email, in any case of the letters, or the identifier of the person: one that both answers have, and none that differs |
| Organisation | Its identifier. The name decides only if there was no identifier when the user confirmed |
| Plan | A changed plan is the same account, and is told. A plan that is no longer shown is a reason to ask |
| Key, token, cloud, gateway | The client names nobody behind them, so they are never "the same": the user is asked each time |

What differs is a hold. What is missing is a question to the user. The name of the account in Project Desk ("Служебен") is not even given to the library.

## The answers, and words for the window

The words are a proposal. `code()` gives the name on the left. `{…}` is filled by the window from `Login::shown()`, `Answer::payers` and the name of the account.

| Code | Verdict | What the user sees | What he is asked to do |
|---|---|---|---|
| `same` | go on | Нищо. В подробностите: „Акаунтът е проверен: {имейл}, {час}“ | Нищо |
| `same-new-plan` | go on | „Акаунтът е същият, но абонаментът вече е {план}.“ | Нищо, само да знае |
| `never-confirmed` | ask | „Този акаунт още не е потвърден. {Клиент} показва: {имейл}, {организация}, {план}.“ | „Отвори официалния екран на {клиент} и виж дали това е акаунтът за „{име}“.“ Бутони „Да, това е“ и „Не е“ |
| `not-enough` | ask | „{Клиент} не показва достатъчно, за да съм сигурен кой акаунт работи.“ | „Провери на официалния екран на {клиент} и потвърди за тази сесия.“ Бутони „Да, това е“ и „Не е“ |
| `other` | hold | „Спряно: влязъл е друг акаунт. Потвърден: {имейл, организация}. Сега: {имейл, организация}.“ | „Влез с потвърдения акаунт в {клиент}. Ако смяната е нарочна, потвърди новия.“ |
| `new-session` | hold | „Тази сесия започна с друг акаунт и остава с него.“ | „Влез отново с първия акаунт или отвори нова сесия за другия.“ |
| `logged-out` | hold | „Спряно: в {клиент} никой не е влязъл.“ | „Влез през {клиент}. После ще проверя пак.“ |
| `refused` | hold | „Спряно: {клиент} отказа влизането. Може да е изтекло.“ | „Влез отново през {клиент}. После ще проверя пак.“ |
| `payer` | hold | „Спряно: заради {променлива} може да плаща друг акаунт или ключ.“ | „Махни {променлива} и пусни сесията отново.“ |

When `finding` is `Other([Client])`, the caller gave the answer of the wrong client: that is a mistake in the program, not of the user.

## What the window half must know

**When to ask**

1. Before the first turn of a session, new or continued.
2. After a login or a logout that the window opened.
3. After a restart of Project Desk, for each session that goes on.
4. After a change that the client reports: `account/updated` of Codex, and a turn that failed because of the login. For that failure give `Now::Refused`: no answer of the two checked versions says that a login has expired.

**What to keep**

- `checked_identity`: `Confirmed::to_text()`, one line, only after the user's "Да, това е". It holds his email, so it goes neither to a log nor to git.
- `last_check`: the time of the last check, whatever it answered.
- With each session: the `Confirmed` with which it began. It is `Session::Open(Some(…))` afterwards.

**What to do with each answer**

- Go on: start the turn.
- Ask: show the official screen of the client, `/status` in Claude Code, and wait. "Да, това е" makes a new `Confirmed`. After `not-enough` it is good for this session only: the next check asks again.
- Hold: send nothing. Do not log in, do not switch and do not propose another account.
- `payers` is filled beside any finding: name every variable in it.

**What it cannot see**

- `CLAUDE_CONFIG_DIR`, `ANTHROPIC_CONFIG_DIR` and `CODEX_HOME` choose the account by its folder. They are expected (`EXPECTED`), and the library sees no values. The process that is asked must get the same variables as the session. Claude Code also prints the folder it used, `configDirectory`; the window can compare it with the folder of the account.
- A provider set in the settings of Codex may read its key from a variable of any name. That is not in the list; the answer of Codex shows it as another way of login.

**What goes where**

- `Login::shown()` is for the screen, whole. It has no `Debug`.
- `{:?}` of every other type, and `code()`, are for a log: no email, no organisation, no name of a person.

## Files

| File | Holds |
|---|---|
| `src/read.rs` | The two readers, and why an answer could not be used |
| `src/login.rs` | What a login shows, and the record of what was confirmed |
| `src/check.rs` | The decision |
| `src/variables.rs` | The one list of variables that change who pays, each with its page and date |
| `tests/` | Examples with made-up names; none came from a real login |

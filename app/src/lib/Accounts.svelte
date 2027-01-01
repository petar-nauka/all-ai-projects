<!-- The accounts: who is confirmed for each, its name, and which are offered. One that is off the
     list stays on the disk with its login and its conversations. -->
<script lang="ts">
  import { onMount } from "svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { around, pieces } from "../../../words/both.ts";
  import { L } from "./accountWords";
  import {
    accounts,
    addAccount,
    day,
    forgetAccount,
    parts,
    putBackAccount,
    renameAccount,
    takeOffAccount,
    useWindowsLogin,
    when,
    type Account,
    type Listed,
  } from "./accounts";
  import { clients, type InWindows, openAddress, type Profile, windowsLoginNames } from "./desk";
  import { addOtherAccount, changeOtherAccount, chosenNoKey, hasNoKey, keyNames, priceOf, type KeyName } from "./otherModels";
  import { P } from "./pageWords";
  import { type Kind, paidIn } from "./programs";
  import { W } from "./words";
  import { room } from "./room.svelte";
  import { T as OfWindows } from "./windowsLoginWords";
  import WindowsLogin from "./WindowsLogin.svelte";

  let { back }: { back: () => void } = $props();

  let kept = $state.raw<Account[]>([]);
  /** The one place in which something is asked or typed now; without an account it is the new one. */
  type Doing = "forget" | "rename" | "take-off" | "other-model";
  let doing = $state<{ what: Doing; id: string } | { what: "add" } | null>(null);
  let client = $state<Kind>("claude-code");
  /** Of a model that is paid with a key. Each program has one service now. */
  let service = $state("");
  let model = $state("");
  let key = $state<number | null>(null);
  /** The names of the keys in „Тайни“; null while they are not known. */
  let keys = $state.raw<KeyName[] | null>(null);
  const offered = $derived(room.services.find((s) => s.id === service));
  let name = $state("");
  let everywhere = $state(true);
  /** What came of it, beside the account; without one it is about the new account. */
  let said = $state<{ profile: string | null; good: boolean; text: string } | null>(null);
  let working = $state(false);
  /** What is set in Windows for a login to Claude Code. */
  let inWindows = $state.raw<InWindows>({ names: [], isLogin: false });
  let problem = $state("");

  const of = (profile: string) => kept.find((a) => a.profile === profile);
  const does = (what: string, id: string) => doing?.what === what && "id" in doing && doing.id === id;
  const off = $derived(room.profiles.filter((p) => p.offSince !== null));
  const folderOf = (p: Profile) => `${room.profilesFolder}\\${p.settingsFolder}`;

  /** The session that is being started, when he comes from its page for a new account. */
  const asker = $derived(room.asksFor);

  onMount(async () => {
    if (asker) openNew();
    void readKeys();
    void windowsLoginNames().then((all) => (inWindows = all), () => {});
    kept = await accounts().catch((e) => ((problem = String(e)), []));
  });

  const readKeys = () => keyNames().then((all) => (keys = all), () => (keys = null));
  const keyName = (number: number) => keys?.find((one) => one.number === number)?.name;

  const serviceIn = (kind: Kind) => room.services.find((s) => s.client === paidIn(kind));
  /** With its key and its model, in place of a login. */
  const paid = $derived(paidIn(client) !== null);

  function choose(kind: Kind) {
    const before = offered?.name;
    if (paidIn(kind)) {
      const first = serviceIn(kind);
      [service, model, key] = [first?.id ?? "", first?.models[0]?.name ?? "", null];
      if (!name) name = first?.name ?? "";
    } else if (name === before) name = "";
  }

  function open(what: Doing, p: Profile) {
    if (p.other) [service, model, key] = [p.other.service, p.other.model, p.other.key];
    doing = { what, id: p.id };
    name = p.name;
    said = null;
  }

  function openNew() {
    doing = { what: "add" };
    [client, name, everywhere] = [room.profiles.find((p) => p.id === asker?.session.profile)?.client ?? "claude-code", "", true];
    if (paidIn(client)) choose(client);
    said = null;
  }

  function close() {
    if (asker && doing?.what === "add") return room.fromNewAccount(false);
    doing = null;
    if (!said?.good) said = null;
  }

  async function forget({ id }: Profile) {
    doing = null;
    try {
      kept = await forgetAccount(id);
      said = { profile: id, good: true, text: L.page.forgotten };
    } catch (e) {
      said = { profile: id, good: false, text: String(e) };
    }
  }

  /** A change of the list. What is typed stays when it is refused. */
  async function change(profile: string | null, work: () => Promise<Listed>, text: string, then?: (id: string) => Promise<void>) {
    if (working) return;
    working = true;
    const mine = doing;
    try {
      const id = await room.changeAccounts(work);
      if (then) return await then(id);
      // What he has opened meanwhile stays, with what he types in it.
      if (doing && doing !== mine) return;
      doing = null;
      said = { profile: id, good: true, text };
      // It comes in sight, also when it has gone from one list to the other.
      room.account = id;
    } catch (e) {
      said = { profile, good: false, text: String(e) };
    } finally {
      working = false;
    }
  }

  function add(e: SubmitEvent) {
    e.preventDefault();
    const kind = client;
    // One that is paid with a key is never for all projects: he ticks it in each.
    const [to, all] = [asker, everywhere && !paid];
    const work = () => (kind === "other-model" || kind === "opencode" ? addOtherAccount(service, name, model.trim(), key ?? 0) : addAccount(kind, name, all));
    if (to) return void change(null, work, "", (id) => take(to, id, all));
    const text = all
      ? L.page.addedAll
      : L.page.added;
    void change(null, work, text);
  }

  /** The account is there. If the session cannot have it, that is said beside it. */
  async function take(to: NonNullable<typeof asker>, id: string, all: boolean) {
    const problem = await room.takeNewAccount(to, id, all).then(() => "", String);
    if (!problem) return room.fromNewAccount(true);
    doing = null;
    said = { profile: id, good: false, text: L.page.notTaken(to.session.name, problem) };
    room.account = id;
  }

  function again(e: SubmitEvent, { id }: Profile) {
    e.preventDefault();
    void change(id, () => changeOtherAccount(id, model.trim(), key ?? 0), L.page.modelKept);
  }

  function rename(e: SubmitEvent, { id }: Profile) {
    e.preventDefault();
    void change(id, () => renameAccount(id, name), L.page.renamed);
  }

  const focus = (button: HTMLElement) => button.focus();
  const typed = (field: HTMLInputElement) => {
    field.focus();
    field.select();
  };
  /** The account that the user came for. */
  const inSight = (id: string) => (one: HTMLElement) => {
    if (room.account !== id) return;
    one.scrollIntoView({ block: "nearest" });
    one.focus();
  };
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && doing && close()} />

{#snippet result(profile: string | null)}
  {#if said && said.profile === profile}<p class={said.good ? "good" : "bad"} role="status">{said.text}</p>{/if}
{/snippet}

{#snippet withKey()}
  <label class="name">
    {L.page.key}
    <select name="key" required bind:value={key}>
      <option value={null} disabled>{keys === null ? L.page.shut : keys.length ? L.page.choose : L.page.empty}</option>
      {#each keys ?? [] as one (one.number)}<option value={one.number}>{one.name}</option>{/each}
    </select>
  </label>
  <label class="name">
    {L.page.model}
    <input name="model" list="models" maxlength="80" required spellcheck="false" autocomplete="off" bind:value={model} />
    <datalist id="models">{#each offered?.models ?? [] as one (one.name)}<option value={one.name}>{priceOf(offered, one.name)}</option>{/each}</datalist>
  </label>
  <p class="soft wide" data-what="price">
    {#each pieces(2, (service, secrets) => L.page.price(offered?.name ?? "", priceOf(offered, model.trim()), service, secrets)) as piece, at (at)}
      {#if piece === 0}<button type="button" data-control="quiet" data-do="keys-page" title={offered?.keysPage} onclick={() => offered && openAddress(offered.keysPage)}>{offered?.name} ↗</button>
      {:else if piece === 1}<button type="button" data-control="quiet" data-do="to-secrets" onclick={() => room.toSecrets()}>{P.secrets}</button>
      {:else}{piece}{/if}
    {/each}
  </p>
{/snippet}

<div class="page" data-what="accounts">
  <header>
    <button data-control="quiet" data-do="back" onclick={asker ? () => room.fromNewAccount(false) : back}>← {asker ? asker.session.name : P.overview}</button>
    <div class="title">
      <h1>{P.accounts}</h1>
      {#if doing?.what !== "add"}<button data-control="main" data-do="add-account" onclick={openNew}>{L.page.add}</button>{/if}
    </div>
    <p class="soft">
      {L.page.about}
    </p>
  </header>
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  {#if doing?.what === "add"}
    <section aria-labelledby="new-account" data-what="new-account">
      <h2 id="new-account">{L.page.new}</h2>
      <form onsubmit={add}>
        <fieldset>
          <legend>{L.page.program}</legend>
          {#each Object.entries(clients) as [value, title] (value)}
            {#if value !== "opencode" || serviceIn(value)}
              <label class="tick"><input type="radio" name="client" {value} bind:group={client} onchange={() => choose(value as Kind)} /> {value === "opencode" ? L.page.withKey(title) : title}</label>
            {/if}
          {/each}
          {#if serviceIn("other-model")}
            <label class="tick"><input type="radio" name="client" value="other-model" bind:group={client} onchange={() => choose("other-model")} /> {L.page.withKey(W.otherModel)}</label>
          {/if}
        </fieldset>
        <label class="name">{L.page.name} <input name="account-name" maxlength="40" required bind:value={name} {@attach typed} /></label>
        {#if paid}
          {@render withKey()}
          <p class="soft wide" data-what="where">
            {asker ? L.page.only(asker.project.name) : L.page.nowhere}
          </p>
        {:else}
        <label class="tick"><input type="checkbox" name="everywhere" bind:checked={everywhere} /> {L.page.everywhere}</label>
        {#if asker && !everywhere}<p class="soft" data-what="only-here">{L.page.only(asker.project.name)}</p>{/if}
        {/if}
        <div class="actions">
          <button type="submit" data-control="main" data-do="add-yes" disabled={working || (paid && key === null)}>{L.page.addNow}</button>
          <button type="button" data-control="quiet" data-do="add-no" onclick={close}>{P.cancel}</button>
        </div>
      </form>
      <p class="soft">
        {client === "opencode" ? L.page.openSays(offered?.name ?? "") : paid ? L.page.modelSays(offered?.name ?? "") : L.page.nameSays}
      </p>
      {@render result(null)}
    </section>
  {/if}
  {#each room.listed as p (p.id)}
    {const account = $derived(of(p.id))}
    <section data-account-of={p.id} aria-label={p.label} tabindex="-1" class={{ chosen: room.account === p.id }} {@attach inSight(p.id)}>
      <h2><Sign name={p.client} size={16} /> {p.label}</h2>
      <dl>
        {#if p.other}
          {const from = $derived(room.services.find((s) => s.id === p.other?.service))}
          <dt>{L.page.worksIn}</dt>
          <dd>{clients[p.client]}</dd>
          <dt>{L.page.model}</dt>
          <dd data-what="model" title={p.other.model}>{p.other.model}, {priceOf(from, p.other.model)}</dd>
          <dt>{L.page.key}</dt>
          <dd data-what="key">{keys === null ? L.page.shut : (keyName(p.other.key) ?? (hasNoKey(p.other) ? chosenNoKey() : L.page.keyGone))}</dd>
          <dt>{L.page.payment}</dt>
          <dd>{L.page.credit(from?.name ?? "")}</dd>
        {:else if account?.confirmed}
          {#each parts(account.confirmed, p.fromWindows ? OfWindows.paysHow : undefined) as [name, value] (name)}
            <dt>{name}</dt>
            <dd title={value}>{value}</dd>
          {/each}
          <dt>{L.page.confirmed}</dt>
          <dd>{account.confirmedAt ? when(account.confirmedAt) : L.page.noTime}</dd>
        {:else}
          <dt>{L.page.confirmedOne}</dt>
          <dd>{L.page.noneYet}</dd>
        {/if}
        <dt>{L.page.lastCheck}</dt>
        <dd data-what="last-check">{account?.lastCheck ? when(account.lastCheck) : L.page.noneYet}</dd>
      </dl>
      {#if !account?.confirmed && !p.other && !p.fromWindows}
        <p class="soft how">{L.page.logIn}</p>
      {/if}
      {#if p.client === "claude-code" && !p.other}
        <WindowsLogin on={p.fromWindows} {...inWindows} busy={working} change={(yes) => change(p.id, () => useWindowsLogin(p.id, yes), OfWindows.saved)} />
      {/if}
      {#if does("forget", p.id)}
        <div class="ask" role="alertdialog" aria-label={L.page.questionOf(p.label)}>
          <p>
            {L.page.forgetAsks(p.label, clients[p.client])}
          </p>
          <button data-control="main" data-tone="danger" data-do="forget-yes" onclick={() => forget(p)}>{L.page.forgetNow}</button>
          <button data-control="quiet" data-do="forget-no" onclick={close} {@attach focus}>{P.cancel}</button>
        </div>
      {:else if does("take-off", p.id)}
        <div class="ask" role="alertdialog" aria-label={L.page.questionOf(p.label)}>
          <p>
            {const { before, after } = $derived(around((folder) => L.page.offAsks(p.label, clients[p.client], folder)))}
            {before}<span class="folder">{folderOf(p)}</span>{after}
          </p>
          <button
            data-control="main"
            data-tone="danger"
            data-do="take-off-yes"
            disabled={working}
            onclick={() => change(p.id, () => takeOffAccount(p.id), L.page.off)}
          >{L.page.takeOff}</button>
          <button data-control="quiet" data-do="take-off-no" onclick={close} {@attach focus}>{P.cancel}</button>
        </div>
      {:else if does("other-model", p.id)}
        <form onsubmit={(e) => again(e, p)}>
          {@render withKey()}
          <div class="actions">
            <button type="submit" data-control="main" data-do="other-model-yes" disabled={working || !keyName(key ?? 0)}>{P.save}</button>
            <button type="button" data-control="quiet" data-do="other-model-no" onclick={close}>{P.cancel}</button>
          </div>
        </form>
      {:else if does("rename", p.id)}
        <form onsubmit={(e) => rename(e, p)}>
          <label class="name">{L.page.newName} <input name="account-name" maxlength="40" required bind:value={name} {@attach typed} /></label>
          <div class="actions">
            <button type="submit" data-control="main" data-do="rename-yes" disabled={working}>{P.save}</button>
            <button type="button" data-control="quiet" data-do="rename-no" onclick={close}>{P.cancel}</button>
          </div>
        </form>
      {:else}
        <div class="actions">
          <button data-control="quiet" data-do="rename-account" aria-label={L.page.renameOf(p.label)} onclick={() => open("rename", p)}>{L.page.rename}</button>
          <button data-control="quiet" data-do="take-off" aria-label={L.page.takeOffOf(p.label)} onclick={() => open("take-off", p)}>{L.page.takeOff}</button>
          {#if p.other}
            <button data-control="quiet" data-do="other-model" aria-label={L.page.changeModelOf(p.label)} onclick={() => open("other-model", p)}>{L.page.changeModel}</button>
          {:else if account?.confirmed}
            <button data-control="quiet" data-do="forget-account" onclick={() => open("forget", p)}>{L.page.forget}</button>
          {/if}
        </div>
      {/if}
      {@render result(p.id)}
    </section>
  {:else}
    <p data-what="no-accounts">{L.page.none}</p>
  {/each}
  {#if off.length}
    <h2 class="off">{L.page.offOnes}</h2>
    {#each off as p (p.id)}
      <section data-off={p.id} aria-label={L.page.offOf(p.label)} tabindex="-1" class={{ chosen: room.account === p.id }} {@attach inSight(p.id)}>
        <h2><Sign name={p.client} size={16} /> {p.label}</h2>
        <dl>
          <dt>{L.page.offSince}</dt>
          <dd>{day(p.offSince ?? 0)}</dd>
          <dt>{L.page.itsFolder}</dt>
          <dd class="folder" data-what="folder">{folderOf(p)}</dd>
        </dl>
        <div class="actions">
          <button
            data-control="quiet"
            data-do="put-back"
            aria-label={L.page.putBackOf(p.label)}
            disabled={working}
            onclick={() => change(p.id, () => putBackAccount(p.id), L.page.isBack)}
          >{L.page.putBack}</button>
        </div>
        {@render result(p.id)}
      </section>
    {/each}
  {/if}
</div>

<style>
  .page {
    max-width: 820px;
    margin: 0 auto;
    padding: 24px;
    display: grid;
    /* A long name gives way at its end and makes nothing wider. */
    grid-template-columns: minmax(0, 1fr);
    gap: 14px;
  }
  h1 {
    margin: 0;
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    margin: 0 0 8px;
    font-size: 16px;
    font-weight: 600;
  }
  h2.off {
    margin: 14px 0 0;
  }
  p {
    margin: 0;
  }
  .title {
    margin: 14px 0 4px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px var(--control-space);
  }
  section {
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  section.chosen {
    border-color: var(--accent);
  }
  section:focus {
    outline: none;
  }
  dl {
    margin: 0 0 10px;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 3px 18px;
  }
  dt,
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  /* No name is broken in two. */
  dd {
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* A place on the disk is read to its end. */
  .folder {
    white-space: normal;
    overflow-wrap: anywhere;
  }
  .wide {
    flex-basis: 100%;
  }
  .how {
    margin: 0 0 10px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
  }
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 12px 18px;
  }
  form .actions {
    flex-basis: 100%;
  }
  fieldset {
    flex-basis: 100%;
    margin: 0;
    padding: 0;
    border: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 4px 18px;
  }
  legend {
    padding: 0 0 4px;
  }
  legend,
  .name {
    font-size: 13px;
    color: var(--soft);
  }
  .name {
    flex: 0 1 340px;
    display: grid;
    gap: 4px;
  }
  .tick {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .name :is(input, select) {
    padding: 6px 12px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font-size: 15px;
  }
  .ask {
    display: flex;
    flex-wrap: wrap;
    gap: 8px var(--control-space);
    padding: 10px 12px;
    border-radius: var(--f-note-corner);
    background: var(--page);
    box-shadow: inset 4px 0 var(--bad);
  }
  .ask p {
    flex-basis: 100%;
  }
  section > p:not(.how) {
    margin-top: 8px;
  }
  .good {
    color: var(--good);
  }
  .bad {
    color: var(--bad);
  }
</style>

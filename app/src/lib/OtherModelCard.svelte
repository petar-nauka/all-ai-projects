<!-- What the user reads before a session with a model of another maker, and which model it is. The
  button that starts it is in the view of the session. -->
<script lang="ts">
  import type { OtherModel } from "./desk";
  import { card, chooseOtherModel, priceOf, type Service, W } from "./otherModels";

  interface Props {
    session: number;
    service: Service;
    other: OtherModel;
    /** Nothing was started here yet: the model can still be chosen, and the card is whole. */
    fresh: boolean;
    disabled: boolean;
    chosen: (model: string) => void;
  }
  let { session, service, other, fresh, disabled, chosen }: Props = $props();

  let problem = $state("");
  /** The one that the account begins with can be one that is written by its name. */
  const names = $derived([...new Set([...service.models.map((one) => one.name), other.model])]);

  async function choose(e: Event & { currentTarget: HTMLSelectElement }) {
    const field = e.currentTarget;
    const model = field.value;
    problem = "";
    try {
      await chooseOtherModel(session, model);
      chosen(model);
    } catch (why) {
      problem = String(why);
      field.value = other.model;
    }
  }
</script>

{#if fresh}
  <label class="model">
    {W.card.model}
    <select name="model" {disabled} value={other.model} onchange={choose}>
      {#each names as name (name)}<option value={name}>{name} · {priceOf(service, name)}</option>{/each}
    </select>
    <span class="soft">{W.card.perMillion}</span>
  </label>
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
{/if}
<details class="card" data-what="other-model-card" open={fresh}>
  <summary>{fresh ? W.card.before : W.card.later(service.name, other.model)}</summary>
  <dl>
    {#each card(service, other.model) as [name, text] (name)}
      <dt>{name}</dt>
      <dd>{text}</dd>
    {/each}
  </dl>
</details>

<style>
  .model {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
  }
  select {
    max-width: 100%;
    padding: 5px 10px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
  }
  .card {
    padding: 10px 14px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  summary {
    font-weight: 600;
    cursor: pointer;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(7em, auto) minmax(0, 1fr);
    gap: 6px 16px;
    margin: 8px 0 0;
    font-size: 13px;
  }
  dt,
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
  }
  .bad {
    color: var(--bad);
  }
  @container session (max-width: 560px) {
    dl {
      grid-template-columns: minmax(0, 1fr);
      gap: 2px;
    }
    dd {
      margin-bottom: 6px;
    }
  }
</style>

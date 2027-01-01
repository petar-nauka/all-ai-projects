<!-- The second press for „всичко е позволено“, wherever it is asked for: in the menu, and once more after Codex did
  not take it. -->
<script lang="ts">
  import { W } from "./words";

  type Given = { off?: boolean; yes: () => void; no: () => void };
  let { off = false, yes, no }: Given = $props();
</script>

<h3>{W.all.title}</h3>
<p>{W.all.about}</p>
<p class="soft">{W.all.until}</p>
<div class="buttons">
  <button data-control="main" data-tone="danger" data-do="all-yes" disabled={off} onclick={yes}>{W.all.yes}</button>
  <button data-control="quiet" data-do="all-no" data-first onclick={no}>{W.all.no}</button>
</div>

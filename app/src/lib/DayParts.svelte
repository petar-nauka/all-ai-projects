<!-- The three parts of the page „Денят“: the start of the chosen sessions, what was done, and whether each session has written down where it is. -->
<script lang="ts">
  import { W as D } from "../../../panels/day/src/words.ts";
  import { E } from "./ending/words";
  import { B } from "./start-day/words";
  import PageParts from "./PageParts.svelte";
</script>

<PageParts label={D.page} parts={[{ page: "start-day", words: B.page, id: "start-day" }, { page: "day", words: D.did }, { page: "ending", words: E.page, id: "ending" }]} />

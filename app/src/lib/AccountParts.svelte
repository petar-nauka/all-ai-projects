<!-- The three parts of the page „Акаунти и лимити“. -->
<script lang="ts">
  import { A } from "./all-limits-words";
  import { C } from "./costs/words";
  import PageParts from "./PageParts.svelte";
  import { P } from "./pageWords";
  import { N } from "./menuWords";
</script>

<PageParts label={N.accounts} parts={[{ page: "accounts", words: P.accounts }, { page: "limits", words: A.title, id: "all-limits" }, { page: "costs", words: C.title, id: "costs" }]} />

<!-- In place of the frame that every conversation has, for `pages.mjs`: only what this panel puts in it.
  In place of the search in what was said too. -->
<script>
  let { head, cover, own, last, over, notices, menus, choices, rules, warns, below, talk, deaf, gets, actions, nameOf, when } = $props();
  const menu = (is) => ({ is, most: 600, open() {}, close() {}, pick() {} });
</script>

{#if actions}
  {#each ["c-1", "c-2"] as id (id)}{nameOf(id)} {when(0)} {@render actions({ id, at: 0 }, "First words")}{/each}
{:else}
  {@render head?.()}
  {@render cover?.(400)}
  {#each talk.entries as entry, at (at)}{@render own(entry, () => {})}{/each}
  {@render last()}
  {@render over()}
  {@render notices(() => {})}
  {#each ["model", "effort", "who", "all", "more", "skills", "review", "compact"] as is (is)}<section>{@render menus(menu(is))}</section>{/each}
  {@render choices(menu(null))}
  {@render rules(menu(null))}
  {@render warns()}
  {@render below(menu(null))}
  {#if deaf}<p>{deaf.line} {deaf.add}</p>{/if}
  <p>{gets(1)} {gets(2)}</p>
{/if}

<!-- On a tab: in this session everything is allowed and its program asks nobody. In words, and seen also when
  another project is in front. -->
<script lang="ts">
  import { Q } from "./sessionWords";
</script>

<span data-is="all-allowed" title={Q.allAllowed}>{Q.asksNobody}</span>

<style>
  span {
    flex: none;
    color: var(--bad);
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
  }
</style>

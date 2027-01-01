import { explain, openLink, view } from "./bridge";
import type { Docs } from "./docs.svelte";
import { where } from "./markdown";
import { W } from "./words";

/** Follows a link that was pressed in what is shown of a file of `folder`: a site opens in the
 * browser, a file of the project in a tab. Answers with the words for the reader, if there are
 * any. */
export async function follow(docs: Docs, link: string, folder: string): Promise<string> {
  const { web, path } = where(link, folder);
  try {
    if (web) {
      await openLink(web);
    } else if (path === undefined) {
      return link ? W.preview.linkStays(link) : W.preview.linkEmpty;
    } else {
      await view(docs.root, path, "utf-8"); // a file that is not there gets no tab
      await docs.open(path);
    }
  } catch (e) {
    return `${path ?? link}: ${explain(e)}`;
  }
  return "";
}

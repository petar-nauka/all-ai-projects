// The switch „Бутони“ of the trial windows (this one and the table): the three variants of
// `project-desk/theme/controls.css`, until the user names one. No part of the product.
import "../../../theme/controls.css";

const FORMS = { lined: "1: с тънка линия", plain: "2: само думи", compact: "3: като във VS Code" };

/** Puts the switch into this place of the page. It is not kept: a window starts at 2, which is
 * what the file gives when nothing is chosen. */
export function formsSwitch(place: HTMLElement) {
  const holder = document.createElement("label");
  const select = document.createElement("select");
  select.id = "forms";
  select.append(...Object.entries(FORMS).map(([form, title]) => new Option(title, form, false, form === "plain")));
  select.onchange = () => (document.documentElement.dataset.forms = select.value);
  holder.append("Бутони: ", select);
  place.append(holder);
}

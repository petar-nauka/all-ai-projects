import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import "../../theme/controls.css";
import "../../theme/letters.css";
import "../../theme/looks/forms.css";
import { beginKeys } from "./lib/keys.svelte";
import { beginLook } from "./lib/look.svelte";
import { newer } from "./lib/newer.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("index.html has no #app");

beginLook();
beginKeys();
newer.begin();
export default mount(App, { target });

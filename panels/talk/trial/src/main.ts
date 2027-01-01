import { mount } from "svelte";
// The forms of the buttons: the part leaves them to its window.
import "../../../../theme/controls.css";
import { kept } from "./kept.svelte";
import Line from "./Line.svelte";
import { parrot } from "./parrot";
import Trial from "./Trial.svelte";

// The script gives what happens, and reads what the program was asked.
Object.assign(window, { parrot, kept });
// With `?line`: only what is typed and not sent, with a disk.
mount(location.search === "?line" ? Line : Trial, { target: document.getElementById("app")! });

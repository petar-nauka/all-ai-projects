import { mount } from "svelte";
// The forms of the buttons: the panel leaves them to its window.
import "../../../../theme/controls.css";
import "../../../terminal/trial/src/look";
import "./trial.css";
import Trial from "./Trial.svelte";

mount(Trial, { target: document.getElementById("app")! });

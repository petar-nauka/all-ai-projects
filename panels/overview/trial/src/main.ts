import { mount } from "svelte";
import "../../../../theme/controls.css";
import "./trial.css";
import Trial from "./Trial.svelte";

mount(Trial, { target: document.getElementById("app")! });

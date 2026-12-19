import "./style.css";
import { initScene } from "./scene";

function requireElement<T extends HTMLElement>(id: string): T {
  const el = document.getElementById(id);
  if (!el) {
    throw new Error(`Не найден элемент #${id}`);
  }
  return el as T;
}

const sceneCanvas = requireElement<HTMLCanvasElement>("scene-canvas");
const resultCanvas = requireElement<HTMLCanvasElement>("result-canvas");
const panel = requireElement<HTMLElement>("panel");

const sceneApi = initScene({
  sceneCanvas,
  resultCanvas,
  panel,
  onRun: (request) => {
    console.log("RUN request:", request);
  },
});

(window as unknown as { __sceneApi: typeof sceneApi }).__sceneApi = sceneApi;